#![cfg_attr(not(target_os = "macos"), allow(dead_code))]
use crate::audio::{CHANNELS, Capture, Mix, Proc, RATE};
use std::collections::HashSet;

pub fn parse_ps(text: &str) -> Vec<Proc> {
    text.lines()
        .filter_map(|l| {
            let mut f = l.split_whitespace();
            let pid = f.next()?.parse().ok()?;
            let ppid = f.next()?.parse().ok()?;
            Some(Proc {
                pid,
                ppid,
                session: 0,
            })
        })
        .collect()
}

pub fn tree(procs: &[Proc], root: u32) -> Vec<u32> {
    procs
        .iter()
        .map(|p| p.pid)
        .filter(|p| crate::audio::in_tree(*p, procs, root))
        .collect()
}

pub struct Converter {
    rate: f64,
    channels: usize,
    interleaved: bool,
    carry: Vec<[f32; 2]>,
    at: f64,
}

impl Converter {
    pub fn new(rate: f64, channels: usize, interleaved: bool) -> Converter {
        Converter {
            rate,
            channels: channels.max(1),
            interleaved,
            carry: Vec::new(),
            at: 0.0,
        }
    }

    fn frame(&self, planes: &[&[f32]], i: usize) -> [f32; 2] {
        let pick = |c: usize| -> f32 {
            if self.interleaved {
                planes[0].get(i * self.channels + c).copied().unwrap_or(0.0)
            } else {
                planes.get(c).and_then(|p| p.get(i)).copied().unwrap_or(0.0)
            }
        };
        let left = pick(0);
        let right = if self.channels > 1 { pick(1) } else { left };
        [left, right]
    }

    pub fn push(&mut self, planes: &[&[f32]]) -> Vec<i16> {
        let count = if self.interleaved {
            planes.first().map_or(0, |p| p.len() / self.channels)
        } else {
            planes.iter().map(|p| p.len()).min().unwrap_or(0)
        };
        for i in 0..count {
            let f = self.frame(planes, i);
            self.carry.push(f);
        }
        let step = self.rate / RATE as f64;
        let mut out = Vec::new();
        while self.at + 1.0 < self.carry.len() as f64 || (step == 1.0 && !self.carry.is_empty()) {
            let i = self.at.floor() as usize;
            let t = (self.at - i as f64) as f32;
            let a = self.carry[i];
            let b = self.carry.get(i + 1).copied().unwrap_or(a);
            for c in 0..CHANNELS as usize {
                let v = a[c] + (b[c] - a[c]) * t;
                out.push((v.clamp(-1.0, 1.0) * 32767.0).round() as i16);
            }
            self.at += step;
            if step == 1.0 && self.at >= self.carry.len() as f64 {
                break;
            }
        }
        let used = (self.at.floor() as usize).min(self.carry.len());
        self.carry.drain(..used);
        self.at -= used as f64;
        out
    }
}

pub fn one_mix(captures: Vec<Capture>, end: f64) -> Option<Mix> {
    crate::audio::mix(captures, end)
}

pub fn unseen(tree: &[u32], seen: &HashSet<u32>) -> Vec<u32> {
    tree.iter().copied().filter(|p| !seen.contains(p)).collect()
}

#[cfg(target_os = "macos")]
pub use imp::Audio;

#[cfg(target_os = "macos")]
mod imp {
    use super::*;
    use std::ffi::{CString, c_char, c_void};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::thread::JoinHandle;
    use std::time::{Duration, Instant};

    type Id = *mut c_void;
    type Sel = *mut c_void;
    type Status = i32;

