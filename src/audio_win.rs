#![cfg_attr(not(windows), allow(dead_code))]
use crate::audio::{CHANNELS, Capture, Mix, RATE};

pub fn stereo(bytes: &[u8], silent: bool, frames: usize) -> Vec<i16> {
    if silent {
        return vec![0; frames * CHANNELS as usize];
    }
    bytes
        .as_chunks::<2>()
        .0
        .iter()
        .take(frames * CHANNELS as usize)
        .map(|b| i16::from_le_bytes([b[0], b[1]]))
        .collect()
}

pub fn started_at(first_packet: f64, frames_in_it: usize) -> f64 {
    first_packet - frames_in_it as f64 / RATE as f64
}

pub fn one_mix(capture: Capture, end: f64) -> Option<Mix> {
    crate::audio::mix(vec![capture], end)
}

#[cfg(windows)]
pub use imp::Audio;

#[cfg(windows)]
mod imp {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread::JoinHandle;
    use std::time::{Duration, Instant};
    use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
    use windows::Win32::Media::Audio::{
        AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
        AUDCLNT_STREAMFLAGS_EVENTCALLBACK, AUDCLNT_STREAMFLAGS_LOOPBACK,
        AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, AUDIOCLIENT_ACTIVATION_PARAMS,
        AUDIOCLIENT_ACTIVATION_PARAMS_0, AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
        AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS, ActivateAudioInterfaceAsync,
        IActivateAudioInterfaceAsyncOperation, IActivateAudioInterfaceCompletionHandler,
        IActivateAudioInterfaceCompletionHandler_Impl, IAudioCaptureClient, IAudioClient,
        PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE, VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
        WAVEFORMATEX,
    };
    use windows::Win32::System::Com::StructuredStorage::{
        PROPVARIANT, PROPVARIANT_0, PROPVARIANT_0_0, PROPVARIANT_0_0_0,
    };
    use windows::Win32::System::Com::{BLOB, COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
    use windows::Win32::System::Threading::{
        CreateEventW, INFINITE, SetEvent, WaitForSingleObject,
    };
    use windows::Win32::System::Variant::VT_BLOB;
    use windows::core::{Interface, Ref, Result, implement};

    const WAIT: Duration = Duration::from_secs(10);

    #[implement(IActivateAudioInterfaceCompletionHandler)]
    struct Done {
        event: HANDLE,
    }

    impl IActivateAudioInterfaceCompletionHandler_Impl for Done_Impl {
        fn ActivateCompleted(&self, _: Ref<IActivateAudioInterfaceAsyncOperation>) -> Result<()> {
            unsafe { SetEvent(self.event) }
        }
    }

    unsafe fn client(root: u32) -> Result<IAudioClient> {
        let event = unsafe { CreateEventW(None, false, false, None)? };
        let handler: IActivateAudioInterfaceCompletionHandler = Done { event }.into();
        let mut params = AUDIOCLIENT_ACTIVATION_PARAMS {
            ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
            Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 {
                ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
                    TargetProcessId: root,
                    ProcessLoopbackMode: PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE,
                },
            },
        };
        let blob = PROPVARIANT {
            Anonymous: PROPVARIANT_0 {
                Anonymous: std::mem::ManuallyDrop::new(PROPVARIANT_0_0 {
                    vt: VT_BLOB,
                    wReserved1: 0,
                    wReserved2: 0,
                    wReserved3: 0,
                    Anonymous: PROPVARIANT_0_0_0 {
                        blob: BLOB {
                            cbSize: std::mem::size_of::<AUDIOCLIENT_ACTIVATION_PARAMS>() as u32,
                            pBlobData: &mut params as *mut _ as *mut u8,
                        },
                    },
                }),
            },
        };
        let op = unsafe {
            ActivateAudioInterfaceAsync(
                VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
                &IAudioClient::IID,
                Some(&blob),
                &handler,
            )
        };
        let waited = unsafe { WaitForSingleObject(event, WAIT.as_millis() as u32) };
        let _ = unsafe { CloseHandle(event) };
        let op = op?;
        if waited != WAIT_OBJECT_0 {
            return Err(windows::core::Error::from(
                windows::Win32::Foundation::ERROR_TIMEOUT.to_hresult(),
            ));
        }
        let mut result = windows::core::HRESULT(0);
        let mut unknown = None;
        unsafe { op.GetActivateResult(&mut result, &mut unknown)? };
        result.ok()?;
        unknown
            .ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))?
            .cast()
    }

    struct Reading {
        client: IAudioClient,
        reader: IAudioCaptureClient,
        event: HANDLE,
    }

    unsafe fn open(root: u32) -> Result<Reading> {
        let client = unsafe { client(root)? };
        let format = WAVEFORMATEX {
            wFormatTag: 1,
            nChannels: CHANNELS,
            nSamplesPerSec: RATE,
            nAvgBytesPerSec: RATE * CHANNELS as u32 * 2,
            nBlockAlign: CHANNELS * 2,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        unsafe {
            client.Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_LOOPBACK
                    | AUDCLNT_STREAMFLAGS_EVENTCALLBACK
                    | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
                    | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
                2_000_000,
                0,
                &format,
                None,
            )?;
            let event = CreateEventW(None, false, false, None)?;
            client.SetEventHandle(event)?;
            let reader: IAudioCaptureClient = client.GetService()?;
            client.Start()?;
            Ok(Reading {
                client,
                reader,
                event,
            })
        }
    }

    unsafe fn drain(
        r: &Reading,
        clock: Instant,
        got: &mut Capture,
        first: &mut bool,
    ) -> Result<()> {
        loop {
            let mut data = std::ptr::null_mut();
            let mut frames = 0u32;
            let mut flags = 0u32;
            unsafe {
                r.reader
                    .GetBuffer(&mut data, &mut frames, &mut flags, None, None)?
            };
            if frames == 0 {
                unsafe { r.reader.ReleaseBuffer(0)? };
                return Ok(());
            }
            let at = clock.elapsed().as_secs_f64();
            let bytes = unsafe {
                std::slice::from_raw_parts(data, frames as usize * CHANNELS as usize * 2)
            };
            let silent = flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0;
            let samples = stereo(bytes, silent, frames as usize);
            if *first {
                *first = false;
                got.start = started_at(at, frames as usize);
            }
            got.samples.extend_from_slice(&samples);
            unsafe { r.reader.ReleaseBuffer(frames)? };
        }
    }

    fn run(root: u32, clock: Instant, stop: &AtomicBool) -> Capture {
        let mut got = Capture::default();
        unsafe {
            let com = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
            match open(root) {
                Ok(r) => {
                    let mut first = true;
                    while !stop.load(Ordering::SeqCst) {
                        let _ = WaitForSingleObject(r.event, 50);
                        if drain(&r, clock, &mut got, &mut first).is_err() {
                            break;
                        }
                    }
                    let _ = drain(&r, clock, &mut got, &mut first);
                    let _ = r.client.Stop();
                    let _ = CloseHandle(r.event);
                }
                Err(e) => eprintln!("prec: audio: {e}; recording without sound"),
            }
            if com {
                CoUninitialize();
            }
        }
        let _ = INFINITE;
        got
    }

    pub struct Audio {
        stop: Arc<AtomicBool>,
        thread: Option<JoinHandle<Capture>>,
    }

    impl Audio {
        pub fn start(root: u32, clock: Instant) -> Option<Audio> {
            let stop = Arc::new(AtomicBool::new(false));
            let flag = stop.clone();
            let thread = std::thread::spawn(move || run(root, clock, &flag));
            Some(Audio {
                stop,
                thread: Some(thread),
            })
        }

        pub fn finish(mut self, end: f64) -> Option<Mix> {
            self.stop.store(true, Ordering::SeqCst);
            let got = self.thread.take().and_then(|t| t.join().ok())?;
            one_mix(got, end)
        }
    }

    impl Drop for Audio {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::SeqCst);
            if let Some(t) = self.thread.take() {
                let _ = t.join();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn little_endian_pcm_becomes_samples_and_a_silent_packet_is_zeros() {
        let bytes = [0x00, 0x40, 0x00, 0xc0, 0xff, 0x7f, 0x00, 0x80];
        assert_eq!(stereo(&bytes, false, 2), vec![16384, -16384, 32767, -32768]);
        assert_eq!(stereo(&bytes, false, 1), vec![16384, -16384]);
        assert_eq!(stereo(&bytes, true, 3), vec![0; 6]);
    }

    #[test]
    fn a_capture_starts_where_its_first_packet_began() {
        assert_eq!(started_at(1.0, 0), 1.0);
        assert!((started_at(1.0, 4_800) - 0.9).abs() < 1e-9);
    }

    #[test]
    fn heard_samples_mix_and_silence_leaves_nothing() {
        let heard = Capture {
            start: 0.5,
            samples: vec![0, 0, 100, -100, 50, 50],
        };
        let mix = one_mix(heard, 2.0).unwrap();
        assert_eq!(mix.samples.len(), 4);
        assert_eq!(&mix.samples[..2], &[100, -100]);
        let silent = Capture {
            start: 0.0,
            samples: vec![0; 10],
        };
        assert!(one_mix(silent, 2.0).is_none());
    }
}
