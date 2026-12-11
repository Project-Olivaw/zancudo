/**
 * The whole video as data. A `slot` is a piece of your footage: it shows a placeholder until
 * footage/<id>.mp4 exists. A `card` is drawn in code. Build steps come from the assembly manual
 * (docs/manual/steps.json), so the video and the manual cannot drift apart.
 *
 * The robot is not built yet: the only clips that exist are the simulator's (`./prepare.sh`), and
 * their lines say that they are simulation. Keep it that way until there is footage of the robot.
 */
import stepsJson from "../../docs/manual/steps.json";
import { C } from "./kit/theme";
import { Seg, Step, card, slot, stepSegments } from "./kit/types";

/** What to film and what to say for each manual step. Steps not listed are left out of the video. */
const SHOTS: Record<string, [film: string, say: string]> = {
  A1: ["Side view of the stand: cable through the window, servo against the upright, four small screws from behind", "Leg one starts on a stand. The first servo swings the leg sideways."],
  A2: ["Bracket onto the horn, four screws from inside the bracket", "The bracket goes on now. The next servo will cover these screws."],
  A3: ["Second servo onto the shelf, four screws through the back wall", "The second servo swings the leg forward and back."],
  A4: ["Thigh onto the horn, pointing straight down, four screws", "Servo centred, thigh straight down."],
  A5: ["Third servo in from behind the thigh, horn into the round hole, screws from the front", "The third servo is the knee. It rides on the thigh."],
  A6: ["Shin onto the knee horn, straight down, four screws", ""],
  A7: ["Push the TPU foot on, one screw", "A soft foot, and that is one leg."],
  A8: ["Three cables chained, stand clamped. Then the leg tracing a step in the air, console in frame", "One cable in, one cable on to the next servo. Now test it, alone, before building three more."],
  B1: ["Switch pressed into the wall from outside", ""],
  B2: ["A finished leg lowered into its corner, four screws from inside the bay. Then all four, sped up", "Each leg drops into a corner, servo and all."],
  B3: ["Top view: a finger pointing at the number written on each servo", "Read the numbers. One to three front left, then front right, rear left, rear right."],
  C1: ["Boards onto the deck, top view", "On top: an ESP32, the servo adapter, a motion sensor and a small power board."],
  C3: ["Cables tucked in, deck down, four screws", ""],
  D1: ["Robot on its back, battery in, door on, two screws", "Battery last. Switch off first."],
};

/** Trims for step clips once the footage exists: seconds inside the clip. Example: a1: { in: 2, out: 14 }. */
const TRIMS: Record<string, { in?: number; out?: number; mute?: boolean }> = {};

const CHAPTER: Record<string, [name: string, makes: string]> = {
  A: ["One leg", "three servos"],
  B: ["Body", "four legs in"],
  C: ["Deck", "boards, wiring"],
  D: ["Battery", "last in"],
};

const builds = stepSegments(stepsJson as Step[], {
  shots: SHOTS,
  chapters: CHAPTER,
  trims: TRIMS,
  after: {
    A8: [slot({ id: "bench", chapter: "One leg", title: "Bench test", pic: "wiring-bench", secs: 14, film: "The console printing loads and temperature after the leg test; then the horn turning for the direction check", say: "This is where the guesses get checked: which way the servo counts, and how hard a joint works." })],
    C1: [
      card("power", "Deck", "pairs", "Power", "", 12, "Power is a star. Every leg has its own cable to one board, behind one fuse.", {
        pairs: {
          left: "From",
          right: "To",
          rows: [["battery +", "15 A fuse, switch", C.red], ["switch", "power board", C.red], ["power board", "4 leg chains", C.yellow], ["power board", "5 V converter", C.blue], ["5 V converter", "ESP32 VIN", C.blue], ["battery -", "power board GND", C.green]],
          note: "No cable carries more than three servos · set the converter to 5.0 V before connecting the ESP32",
        },
      }),
      card("signals", "Deck", "pairs", "Signals", "", 12, "And the signal is three wires to the adapter, which turns two pins into one shared wire.", {
        pairs: {
          left: "ESP32",
          right: "Goes to",
          rows: [["TX2 (GPIO17)", "adapter RXD", C.green], ["RX2 (GPIO16)", "adapter TXD", C.blue], ["GND", "adapter GND", C.yellow], ["D21", "IMU SDA", C.red], ["D22", "IMU SCL", C.red]],
          note: "Adapter jumper on A · its servo port goes to the power board's data rail",
        },
      }),
    ],
  },
});

