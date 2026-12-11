# Storyboard: Zancudo

One 16:9 YouTube video, 1920 x 1080 at 30 fps. The data is `src/timeline.ts`; this page is the idea
behind it.

**Status: the robot is not built.** The only moving pictures that exist are the simulator's, and
they are labelled as simulation on screen and in the voice. Every other slot is a placeholder
that says what to film. Nothing in this video may show the simulator as if it were the robot.

## Concept

**"12 servos, 1 wire."** The viewer first sees a four-legged robot walk, and hears that this is
the firmware walking in a simulator. Then they understand the idea that makes it buildable:
twelve servos share one data wire, each with its own number, and the robot's motion is
calculated, not recorded. At the end they can build one leg on a bench stand, test it alone,
and then the whole robot, with the manual open beside them.

- **Voice:** short lines in English, one idea each. Lines are in `SHOTLIST.md`.
- **Look:** the assembly manual, moving.
- **Rule:** one leg before four. The video stops after the first leg and tests it, as the build does.

## Reads

| When | Segment | The viewer must understand |
| --- | --- | --- |
| 0:00 | Hook (simulation, then footage) | it walks, and so far only in simulation |
| 0:20 | Title | |
| 0:25 | How it works: one wire | twelve servos, one cable chain per leg, every servo has a number |
| 0:47 | Parts | what to print and what to buy |
| 1:09 | Fit test, inserts | one small print checks the servo before the big ones |
| 1:31 | Servo IDs | number every servo before it is screwed in, one at a time |
| 1:47 | A: one leg on the stand | three servos, centred, in a fixed order; the bracket's screws go in before the hip servo |
| 3:11 | Bench test | the leg draws a step in the air at low torque; this is where assumptions get checked |
| 3:25 | B: body | each leg drops into a corner with its servo; read the numbers |
| 3:59 | C: deck and wiring | power is a star from one board, signal is three wires to the adapter |
| 4:47 | D: battery | last in, first out |
| 5:01 | First stand, what went wrong, first walk | arm, stand, stop with Enter; one honest failure; the measured speed next to the simulated one |
| 5:39 | The trot, in simulation | what is not good yet |
| 5:49 | End | where the files are |

Times are from `SHOTLIST.md` with placeholder lengths; they move when real clips arrive.

## Filming notes

- Camera above the table looking down for build steps, on a plain light surface.
- Keep the top-left and both bottom corners free of anything important: overlays sit there.
- One step per clip. Start recording, wait a second, do the step once, slowly, wait a second.
- For the bench test and the first stand, keep the laptop's console in frame once: the numbers
  it prints are part of the story.
- Film the first stand and the first walk even if they go wrong. One honest failure stays in.
- `./prepare.sh` renders the two simulator clips (`sim-walk`, `sim-trot`) from `../sim`.
