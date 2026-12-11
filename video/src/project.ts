/** What this video is about: names, links, thumbnail words, the parts card, the YouTube text. */
import { Project } from "./kit/types";

export const PROJECT: Project = {
  slug: "zancudo",
  name: "Zancudo",
  titleLines: ["Zancudo"],
  kicker: "Full build guide",
  author: "Juan Manuel Young Hoyos",
  handle: "@Youngermaster",
  org: "Project Olivaw",
  repo: "github.com/Project-Olivaw/zancudo",
  links: [
    { what: "Models, manual, parts list, firmware", url: "github.com/Project-Olivaw/zancudo" },
  ],
  hero: "hero",
  map: "map",
  thumb: { lines: ["12 SERVOS", "1 WIRE"], badge: "4 LEGS" },
  parts: {
    items: [
      ["part-servo", "12", "STS3215 servos"], ["part-body", "1", "body"], ["part-deck", "1", "deck"], ["part-hip_bracket", "4", "hip brackets"],
      ["part-thigh", "4", "thighs"], ["part-shin", "4", "shins"], ["part-foot", "4", "TPU feet"], ["part-esp32", "1", "ESP32"],
    ],
    footer: "plus 2 bus servo adapters, an IMU, a 5 V converter, a 3S LiPo, a fuse and 110 screws · full list in the manual",
  },
  youtube: {
    titles: [
      "A walking robot dog on 12 servos and one wire (3D printed)",
      "I designed a quadruped in simulation first. Then I built it",
      "Zancudo: 12-servo quadruped, full build guide (STS3215, ESP32, Rust)",
    ],
    about:
      "A four-legged robot with three serial bus servos per leg, all twelve on one data wire. It walks with calculated motion: inverse kinematics and a foot path, no recorded poses.\nEverything is free and open: models, assembly manual (PDF), firmware in Rust and the MuJoCo simulator the gait was designed on.",
    partsLine:
      "Parts: 12 x Feetech STS3215 (12 V), ESP32 DevKit V1, 2 x Waveshare Bus Servo Adapter (A), GY-6500 IMU, MP1584 5 V converter, 3S 2200 mAh LiPo, 15 A fuse, M3 and M2 screws, heat-set inserts. PETG and TPU.",
    tags: "quadruped robot, robot dog, sts3215, feetech, serial bus servo, esp32, rust embedded, mujoco, inverse kinematics, 3d printed robot, robot build",
  },
};
