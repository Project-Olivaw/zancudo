/**
 * The whole video as data. A `slot` is a piece of your footage: it shows a placeholder until
 * footage/<id>.mp4 exists. A `card` is drawn in code (title, chapter, parts, pairs, end, or your own scene).
 *
 * The order that works: hook (the robot doing its thing), title, how it works, parts, the build,
 * first run, end card. Lines to say are one idea each; leave `say` empty when hands are enough.
 */
import { Seg, card, slot } from "./kit/types";

// With an assembly manual (docs/manual), the build chapters come from its steps instead of being typed here:
//   import stepsJson from "../../docs/manual/steps.json";
//   import { Step, stepSegments } from "./kit/types";
//   const builds = stepSegments(stepsJson as Step[], { shots: { A1: ["what to film", "what to say"] }, chapters: { A: ["Base", "what it is"] } });
// and `...builds` goes into the list below. See jansen-walker/video/src/timeline.ts.

export const TIMELINE: Seg[] = [
  slot({ id: "hook", chapter: "Intro", secs: 12, film: "TODO the finished robot doing the thing, your best 12 seconds", say: "TODO the promise of the video in one sentence." }),
  card("title", "Intro", "title", "TODO", "Full build guide", 5),
  slot({ id: "build", chapter: "Build", title: "TODO", film: "TODO", say: "TODO" }),
  slot({ id: "run", chapter: "First run", secs: 14, film: "TODO first power-on", say: "TODO" }),
  card("end", "First run", "end", "Build your own", "", 10, "Everything is on GitHub. If you build one, show me."),
];