    #[link(name = "CoreAudio", kind = "framework")]
    #[link(name = "Foundation", kind = "framework")]
    unsafe extern "C" {
        fn objc_getClass(name: *const c_char) -> Id;
        fn sel_registerName(name: *const c_char) -> Sel;
        fn objc_msgSend();
        fn AudioObjectGetPropertyData(
            object: u32,
            address: *const Address,
            qualifier_size: u32,
            qualifier: *const c_void,
            size: *mut u32,
            data: *mut c_void,
        ) -> Status;
        fn AudioHardwareCreateProcessTap(description: Id, out: *mut u32) -> Status;
        fn AudioHardwareDestroyProcessTap(tap: u32) -> Status;
        fn AudioHardwareCreateAggregateDevice(description: Id, out: *mut u32) -> Status;
        fn AudioHardwareDestroyAggregateDevice(device: u32) -> Status;
        fn AudioDeviceCreateIOProcID(
            device: u32,
            proc_: extern "C" fn(
                u32,
                *const c_void,
                *const BufferList,
                *const c_void,
                *mut c_void,
                *const c_void,
                *mut c_void,
            ) -> Status,
            client: *mut c_void,
            out: *mut *mut c_void,
        ) -> Status;
        fn AudioDeviceDestroyIOProcID(device: u32, id: *mut c_void) -> Status;
        fn AudioDeviceStart(device: u32, id: *mut c_void) -> Status;
        fn AudioDeviceStop(device: u32, id: *mut c_void) -> Status;
    }

    #[repr(C)]
    struct Address {
        selector: u32,
        scope: u32,
        element: u32,
    }

    #[repr(C)]
    struct Stream {
        rate: f64,
        format: u32,
        flags: u32,
        bytes_per_packet: u32,
        frames_per_packet: u32,
        bytes_per_frame: u32,
        channels: u32,
        bits: u32,
        reserved: u32,
    }

    #[repr(C)]
    struct Buffer {
        channels: u32,
        bytes: u32,
        data: *mut c_void,
    }

    #[repr(C)]
    struct BufferList {
        count: u32,
        buffers: [Buffer; 1],
    }

    const fn four(s: &[u8; 4]) -> u32 {
        u32::from_be_bytes(*s)
    }

    const SYSTEM: u32 = 1;
    const GLOBAL: u32 = four(b"glob");
    const FLOAT: u32 = 1;
    const NON_INTERLEAVED: u32 = 32;
    const MUTED: i64 = 1;

    fn sel(name: &str) -> Sel {
        let c = CString::new(name).unwrap_or_default();
        unsafe { sel_registerName(c.as_ptr()) }
    }

    fn class(name: &str) -> Id {
        let c = CString::new(name).unwrap_or_default();
        unsafe { objc_getClass(c.as_ptr()) }
    }

    unsafe fn send0(r: Id, s: &str) -> Id {
        let f: unsafe extern "C" fn(Id, Sel) -> Id =
            unsafe { std::mem::transmute(objc_msgSend as *const ()) };
        unsafe { f(r, sel(s)) }
    }

    unsafe fn send1(r: Id, s: &str, a: Id) -> Id {
        let f: unsafe extern "C" fn(Id, Sel, Id) -> Id =
            unsafe { std::mem::transmute(objc_msgSend as *const ()) };
        unsafe { f(r, sel(s), a) }
    }

    unsafe fn send_int(r: Id, s: &str, a: i64) -> Id {
        let f: unsafe extern "C" fn(Id, Sel, i64) -> Id =
            unsafe { std::mem::transmute(objc_msgSend as *const ()) };
        unsafe { f(r, sel(s), a) }
    }

    unsafe fn send_list(r: Id, s: &str, a: *const Id, b: *const Id, n: usize) -> Id {
        let f: unsafe extern "C" fn(Id, Sel, *const Id, *const Id, usize) -> Id =
            unsafe { std::mem::transmute(objc_msgSend as *const ()) };
        unsafe { f(r, sel(s), a, b, n) }
    }

    unsafe fn text(s: &str) -> Id {
        let c = CString::new(s).unwrap_or_default();
        let f: unsafe extern "C" fn(Id, Sel, *const c_char) -> Id =
            unsafe { std::mem::transmute(objc_msgSend as *const ()) };
        unsafe { f(class("NSString"), sel("stringWithUTF8String:"), c.as_ptr()) }
    }

