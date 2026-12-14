<p align="center"><img src="docs/images/record.gif" width="800" alt="A terminal: cat render/terminal/typing.tape shows a short tape (Sleep, Type &quot;demo tick&quot;, Enter, Type &quot;demo show&quot;, Enter); then prec clip demo typing --size 720p --fps 30 records the demo in a 60x16 pty, replays 114 frames at 1280x720 and prints its manifest, and ls lists the cast, the manifest, the master MP4 and the poster PNG."></p>

# prec

[![Version](https://img.shields.io/github/v/tag/gmrdad82/prec)](https://github.com/gmrdad82/prec/tags)

prec records terminal apps into exact videos and stills, part of [PITO MD](https://pitomd.com). It is an alternative to [VHS](https://github.com/charmbracelet/vhs): you write a tape of keystrokes, and prec runs your app in a real pty, records the session once, then replays it frame by frame in headless Chromium at exactly 24, 30, 48, 60 or 120 fps or the NTSC rates 23.976, 29.97, 47.952 and 59.94 (as exact rationals such as 24000/1001), at any size up to 4K. One prec version replays the same recording to the same bytes.

| | |
|---|---|
| Frames in a 10-second clip at 120 fps | **1,196**, every one (VHS v0.11.0 on the same tape: 214) |
| Re-render a 10-second cast at 1080p 60 fps | **9.4 s**, without running the app again |
| Two renders of one cast | **byte-identical** masters, same sha256; one prec version gives the same bytes on any machine |
| Sizes and rates | any size up to **3840x2160**, at **24, 30, 48, 60 or 120 fps**, or NTSC **24000/1001, 30000/1001, 48000/1001 and 60000/1001** |
| Binary | **5.7 MB**, stripped, fat LTO, its H.264 encoder built in (2.4 MB as the release `.tar.gz`) |
| Code | **18,102 lines** of Rust in `src/`, unit tests included; **15** direct dependencies |
| Cold release build | **70.4 s** with 4 build jobs (prec 1.2.0) |
| Network | none: prec downloads nothing |

Measured on an AMD Ryzen 9 9950X (prec and VHS pinned to the same 24 threads): the VHS comparison on 2026-10-16 with prec 1.2.0 and VHS v0.11.0, the re-render time on 2026-11-04 with prec 2.0.0, from [docs/bench/bench.sh](docs/bench/bench.sh); see [Speed](#speed) for every number and how it was taken.

Got questions or doubts? Ping me on Discord: https://discord.gg/XsNcn3kYzn

## Start in 30 seconds

On Linux or WSL (macOS: swap `linux-x86_64` for `macos-arm64`), with Chromium installed ([Prerequisites](#prerequisites)):

```sh
v=$(basename "$(curl -fsSLo /dev/null -w '%{url_effective}' https://github.com/gmrdad82/prec/releases/latest)")
mkdir -p ~/.local/bin && curl -fsSL "https://github.com/gmrdad82/prec/releases/download/$v/prec-$v-linux-x86_64.tar.gz" | tar -xz -C ~/.local/bin prec
git clone https://github.com/gmrdad82/prec && cd prec
prec doctor
prec clip demo typing --app-dir examples/demo --size 720p --fps 30
```

That records this repository's sample app from its tape and writes `tmp/renders/demo/clip/demo-clip-typing-1280x720-30fps.master.mp4`, its poster PNG, the cast and a JSON manifest. Turn the master into a GIF with pcod from [pito-codecs](https://github.com/gmrdad82/pito-codecs) (`pcod <master> demo.gif --size 1280 --fps 15`): that is how the clip below was made.

<p align="center"><img src="docs/images/typing.gif" width="800" alt="The clip that run makes: in a window on a dark ground, demo tick draws a progress bar, then demo show prints a truecolor gradient, a box with a wide CJK character, an arrow and blocks, and the 16 ANSI colours, before the clip crossfades back to its first frame."></p>

## Features

### Every frame, at the rate you ask for

prec doesn't capture the screen while the app runs. It records the app's output bytes with their timestamps, then steps a virtual clock at exactly 1/fps (frame n sits at n × 1001/24000 s at 24000/1001, never a rounded float) and draws each frame, so a clip has the shown time times the fps in frames, however heavy the frame or the rate. Here is one 10-second tape recorded by both tools at 1280x720:

<p align="center"><img src="docs/images/frames-vs-vhs.png" width="640" alt="Paired bars, higher is better: frames in the clip for one 10-second tape at 1280x720. Asked for 30 fps, prec 299 and VHS 239; at 60 fps, 598 and 228; at 120 fps, 1196 and 214. VHS wrote a 25 fps file of 9.6, 9.1 and 8.6 seconds."></p>

VHS v0.11.0 captured in real time and wrote a 25 fps file at every setting, shorter than the tape. prec's clips are 10.0 seconds at 30, 60 and 120 fps.

### Record once, render many

The session is kept as an [asciicast v2](docs/formats.md) cast. `prec render` replays a cast at another size, rate or theme without running the app again, and one prec version gives the same bytes from the same cast on any machine. A new version can change them (its encoder or its colour handling may move), and the [CHANGELOG](CHANGELOG.md) says when. In the benchmark, two 720p 30 fps renders of one cast wrote the same master, sha256 `5bf7c84a3f09217a…`.

<p align="center"><img src="docs/images/rerender.png" width="640" alt="Bars, lower is better: seconds to replay and encode a 10-second cast with prec 2.0.0: 720p 30 fps 8.0 s, 1080p 60 fps 9.4 s, 2160p 30 fps 17.3 s, 2160p 120 fps 25.9 s."></p>

### Native pixels at every size

The grid is fixed and the font is fitted to each size, so 4K shows exactly what 720p shows, drawn at its own pixels rather than scaled. Top: a crop of a 1280x720 still, enlarged three times; bottom: the same crop of the 3840x2160 still from the same tape.

<p align="center"><img src="docs/images/sizes.png" width="640" alt="Two crops of the same box: the upper one, from the 720p still and enlarged three times, shows blocky pixels on the CJK character, the text and the arrow; the lower one, from the 4K still at its own pixels, shows the same glyphs smooth."></p>

### 348 themes, light and dark from one recording

The app's own palette, any of VHS's 348 built-in schemes, curated light and dark pairs, and your installed [Omarchy](https://omarchy.org) themes. `--themes` renders one recording in several at once; these six came from one run of `prec still demo palette --themes "Catppuccin Latte,Catppuccin Mocha,TokyoNightLight,TokyoNight,Gruvbox Light,GruvboxDark"`.

<p align="center"><img src="docs/images/themes.png" width="800" alt="Six stills of the demo palette in a grid, light on the left and dark on the right: Catppuccin Latte and Mocha, Tokyo Night Light and Tokyo Night, Gruvbox Light and Gruvbox Dark."></p>

### A window, or the app to the edges

`--frame window` draws a window with its bar and shadow on a ground; `--frame bare` leaves the app's own ground to the edges, for a TUI that fills its terminal.

<p align="center"><img src="docs/images/frame.png" width="800" alt="The same still twice: on the left in a window with three dots on a darker ground, on the right bare, the terminal filling the frame."></p>

### A real terminal

xterm.js 5.5 with Unicode 11 widths draws truecolor, box drawing, wide CJK and Nerd Font glyphs. Before the recording shows, prec types the shot's `launch` hidden and waits `settle`; a tape can `Wait /regex/` for the screen instead of guessing a sleep, or `Idle 3s` until the screen stops changing, as when an agent session finishes, and `Squeeze 400ms` shortens every stretch where only a spinner moves.

### Masters, not deliveries

A clip is one H.264 master (CRF 14, BT.709 limited range, tagged) that carries the app's sound as AAC 320 kb/s when the recording has any, encoded inside prec by [pito-codecs](https://github.com/gmrdad82/pito-codecs) with no ffmpeg, a poster PNG and a JSON manifest with each file's sha256. A still is a 16-bit sRGB master PNG with 8-bit PNG deliveries, extra sizes and `@2x` web copies. Turn a master into a GIF, WebP or a web MP4 with pcod from [pito-codecs](https://github.com/gmrdad82/pito-codecs) or ffmpeg.

### Your app, your repository

Each app keeps its own `render/terminal.toml` and tapes. prec builds the app in a build tree and a shared cargo target dir, runs its fixture setup and teardown in a clean environment, and records the working tree as it is.

## Speed

All numbers come from one run of [docs/bench/bench.sh](docs/bench/bench.sh) on 2026-10-16: an AMD Ryzen 9 9950X on Linux, both tools pinned to the same 24 threads (`CPUS=4-15,20-31`) at nice 10, prec 1.2.0 with `PREC_DIRECT=1` and VHS v0.11.0, recording [examples/demo](examples/demo)'s `tour.tape` (about 10 seconds of typing, progress bars and the palette) at 1280x720. The charts are drawn by [pito-compare](https://github.com/gmrdad82/pito-compare) from [docs/bench/](docs/bench).

| asked for | prec frames | prec clip | prec wall time | VHS frames | VHS file | VHS wall time |
|---|---|---|---|---|---|---|
| 30 fps | 299 | 30 fps, 9.97 s | 20.5 s | 239 | 25 fps, 9.56 s | 13.9 s |
| 60 fps | 598 | 60 fps, 9.97 s | 21.7 s | 228 | 25 fps, 9.12 s | 14.3 s |
| 120 fps | 1,196 | 120 fps, 9.97 s | 23.4 s | 214 | 25 fps, 8.56 s | 15.2 s |

VHS finishes sooner, because it keeps what it can capture in real time; prec records in real time, then replays and encodes every frame at CRF 14 with pito-codecs' H.264 encoder. A frame's moment that brings no new bytes reuses the previous frame, so a mostly still terminal replays faster than a busy one.

Re-rendering the 30 fps recording's cast, with no app run, measured on 2026-11-04 with prec 2.0.0 by `ONLY=1 CPUS=4-15,20-31 docs/bench/bench.sh` (the re-render part alone, on a machine with a load average of about 9 on 32 threads): 720p 30 fps in 8.0 s (299 frames; the same render again took 8.0 s and wrote the same bytes), 1080p 60 fps in 9.4 s (598 frames), 2160p 30 fps in 17.3 s (299 frames) and 2160p 120 fps in 25.9 s (1,196 frames).

A window that resizes gets a new backdrop for every grid it passes through, and prec writes each one as a fast-compressed 8-bit RGB PNG. Measured on 2026-10-23 at 1280x720 and 30 fps, against prec 1.5.2's default-compressed RGBA PNGs, over a cast that resizes 40x10 → 38x16 → 40x10 → 60x20 → 40x10 (37 backdrops; medians of 10 interleaved runs): each write takes 788 µs instead of 1,608 µs, and the files are 2.2 times smaller (613,266 bytes instead of 1,375,323). The masters are byte-identical, and the whole render stays within run-to-run noise (8.80 s against 8.63 s).

Size and build: the Linux x86_64 binary is 5,996,512 bytes (5.7 MB; 2,557,953 bytes packed as the release's `.tar.gz`), built with fat LTO, one codegen unit and stripped; a cold `cargo build --release --locked` took 70.4 s with 4 build jobs (measured with prec 1.2.0). `src/` is 18,102 lines of Rust with its unit tests. prec has 15 direct dependencies and `Cargo.lock` lists 122 crates, prec itself included; the xterm.js files, the VHS themes and pito-codecs' H.264 encoder are compiled in, so it runs no encoder of yours and reads nothing from the network.

## Install

prec runs on Linux (x86_64), on Windows through WSL, and on macOS (Apple Silicon). Each [release](https://github.com/gmrdad82/prec/releases/latest) carries a Linux and a macOS binary with a `SHA256SUMS` file. On macOS the binary is built on an Apple Silicon Mac and checked with `bin/smoke`.

**Linux and WSL:**

```
v=$(basename "$(curl -fsSLo /dev/null -w '%{url_effective}' https://github.com/gmrdad82/prec/releases/latest)")
mkdir -p ~/.local/bin && curl -fsSL "https://github.com/gmrdad82/prec/releases/download/$v/prec-$v-linux-x86_64.tar.gz" | tar -xz -C ~/.local/bin prec
```

**macOS:**

```
v=$(basename "$(curl -fsSLo /dev/null -w '%{url_effective}' https://github.com/gmrdad82/prec/releases/latest)")
mkdir -p ~/.local/bin && curl -fsSL "https://github.com/gmrdad82/prec/releases/download/$v/prec-$v-macos-arm64.tar.gz" | tar -xz -C ~/.local/bin prec
```

`~/.local/bin` needs to be on your `PATH`.

**From source**, with Rust 1.97 or newer:

```
cargo install --locked --git https://github.com/gmrdad82/prec --tag vX.Y.Z prec
```

### Prerequisites

prec drives tools you install yourself:

- **Chromium** or Google Chrome, run headless (`chromium`, `chromium-browser`, `google-chrome-stable` or `google-chrome` on the `PATH`, or `chromium` in the config).
- **fontconfig** (`fc-match`, `fc-list`), the default font **JetBrainsMono Nerd Font** (or pass `--font`), and a CJK font for wide characters.
- **git** and **bash**.

On Debian or Ubuntu: `sudo apt install chromium fontconfig fonts-noto-cjk git`. On Arch: `sudo pacman -S chromium fontconfig noto-fonts-cjk ttf-jetbrains-mono-nerd git`. On macOS with Homebrew: `brew install fontconfig git` and `brew install --cask chromium font-jetbrains-mono-nerd-font`, then prec finds `/Applications/Chromium.app` or `/Applications/Google Chrome.app` by itself. The JetBrainsMono Nerd Font is also at [nerdfonts.com](https://www.nerdfonts.com/font-downloads).

`prec doctor` checks all of it and says what is missing.

**Tested on macOS:** on 2026-11-04, on macOS 26.6.2 (Apple Silicon) with Google Chrome 156, `fontconfig` from Homebrew and the JetBrainsMono Nerd Font cask, the release binary built there ran `prec doctor` and then `bin/smoke`: a draft clip of `examples/demo` (`prec clip demo typing --size 640x360 --fps 30`), which wrote a 102-frame master and its manifest in 11 s.

## Use

prec runs inside your app's git repository and reads `render/terminal.toml` at its top (or `--app-dir`). Everything it writes lands under that repository's `tmp/`.

`prec` alone prints every command on one page; `prec --help` and `prec <command> --help` give every flag:

```text
$ prec
prec 2.3.2: records a terminal app in a pty and replays it frame by frame into exact clips and stills

  prec shots <app> [--app-dir <dir>]                        list an app's terminal shots
  prec clip <app> <shot> [--size <size>] [--fps <fps>]      render a clip: H.264 master with the app's sound, poster and manifest
  prec still <app> <shot> [--size <size>] [--web <widths>]  render a still: a 16-bit master and 8-bit PNG deliveries
  prec record <app> <shot>                                  record a shot's session in a pty into a cast, without rendering
  prec render <cast> [--size <size>] [--theme <name>]       render a recorded cast at any size, fps and theme, without the app
  prec themes [--all]                                       list the themes
  prec doctor                                               check the machine for everything a render needs
  prec skill install|status|uninstall                       write the prec skill for coding agents, say if it is installed, or remove it
  prec <command> --help                                     every flag of one command
  prec --version                                            the version
```

```sh
prec shots myapp
prec clip  myapp tour --size 1080p --fps 60
prec still myapp palette --size 2160p --derive 1080p --web 800
prec clip  myapp tour --themes "Catppuccin Latte,Catppuccin Mocha"
prec render tmp/renders/myapp/clip/myapp-clip-tour-1920x1080-60fps.cast --size 720p --fps 30
```

Outputs land in `tmp/renders/<app>/{still,clip}/` (or under `--out`) and nowhere else, one `<stem>.json` manifest per render with its `<stem>.cast` beside it. A clip writes `<stem>.master.mp4` and `<stem>.poster.png`; a still writes `<stem>.master.png`, the 8-bit PNG and any derived sizes and web copies. [docs/formats.md](docs/formats.md) specifies the manifest, the cast and the cache reports. This repository's own sample app, `examples/demo`, is a working example:

```sh
prec clip demo typing --app-dir examples/demo --size 720p --fps 30
```

### render/terminal.toml

```toml
app = "myapp"
bin = "myapp"
grid = [120, 34]
frame = "bare"
setup = "{bin}/myapp-fixture >/dev/null"
teardown = "myapp server --stop || true"

[build]
command = "cargo build --release --locked --bin myapp --bin myapp-fixture"
bin_dir = "{target}/release"

[env]
MYAPP_DATA = "{scratch}/data"
MYAPP_NOW = "2026-09-29T10:00:00Z"

[theme]
background = "#eff1f5"
foreground = "#4c4f69"

[shots.tour]
kind = "clip"
line = "The terminal workspace stepping through its views"
tape = "render/terminal/tour.tape"
launch = "myapp tui"
settle = "3s"
closure = "palindrome"
```

The placeholders are `{tmp}` (the repository's `tmp/`), `{scratch}` (this run's scratch), `{app}` (the checkout), `{bin}` (this run's own copy of the built binaries), `{target}` (the repository's shared cargo target dir in the cache) and `{fixtures}`. They expand the same way in `setup`, `teardown`, `launch`, `cwd`, every `[env]` value and the `[build]` command, and `bin_dir` takes `{tmp}`, `{app}` and `{target}`. `bin_dir` alone, with no `command`, uses prebuilt binaries in the tree, and `--bin DIR` skips the build.

- **Environment.** The pty starts from a clean environment: `TZ=UTC`, `LANG=C.UTF-8`, `TERM=xterm-256color`, `COLORTERM=truecolor`, a scratch `HOME`, `USER`, `LOGNAME`, `[env]` as written, every `pass_env` variable, and `PATH=<bin>:<system PATH>`. `setup` runs before the recording and `teardown` after it, even when the recording fails or prec is cancelled.
- **No private data.** `pass_env = ["NAME", …]` hands each named variable from prec's own environment to the pty and the hooks; the cast and manifest list the names, never the values, and an unset name refuses the record. `home = "/home/<name>"` (Linux only) runs the session under `unshare` in a user, mount and UTS namespace with that absolute home (bound to the scratch `HOME`, `USER` and `LOGNAME` its last part), `hostname` (default `prec`) as its host, and every path of yours still reachable; `{home}` expands to it in `cwd` and `launch`, so `cwd = "{home}/work"` starts the shell there. Before a replay, `clip`, `still` and `render` read the screen the cast shows and refuse a picture with your home path, hostname, user name, an email, a passed value, or a plan or organisation label (`Claude Max`, `someone's Organization`) or a usage limit line (`You've used 77% of your weekly limit`, `session limit · resets 3pm`), one line per finding at its shown second; `record` keeps the cast and prints them as warnings.
- **Masks.** `mask = [{ match = "<regex>" }, { rect = [col, row, cols, rows] }]`, at the top of `terminal.toml` for every shot or in a shot for its own, fills each match on the screen, wherever and whenever it shows, and each block of cells with the theme's background in every frame. The masks are written into the cast, so every replay covers them, and the scan for private data reads the screen with them applied.
- **Inset.** `inset = "4%,15%,20%,4%"` (or `--set inset=…`) places the grid in a box inside the frame, for a video's safe zone (YouTube Shorts keeps text from 4% in on the left and top to 85% across and 80% down). Like CSS padding it takes one to four sides, top, right, bottom, left, each in `%` of the frame's height (top, bottom) or width (left, right), or in pixels at the master size (`40` or `40px`). The grid is scaled to fit the box and centred in it; `--frame bare` fills the rest with the terminal's own background and `--frame window` sets the window in the box on its ground. Clips, frames from `--no-encode` and stills take it alike, and it is written into the cast, so `prec render` keeps it unless `--set inset=…` changes it.
- **Launch.** `launch` is typed hidden, then prec waits `settle` before the recording shows.
- **Tapes** hold only steps: `Type[@speed] "…"`, `Enter`, `Backspace`, `Delete`, `Tab`, `Shift+Tab`, `Escape`, `Space`, `Up`/`Down`/`Left`/`Right`, `Home`/`End`, `PageUp`/`PageDown`, `Ctrl+<key>`, `Alt+<key>`, each with an optional `@speed` and repeat count, plus `Sleep`, `Hide`, `Show`, `Screenshot`, `Wait[+Screen][@timeout] /regex/`, `Wait+Exit[@timeout]`, `Idle[@timeout] [duration]`, `Squeeze [gap] [/regex/]` or `Squeeze off`, and `Resize <cols>x<rows> [duration]`. `Wait` matches the last non-blank row of the screen, `Wait+Screen` the whole screen, and `Wait+Exit` waits until the session's shell has exited and its terminal has closed (after an `exit`, or after an app started with `exec` quits), its last output kept; `Idle 3s` waits until the screen, colours and cursor included, has not changed for 3 seconds (default 2 s, timeout 5 minutes); a timeout prints the rows it saw, and a regex sees a no-break space as a space. `Squeeze 400ms` cuts every later stretch where no letter on the screen changes (a spinner, a counter) to 400 ms, keeping typed and printed text and `Sleep` at real speed; its `/regex/` names status rows to leave out. `Resize 38x16 3s` resizes the pty one column and row at a time on an ease-in-out curve over 3 seconds (without a duration, at once); the app gets each new size as it would from a dragged window, the cast keeps each size as an asciicast `r` event, and the render keeps the text size and the output size while the window's right and bottom edges follow the grid. A tape that opens with `Hide` shows nothing before its first `Show`. The settings live in `terminal.toml`, so a tape that sets `Output`, `Set`, `Require`, `Env` or `Source` is refused. A still is taken at the tape's last `Screenshot`.
- **Sound.** On Windows, a prec built for `x86_64-pc-windows-gnu` records the app's sound through the system's per-process loopback (WASAPI process loopback, Windows 10 build 20348 or later): it captures the app's own process tree, and the app keeps playing on your speakers while recording. On macOS 14.2 or later, `record` and `clip` capture the sound of the app's own processes through a Core Audio process tap and mute them on the Mac while recording; the first recording asks for audio capture permission, and without it the clip is silent. On Linux, `record` and `clip` keep the app's own sound as `<stem>.wav` beside the cast when the app makes any; a silent app leaves no WAV. Recording is silent on your machine: for each recording prec starts its own `pipewire` and `wireplumber` (and `pipewire-pulse` for Pulse apps) under a private runtime folder, with one null sink as the only output, so it never opens a sound device or touches your session's PipeWire. The tools it needs are `pipewire`, `wireplumber`, `pw-record` and `pw-dump`, with `pipewire-pulse` for Pulse apps; without them, or if a daemon fails to start, the recording is silent and prec says so in one line. `prec doctor` shows whether they are there. `prec render` and `prec clip` mux the WAV into the master as AAC 320 kb/s, cut with the picture's hidden stretches and squeezes; `--audio-offset <seconds>` and `--audio-gain <dB>` set a render-time offset and gain. A cast that names a missing or changed WAV is refused. The pty reaches only the private sound server, never the rest of your session.
- **Closure.** `closure = "palindrome"` plays the clip forward then back, `closure = { crossfade = 0.5 }` blends its end into its start, and no closure leaves an open clip.
- **Poster.** `poster` is `"first"` (the default), `"before-closure"` (the last frame shown in full before the closure) or a number of seconds; `--poster` overrides it for one render.
- **Cancel.** TERM, INT and HUP stop everything prec started, process groups and all, run `teardown`, and exit 128 plus the signal. Recording one shot is exclusive in a tree; replays of it at different sizes, rates or themes run at once.

### Commands

| command | what it does |
|---|---|
| `shots <app>` | lists the shots in `render/terminal.toml` |
| `clip <app> <shot>` | records and writes the H.264 master, its poster and the manifest |
| `still <app> <shot>` | records and writes the 16-bit master PNG with 8-bit PNG deliveries |
| `record <app> <shot>` | records only, into an asciicast v2 cast |
| `render <cast>` | replays a cast at a chosen size, fps and theme |
| `themes [--all]` | the curated pairs, your installed Omarchy themes, and with `--all` every built-in scheme |
| `doctor` | checks Chromium, the fonts, git, the config and the cache, and names the built-in encoder |
| `skill install\|status\|uninstall` | writes the agent skill as files into the agents' skill folders, says whether it is installed and matches this version, or removes it |

Flags for `clip`, `still` and `record`:

| flag | meaning |
|---|---|
| `--app-dir DIR` | the app's folder in this repository; default the repository's top |
| `--bin DIR` | a prebuilt folder holding the app's binary; skips the build |
| `--size` | the largest delivery: `N` (square), `WxH` (even for clips), `720p`, `1080p`, `1440p` or `2160p` |
| `--derive` | more still sizes from the same master |
| `--fps` | `24`, `30`, `48`, `60` or `120` (the default) for a clip, or an NTSC rate as its exact rational, `24000/1001`, `30000/1001`, `48000/1001` or `60000/1001`, or as `23.976` (or `23.98`), `29.97`, `47.952` (or `47.95`) or `59.94`; another decimal is refused with the rational to use |
| `--poster` | a clip's poster: `first`, `before-closure` or seconds of shown time |
| `--web` | still web copies at these widths, each also at `@2x`, resampled in linear light |
| `--theme` | `app` (the default: the app's `[theme]`, else the config's theme, else `Catppuccin Mocha`), any built-in scheme, or `omarchy:<name>` |
| `--themes` | one render per theme from one recording, e.g. `"Catppuccin Latte,Catppuccin Mocha"` |
| `--font` | the font family; default JetBrainsMono Nerd Font |
| `--frame` | `window` (a window on a ground) or `bare` (the app's own ground to the edges) |
| `--fixtures DIR` | a fixture folder, passed to the app as `{fixtures}` and in the env var the recipe's `fixtures_env` names (default `PITO_<APP>_FIXTURES`) |
| `--set key=value` | `grid=120x34`, `typing=40ms`, `settle=2s`, `closure=palindrome`, `closure=none`, `closure.crossfade=0.5`, `launch=…`, `ground=#rrggbb`, `inset=4%,15%,20%,4%` |
| `--out`, `--seed` | the output folder (default `tmp/renders`) and the seed |
| `--keep-frames` | keep the raw frames under `tmp/prec/run/` until the next run of that shot |
| `--no-encode` | write a clip's frames only, with no master |
| `--allow-private` | skip the scan for private data in the picture, for a render that stays private; the manifest records `"private_allowed": true` |

`render <cast>` takes the delivery flags (`--size`, `--derive`, `--fps`, `--poster`, `--web`, `--theme`, `--themes`, `--font`, `--frame`, `--set closure…|ground=…`, `--out`, `--keep-frames`, `--no-encode`, `--allow-private`); the grid and the session come from the cast.

Input prec can't parse gets clap's short answer on stderr with exit 2; `--help` prints the full help. Refusals after parsing are one line, `prec: …`, with exit 1.

## Themes

| family | light | dark |
|---|---|---|
| Catppuccin | `Catppuccin Latte` | `Catppuccin Mocha` |
| Tokyo Night | `TokyoNightLight` | `TokyoNight` |
| Gruvbox | `Gruvbox Light` | `GruvboxDark` |
| Solarized | `Builtin Solarized Light` | `Builtin Solarized Dark` |
| GitHub | `Github` | `GitHub Dark` |
| One Half | `OneHalfLight` | `OneHalfDark` |
| Nord | `nord-light` | `nord` |

`Rose Pine`, `Dracula` and `Kanagawa` are there too, among 348 schemes: VHS v0.11.0's built-in set, vendored in `assets/vhs-themes.json` (VHS itself isn't needed). On [Omarchy](https://omarchy.org), every installed theme is `omarchy:<name>`, read at run time from `/usr/share/omarchy/themes`, `$OMARCHY_PATH/themes`, `~/.local/share/omarchy/themes` and `~/.config/omarchy/themes` (its `colors.toml`, else its `kitty.conf`).

## Configuration

prec works with no configuration. An optional `config.toml` lives at `${XDG_CONFIG_HOME:-~/.config}/prec/config.toml`, or wherever `PREC_CONFIG` points; `prec doctor` shows which file it read. An unknown key is refused.

```toml
theme = "TokyoNight"
chromium = "/opt/chromium/chrome"

[confine]
slice = "build.slice"
cpus = "4-15"
```

| key | default | meaning |
|---|---|---|
| `theme` | `Catppuccin Mocha` | the theme for an app whose `terminal.toml` has no `[theme]` |
| `chromium` | found on the `PATH` | the Chromium or Chrome binary (`PREC_CHROMIUM` overrides it) |
| `[confine]` | absent | on Linux with systemd, run Chromium in a memory-capped `systemd-run --user` scope at nice 10, and prec's own encode at nice 10 |
| `[confine] slice` | `build.slice` | the systemd slice for those scopes |
| `[confine] cpus` | unpinned | pin Chromium (with `taskset -c`) and the encode to this CPU list |
| `[confine] cpus_from`, `cpus_key` | | or read the CPU list from a shell env file's key (`cpus_key`, default `BUILD_CPUS`) |

Other environment variables: `PREC_CACHE` moves the machine cache, `PREC_DIRECT=1` runs everything unconfined (for tests) and `PREC_AUDIO=off` starts no sound daemons, so a recording is silent.

## The machine cache

Everything reusable lives in one cache, shared by every repository: `${XDG_CACHE_HOME:-~/.cache}/prec/`, or `PREC_CACHE`. Outputs and scratch stay in each repository's `tmp/`.

| folder | holds | keyed by |
|---|---|---|
| `work/<repo>/` | the build tree, where a clean tree builds at its HEAD | repo |
| `target/<repo>/` | the repo's shared cargo target dir, so every build is incremental | repo |
| `sockets/` | a recording's private sound folder, only when the run's own path is too long for its sockets; removed when the run ends | run |
| `locks/` | one lock per entry, so a prune never removes an entry being built or used | |

A `<repo>` key is the repository's name and a hash of its origin URL, so every checkout and worktree of one repository shares entries. A clean tree builds at its HEAD in the build tree and a dirty tree builds in place, both into the shared target dir; each run then copies the built binaries into its own scratch and runs them from there, so a second build never changes a binary a run is using. prec records only the working tree. The cache cleans itself: when a record or render starts, at most once a day, entries unused for 30 days are removed quietly, and an entry a run holds is never removed. prec downloads nothing.

## How it renders

- **Record.** The app runs in a pty of exactly the grid, driven by the tape at real speed. Its output bytes are kept with monotonic timestamps as an asciicast v2 cast, with the input events and `hide`, `show`, `screenshot` and `end` markers.
- **Replay.** A vendored xterm.js 5.5.0 (canvas renderer, Unicode 11 widths) runs in headless Chromium (`--disable-gpu`, sRGB), started through `env -i` with a scratch `HOME`, `TZ=UTC` and `C.UTF-8`, so your locale and fontconfig never reach it. prec steps a virtual clock at exactly 1/fps (frame n sits at n × 1001/24000 s at 24000/1001, never a rounded float), writes every cast byte up to that moment, waits for xterm to paint and screenshots the page at the target size. Hidden stretches are cut; a frame whose moment brings no new bytes reuses the previous one.
- **Encode.** A clip is one H.264 High master at the render's size and fps, encoded inside prec by pito-codecs 5.1.0 with no ffmpeg: its `quality` preset, CRF 14, no B-frames, 8-bit 4:2:0, a keyframe every two seconds, BT.709 limited range tagged in the stream. Chromium's 8-bit frames go to YUV with the BT.709 limited-range matrix and left-sited chroma; a crossfade is blended from the two frames before that. The encoder's 16 threads are fixed, because its output follows its thread count; that keeps a master byte-identical on any machine. prec reads the MP4 back and checks its frame count and size, and its audio track when it has one, before the manifest claims them. The audio is AAC-LC at 320 kb/s, 48 kHz stereo, encoded by pito-codecs in the same pass, with an edit list that skips the encoder's priming; it follows the shown timeline, with a 5 ms eased fade at each cut.
- **Atomic.** A render builds its files in its scratch folder, then moves them into the output folder and writes the manifest last, so a failed or cancelled re-render never leaves new files beside an old manifest.

## Part of PITO MD

prec is one of the open tools of [PITO MD](https://pitomd.com), made for its apps and games and free for yours. It is the terminal half of the renders: [pfx](https://docs.pitomd.com/pfx/) and Manfred render the 3D and app scenes, prec renders the TUIs and CLIs. pcod from [pito-codecs](https://github.com/gmrdad82/pito-codecs) turns prec's masters into GIFs, WebP and web MP4s, and [pito-compare](https://github.com/gmrdad82/pito-compare) draws the charts on this page.

## Contributing

Issues are welcome at [github.com/gmrdad82/prec/issues](https://github.com/gmrdad82/prec/issues): a bug with the command line, your `terminal.toml` and tape, and what `prec doctor` says, or an idea for something prec should record. Pull requests aren't taken. Please read the [code of conduct](CODE_OF_CONDUCT.md) first, and report a security issue privately as [SECURITY.md](SECURITY.md) says.

## Build and test

```
cargo build --release
bin/gate
bin/gate --fast
bin/gate --render
```

Every test runs with [cargo-nextest](https://nexte.st), in Cargo's dev profile (prec at opt-level 1, its dependencies at 3), and the integration tests in `tests/` build as one test binary, `tests/main.rs`. `bin/gate` runs ShellCheck (when it is installed), rustfmt, clippy with warnings as errors, and the unit tests. `bin/gate --fast` runs the same checks and ends with `fast gate: green`, the line a change must reach before it merges. `bin/gate --render` runs the unit and integration tests (a plain `cargo nextest run` leaves the integration tests out, through `.config/nextest.toml`'s default filter), which drive the prec binary through Chromium on Linux, and decode its masters in-process with pito-codecs to check them, with no ffmpeg (they need the prerequisites above and a systemd user session for the confinement tests). Each release carries the Linux and macOS binaries and the docs bundle, `docs-vX.Y.Z.tar.gz`, which `bin/docs-bundle` makes from `docs/site/`, the binary's `--help`, `docs/formats.md` and `CHANGELOG.md`. The README's GIFs are prec's own shot in `render/terminal.toml` and the clip it records, made GIFs by pcod; its stills are prec renders of `examples/demo`'s palette, laid side by side with ImageMagick, and its charts are pito-compare's from `docs/bench/` ([NOTICE](NOTICE)).

## Licence

<img src="docs/images/pitomd-wordmark.svg" width="320" alt="PITO MD">

The code is MIT licensed ([LICENSE](LICENSE)), © Catalin Ilinca. The prec and PITO MD names and their logos are © Catalin Ilinca, all rights reserved, and are not covered by the MIT licence ([TRADEMARKS.md](TRADEMARKS.md)). The vendored xterm.js and VHS themes keep their own MIT licences ([NOTICE](NOTICE)).
