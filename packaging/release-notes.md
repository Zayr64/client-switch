punktfunk for the Nintendo Switch: stream games from your PC to a Switch 1 running Atmosphère.

## What's new in 1.3.0

- **Less delay in Smoothness.** With the buffer on *Automatic*, Smoothness now waits for one
  frame instead of two. It shows as many pictures a second, one refresh sooner, and the delay
  holds steadier. A buffer you pick yourself stays as you set it.
- **Frames taken later, closer to the screen.** In both modes the app learns how much time
  the console needs to draw a frame and takes the newest picture as late as it safely can,
  up to 2 ms later than before. In *Low latency* the frame is no longer taken early to wait for
  packets. That early take sometimes held a picture back a whole refresh.
- **Steadier audio on a shaky Wi-Fi.** When the network goes quiet for a moment, the sound
  fills the gap instead of cutting out and drifting behind the picture. Audible drops in a
  session fell from about 40 to between 0 and 16.
- **No more stream stuck at a low bitrate.** Some streams could start at about 8 Mb/s and take
  several minutes to climb back. Every stream now starts at about 8 Mb/s and climbs to the
  20 Mb/s ceiling on its own.
- **Handheld gyro from the console itself.** In handheld mode, motion now comes from the
  console's own sensor, which turns one to one with the console. The right Joy-Con's sensor
  read 10–20% too much. To keep the Joy-Con's gyro, see the
  [manual](https://github.com/punktfunk/client-switch/blob/main/docs/tester.md).
- **Guide and Quick Access in the dial work.** Picking them opens the Steam overlay or Steam's
  quick access menu on the PC. The Steam overlay needs Steam's guide-button shortcuts setting.
- **A sleeping PC wakes only when Auto-wake is on.** With Auto-wake off, OK on a sleeping host
  connects without waking it. The host menu's *Wake* still wakes it.
- **Leaving Pair withdraws the request.** Pressing Back while waiting for access cancels the
  request on the host too.
- **Typed addresses work with a port or IPv6.** An address pasted as `host:port`, or an IPv6
  address in brackets, is now saved correctly and can be dialled.
- **Fewer motion packets.** Motion goes out only when the sensor has a new reading.
- **The latency figure now runs to the screen.** The end-to-end figure in the statistics now
  stops when the picture reaches the display, not when the app hands it over. It reads a few
  milliseconds higher than in 1.2.0 for the same delay.
- **A warning when the CPU runs below stock.** If an overclock tool drops the CPU below
  1020 MHz, the log says so. Streaming suffers at that clock.

Earlier versions: [1.2.0](https://github.com/punktfunk/client-switch/releases/tag/v1.2.0),
[1.1.0](https://github.com/punktfunk/client-switch/releases/tag/v1.1.0),
[1.0.0](https://github.com/punktfunk/client-switch/releases/tag/v1.0.0).

## Install

Copy `punktfunk.nro` to `/switch/punktfunk/` on the SD card, then open it by **holding R
while launching any installed game** (or from Sphaira). Applet mode, for example launching
from the Album, does not work.

See the [manual](https://github.com/punktfunk/client-switch/blob/main/docs/tester.md) for
pairing, controls and reporting a problem.

## What works

- **720p at 60 fps handheld**, tested extensively, with good performance and low latency.
- **H.264 and HEVC**, decoded by the console's hardware decoder, and **PyroWave**
  (experimental), decoded on the GPU.
- **Joy-Cons and the Pro Controller**, with HD rumble, gyro and the touch screen.
- **Stereo audio.**
- **Handheld gyro** from the console's own sensor, or the Joy-Con's if you prefer.
- **Automatic bitrate**, capped at 20 Mb/s because the Switch's Wi-Fi is modest. You can set
  a fixed bitrate in the settings.
- **Two presentation modes.** *Smoothness* gives a very smooth stream at an acceptable
  latency. *Low latency* lowers the delay further, at the cost of some smoothness.

## Known limits

- Docked play has been tested less than handheld.
- At stock clocks it works, but raising the CPU clock makes the menu smoother and lowers the
  stream's latency.
- No launching from the Album (applet mode).
- No USB keyboard or mouse yet.

## Licence

The source is MIT OR Apache-2.0. `punktfunk.nro` is GPL-3.0-or-later because it links
FFmpeg's `nvtegra` NVDEC driver. Its corresponding source is this repository at this tag,
plus the FFmpeg recipe named in `THIRD-PARTY-NOTICES.txt`. `punktfunk.elf` is the unstripped
build, for resolving crash offsets.