    unsafe fn number(n: i64) -> Id {
        unsafe { send_int(class("NSNumber"), "numberWithLongLong:", n) }
    }

    unsafe fn array(items: &[Id]) -> Id {
        let f: unsafe extern "C" fn(Id, Sel, *const Id, usize) -> Id =
            unsafe { std::mem::transmute(objc_msgSend as *const ()) };
        unsafe {
            f(
                class("NSArray"),
                sel("arrayWithObjects:count:"),
                items.as_ptr(),
                items.len(),
            )
        }
    }

    unsafe fn dict(pairs: &[(&str, Id)]) -> Id {
        let keys: Vec<Id> = pairs.iter().map(|p| unsafe { text(p.0) }).collect();
        let values: Vec<Id> = pairs.iter().map(|p| p.1).collect();
        unsafe {
            send_list(
                class("NSDictionary"),
                "dictionaryWithObjects:forKeys:count:",
                values.as_ptr(),
                keys.as_ptr(),
                pairs.len(),
            )
        }
    }

    struct Sink {
        clock: Instant,
        convert: Mutex<Converter>,
        capture: Mutex<Capture>,
        first: AtomicBool,
        planes: Mutex<()>,
        interleaved: bool,
    }

    extern "C" fn io(
        _device: u32,
        _now: *const c_void,
        input: *const BufferList,
        _in_time: *const c_void,
        _out: *mut c_void,
        _out_time: *const c_void,
        client: *mut c_void,
    ) -> Status {
        let sink = unsafe { &*(client as *const Sink) };
        let _guard = sink.planes.lock();
        if input.is_null() {
            return 0;
        }
        let list = unsafe { &*input };
        let all = unsafe { std::slice::from_raw_parts(list.buffers.as_ptr(), list.count as usize) };
        let planes: Vec<&[f32]> = all
            .iter()
            .filter(|b| !b.data.is_null())
            .map(|b| unsafe {
                std::slice::from_raw_parts(b.data as *const f32, b.bytes as usize / 4)
            })
            .collect();
        if planes.is_empty() {
            return 0;
        }
        let _ = sink.interleaved;
        let at = sink.clock.elapsed().as_secs_f64();
        let out = match sink.convert.lock() {
            Ok(mut c) => c.push(&planes),
            Err(_) => return 0,
        };
        if let Ok(mut cap) = sink.capture.lock() {
            if sink.first.swap(false, Ordering::SeqCst) {
                cap.start = at - (out.len() / CHANNELS as usize) as f64 / RATE as f64;
            }
            cap.samples.extend_from_slice(&out);
        }
        0
    }

    struct Tap {
        tap: u32,
        device: u32,
        proc_id: *mut c_void,
        sink: Arc<Sink>,
    }

    unsafe impl Send for Tap {}