export const TIMELINE: Seg[] = [
  slot({ id: "sim-walk", chapter: "Intro", title: "Simulation, not the robot", secs: 12, mute: true, film: "Simulation, made by ./prepare.sh: the firmware walking the model in MuJoCo. Replace with the real robot walking once it does", say: "This is a simulation. The code that will run on the robot is walking it." }),
  slot({ id: "hook", chapter: "Intro", secs: 8, film: "The real robot walking across the floor, low angle, side on. Until it exists this slot stays a placeholder", say: "Twelve servos, one wire, and no recorded poses. Here is how to build it." }),
  card("title", "Intro", "title", "Zancudo", "Full build guide", 5),
  card("how", "How it works", "pairs", "One wire, twelve numbers", "", 22, "Every servo sits on the same data wire and answers to its own number. Fifty times a second the robot asks all twelve where they are, works out where each foot should be, and tells them where to go.", {
    pairs: {
      left: "Leg",
      right: "Servo numbers",
      rows: [["front left", "1  2  3", C.blue], ["front right", "4  5  6", C.green], ["rear left", "7  8  9", C.yellow], ["rear right", "10  11  12", C.red]],
      note: "abduction, hip, knee · 1 Mbit/s · one read and one write per cycle",
    },
  }),
  card("parts", "Parts", "parts", "What you need", "17 printed pieces", 12, "Seventeen printed pieces, twelve servos, an ESP32. Files and the manual are free, link below."),
  slot({ id: "print", chapter: "Parts", title: "Printing", film: "The bed with the body on it, or a timelapse", say: "PETG for the structure, TPU for the feet." }),
  slot({ id: "fit", chapter: "Fit test", title: "Fit test", pic: "fit-servo", secs: 12, film: "A servo laid on the small test plate, one screw driven, the plug through the window, a horn held on its holes", say: "Print this first. It checks every hole against a real servo before the big prints." }),
  slot({ id: "inserts", chapter: "Fit test", badge: "10", title: "Heat-set inserts", pic: "ins-body-top", film: "Soldering iron sinking one insert into a deck post, close-up", say: "Ten brass inserts, set with a soldering iron." }),
  slot({ id: "ids", chapter: "Servo IDs", badge: "12", title: "Number every servo", pic: "wiring-bench", secs: 16, film: "One servo on the adapter, the set-id command on the laptop, then writing the number on the case with a marker", say: "Every servo leaves the factory as number one. Give each its own, one at a time, before it is screwed into anything." }),
  ...builds,
  slot({ id: "stand", chapter: "First run", title: "First stand", secs: 14, film: "Robot on its belly on a towel. Type arm: it gathers its legs and stands. Then Enter: it drops", say: "Arm, and it stands. Enter, and it lets go. Always." }),
  slot({ id: "fail", chapter: "First run", title: "What went wrong", secs: 10, film: "The first thing that went wrong: a leg the wrong way, a fault on the console, a fall. Keep it", say: "TODO after the build: say what went wrong and what fixed it." }),
  slot({ id: "walk", chapter: "First run", title: "First walk", secs: 14, film: "The walk along a tape measure on the floor, stopwatch visible", say: "TODO after the build: the measured speed, next to the simulated 51 millimetres per second." }),
  slot({ id: "sim-trot", chapter: "First run", title: "Simulation: the trot", secs: 10, mute: true, film: "Simulation, made by ./prepare.sh: the trot in MuJoCo", say: "In simulation the trot is rough. That is the next thing to fix." }),
  card("end", "First run", "end", "Build your own", "", 10, "Everything is on GitHub. If you build one, show me."),
];
