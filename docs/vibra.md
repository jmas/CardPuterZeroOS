# Vibra

`cpz-vibra`, an SDK app with its own binary, drives a small motor from the
Grove port or the top EXT header. The selected connector's 5 V rail feeds the
motor and G14 TXD switches an NPN transistor key as PWM. G14 reaches both
the Grove yellow pin and top header pin 12.

Use the menu's `Port` row to pick `Grove` or `Top`. `Top` switches
`ext_5v_out`, for the top header's 5VOUT pin 6. Do not use G2 SDA on pin 8
as the motor signal: G2 and G3 are the board's I2C1 bus, shared by the
keyboard, battery gauge, RTC, IMU, M5IOE1 and the audio codec.

## Wiring

A 2N2222 or similar NPN transistor, a base resistor and a flyback diode are
enough:

```
Grove 5V ──┬──────────────┐
           │              │
         100nF          motor
           │              │
Grove GND ─┴── E          C
              2N2222
Signal (Grove yellow or top pin 12, G14) ── 470Ω ── B
                             │
                           10kΩ
                             │
                           GND

D1 1N5819 or 1N4007: anode to the motor's collector side, cathode to +5V
```

The app sets the Grove port to UART mode (`grove_fun`), puts G14 on its
UART TX function, opens `/dev/ttyS0` at 115200 baud and switches the selected
rail (`grove_5v_out` or `ext_5v_out`) on while the output runs. When it stops,
it takes the 5 V off first and puts G14 back to a plain low input.

UART frames give the PWM: each frame has a low start bit, eight data bits and
a high stop bit, so a byte has 1 to 9 high bits in ten. The app diffuses the
rounding between frames to make any duty from 10 to 60 percent at 11.52 kHz.
The 10 percent floor is the start bit; an idle line is high, so the 5 V rail
is enabled only after the first frame and is cut before the stream ends.

Intensity 1 to 10 maps to a 15 to 60 percent duty ceiling at full envelope,
about 0.75 to 3 V average from 5 V. Below that the pattern shape lowers the
duty towards the 10 percent floor. Check the motor's rated voltage: a 3 V
phone motor should not be held at 5 V directly.

## Screen

One screen: the pattern name, a live strip of its envelope, and an intensity
slider from 1 to 10. The accent fills the strip as the pattern plays. `ON`
or `OFF` on the right says whether the output is running. The app keeps its
own warm palette, with the icon's device red and wave orange, on every OS
theme. Behind it, contour lines of a vibration field ripple out like rings
on water, red near the centre and orange farther out, across the whole
screen.

| Key | Does |
|---|---|
| Enter, Space | Start or stop |
| Left, Right (Fn+Z, Fn+C) | Previous or next pattern |
| Up, Down (Fn+F, Fn+X) | Raise or lower intensity |
| 5, 6, 7 | Less, Mode, More |
| 8 | Menu: Power, Pattern, Intensity, Port |

The last pattern, intensity and port are kept in
`~/.config/cardputerzero/config.json` under `cpz-vibra.*`. A fresh start is
always off.

A click on the name or the strip toggles it; dragging the slider sets the
intensity.

## Patterns

| Name | Shape |
|---|---|
| Steady | Even |
| Pulse | Slow on and off |
| Throb | Fast even pulses |
| Wave | Smooth swell and fall |
| Ramp | Slow build, quick drop |
| Heartbeat | Two beats, then rest |
| Tease | Long rest, a few quick taps |
| Climb | Eight pulses, each stronger |
| Storm | Irregular bursts |
| Quake | Heavy pulses with a tremble |

## Output and safety

A 25 ms timer feeds one 288-byte UART chunk and advances the pattern. There
are no threads and no timer when stopped. The app asks the shell to run in
the background (`X-Gh0st-Background=true`), so the vibration keeps going when
another app is in front or the device is locked. The stream stops on a second
Enter or Space, when the menu, Help or a dialog covers the page, and when the
app closes.

The app switches the selected 5 V rail off whenever it stops. If the process
is killed abruptly the rail can stay on, so keep the motor driver's
transistor key in place and do not connect the motor straight across 5 V.

Start at a low intensity. The Grove rail is rated under 500 mA; a phone
vibration motor's typical draw is well under that, but check its stall
current and the top header's limit. A motor rated 3 V should get PWM or a series resistance rather than
a steady 5 V.