    impl Tap {
        fn start(process: u32, clock: Instant) -> Result<Tap, String> {
            unsafe {
                let desc = send0(class("CATapDescription"), "alloc");
                if desc.is_null() {
                    return Err("this macOS has no process taps".into());
                }
                let objects = array(&[number(process as i64)]);
                let desc = send1(desc, "initStereoMixdownOfProcesses:", objects);
                send_int(desc, "setMuteBehavior:", MUTED);
                send_int(desc, "setPrivate:", 1);
                let uuid = send0(send0(desc, "UUID"), "UUIDString");
                let mut tap = 0u32;
                let s = AudioHardwareCreateProcessTap(desc, &mut tap);
                if s != 0 {
                    return Err(format!("the process tap was refused ({s})"));
                }
                let entry = dict(&[("uid", uuid), ("drift", number(1))]);
                let name = format!("prec-{}-{process}", std::process::id());
                let mut pairs = vec![
                    ("name", text(&name)),
                    ("uid", text(&name)),
                    ("private", number(1)),
                    ("tapautostart", number(1)),
                    ("taps", array(&[entry])),
                ];
                if let Some(out) = output_uid() {
                    pairs.push(("master", out));
                    pairs.push(("subdevices", array(&[dict(&[("uid", out)])])));
                }
                let spec = dict(&pairs);
                let mut device = 0u32;
                let s = AudioHardwareCreateAggregateDevice(spec, &mut device);
                if s != 0 {
                    AudioHardwareDestroyProcessTap(tap);
                    return Err(format!("the tap's device was refused ({s})"));
                }
                let at = Address {
                    selector: four(b"tfmt"),
                    scope: GLOBAL,
                    element: 0,
                };
                let mut fmt = std::mem::zeroed::<Stream>();
                let mut size = std::mem::size_of::<Stream>() as u32;
                let s = AudioObjectGetPropertyData(
                    tap,
                    &at,
                    0,
                    std::ptr::null(),
                    &mut size,
                    &mut fmt as *mut Stream as *mut c_void,
                );
                let undo = |device: u32, tap: u32| {
                    AudioHardwareDestroyAggregateDevice(device);
                    AudioHardwareDestroyProcessTap(tap);
                };
                if s != 0 || fmt.flags & FLOAT == 0 || fmt.bits != 32 || fmt.rate <= 0.0 {
                    undo(device, tap);
                    return Err("the tap's format is not 32-bit float".into());
                }
                let interleaved = fmt.flags & NON_INTERLEAVED == 0;
                let sink = Arc::new(Sink {
                    clock,
                    convert: Mutex::new(Converter::new(
                        fmt.rate,
                        fmt.channels as usize,
                        interleaved,
                    )),
                    capture: Mutex::new(Capture::default()),
                    first: AtomicBool::new(true),
                    planes: Mutex::new(()),
                    interleaved,
                });
                let mut proc_id: *mut c_void = std::ptr::null_mut();
                let s = AudioDeviceCreateIOProcID(
                    device,
                    io,
                    Arc::as_ptr(&sink) as *mut c_void,
                    &mut proc_id,
                );
                if s != 0 {
                    undo(device, tap);
                    return Err(format!("the tap's reader was refused ({s})"));
                }
                let s = AudioDeviceStart(device, proc_id);
                if s != 0 {
                    AudioDeviceDestroyIOProcID(device, proc_id);
                    undo(device, tap);
                    return Err(format!("the tap would not start ({s})"));
                }
                Ok(Tap {
                    tap,
                    device,
                    proc_id,
                    sink,
                })
            }
        }

        fn finish(self) -> Capture {
            unsafe {
                AudioDeviceStop(self.device, self.proc_id);
                AudioDeviceDestroyIOProcID(self.device, self.proc_id);
                AudioHardwareDestroyAggregateDevice(self.device);
                AudioHardwareDestroyProcessTap(self.tap);
            }
            self.sink
                .capture
                .lock()
                .map(|mut c| std::mem::take(&mut *c))
                .unwrap_or_default()
        }
    }

    fn output_uid() -> Option<Id> {
        let mut device = 0u32;
        let mut size = 4u32;
        let default = Address {
            selector: four(b"dOut"),
            scope: GLOBAL,
            element: 0,
        };
        let s = unsafe {
            AudioObjectGetPropertyData(
                SYSTEM,
                &default,
                0,
                std::ptr::null(),
                &mut size,
                &mut device as *mut u32 as *mut c_void,
            )
        };
        if s != 0 || device == 0 {
            return None;
        }
        let uid = Address {
            selector: four(b"uid "),
            scope: GLOBAL,
            element: 0,
        };
        let mut name: Id = std::ptr::null_mut();
        let mut size = std::mem::size_of::<Id>() as u32;
        let s = unsafe {
            AudioObjectGetPropertyData(
                device,
                &uid,
                0,
                std::ptr::null(),
                &mut size,
                &mut name as *mut Id as *mut c_void,
            )
        };
        (s == 0 && !name.is_null()).then_some(name)
    }

    fn process_object(pid: u32) -> u32 {
        let at = Address {
            selector: four(b"id2p"),
            scope: GLOBAL,
            element: 0,
        };
        let mut object = 0u32;
        let mut size = 4u32;
        let s = unsafe {
            AudioObjectGetPropertyData(
                SYSTEM,
                &at,
                4,
                &pid as *const u32 as *const c_void,
                &mut size,
                &mut object as *mut u32 as *mut c_void,
            )
        };
        if s == 0 { object } else { 0 }
    }

    fn ps() -> Vec<Proc> {
        std::process::Command::new("/bin/ps")
            .args(["-axo", "pid=,ppid="])
            .output()
            .map(|o| parse_ps(&String::from_utf8_lossy(&o.stdout)))
            .unwrap_or_default()
    }

    pub struct Audio {
        stop: Arc<AtomicBool>,
        thread: Option<JoinHandle<Vec<Capture>>>,
    }

    impl Audio {
        pub fn start(root: u32, clock: Instant) -> Option<Audio> {
            let stop = Arc::new(AtomicBool::new(false));
            let flag = stop.clone();
            let thread = std::thread::spawn(move || {
                let mut live: Vec<Tap> = Vec::new();
                let mut tried: HashSet<u32> = HashSet::new();
                let mut complained = false;
                while !flag.load(Ordering::SeqCst) {
                    let members = tree(&ps(), root);
                    for pid in unseen(&members, &tried) {
                        let object = process_object(pid);
                        if object == 0 {
                            continue;
                        }
                        tried.insert(pid);
                        match Tap::start(object, clock) {
                            Ok(t) => live.push(t),
                            Err(e) if !complained => {
                                complained = true;
                                eprintln!("prec: audio: {e}; recording without sound");
                            }
                            Err(_) => {}
                        }
                    }
                    std::thread::sleep(Duration::from_millis(40));
                }
                live.into_iter().map(Tap::finish).collect()
            });
            Some(Audio {
                stop,
                thread: Some(thread),
            })
        }

        pub fn finish(mut self, end: f64) -> Option<Mix> {
            self.stop.store(true, Ordering::SeqCst);
            let captures = self
                .thread
                .take()
                .and_then(|t| t.join().ok())
                .unwrap_or_default();
            one_mix(captures, end)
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
    fn ps_lines_become_a_tree() {
        let procs = parse_ps("  1 0\n 10 1\n 11 10\n 12 11\n 20 1\n junk\n");
        let mut t = tree(&procs, 10);
        t.sort();
        assert_eq!(t, vec![10, 11, 12]);
        assert_eq!(unseen(&t, &HashSet::from([10, 11])), vec![12]);
    }

    #[test]
    fn matching_rate_passes_samples_through() {
        let mut c = Converter::new(48_000.0, 2, true);
        let out = c.push(&[&[0.5, -0.5, 1.0, 0.0]]);
        assert_eq!(out, vec![16384, -16384, 32767, 0]);
    }

    #[test]
    fn planes_and_mono_become_stereo() {
        let mut c = Converter::new(48_000.0, 1, false);
        let out = c.push(&[&[0.5]]);
        assert_eq!(out, vec![16384, 16384]);
        let mut c = Converter::new(48_000.0, 2, false);
        let out = c.push(&[&[1.0], &[-1.0]]);
        assert_eq!(out, vec![32767, -32767]);
    }

    #[test]
    fn half_rate_doubles_the_frames() {
        let mut c = Converter::new(24_000.0, 2, true);
        let mut got = c.push(&[&[0.0, 0.0, 1.0, 1.0, 0.0, 0.0]]);
        got.extend(c.push(&[&[0.0, 0.0]]));
        assert!(got.len() >= 8, "{got:?}");
        assert_eq!(got[2], 16384);
    }
}
