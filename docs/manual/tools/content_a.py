"""Manual text, part 1: how it works, parts, printing, the fit test, inserts, servo IDs."""
CATALOG = {
    "M3x6": ("M3 x 6", 6), "M3x8": ("M3 x 8", 8), "M3x10": ("M3 x 10", 10),
    "insert": ("M3 insert", "insert"),
    "M2": ("M2 x 6 self-tapping", "part-m2"),
    "body": ("body", "part-body"), "deck": ("deck", "part-deck"), "battery_door": ("battery door", "part-battery_door"),
    "hip_bracket": ("hip bracket", "part-hip_bracket"), "thigh": ("thigh", "part-thigh"), "shin": ("shin", "part-shin"),
    "foot": ("foot (TPU)", "part-foot"), "bench_stand": ("bench stand", "part-bench_stand"),
    "fit_servo": ("fit test", "part-fit_servo"),
    "servo": ("STS3215 servo, 12 V", "part-servo"), "esp32": ("ESP32 DevKit V1", "part-esp32"),
    "adapter": ("Bus Servo Adapter (A)", "part-adapter"), "buck": ("5 V converter", "part-buck"),
    "imu": ("GY-6500 IMU", "part-imu"), "power": ("power board", "part-power"), "battery": ("LiPo 3S 2200", "part-battery"),
    "switch": ("rocker switch", "part-switch"),
}

BLOCKS = [
    ("h", "How this manual works"),
    ("warn", "**This robot has not been built yet.** The manual was written from the CAD model, before any part was "
             "printed. Every picture is a drawing of that model, and every fit is a calculation. The first thing you "
             "print is a test piece that checks the assumptions about the servo; if it does not fit, stop and fix "
             "[`hardware/params.toml`](../../hardware/params.toml) before printing anything else."),
    ("p", "Zancudo is four small builds: a **leg**, four times; the **body** that the legs drop into; the **deck** "
          "with the electronics; and the **battery** behind a door in the belly. The first leg is built on a bench "
          "stand and tested there, alone, before the other three exist."),
    ("img", "map", 0.80),
    ("p", "In every picture the **coloured** parts are the ones you add in that step. **Pale** parts are already "
          "there. A blue arrow shows the way a part goes on. Small black screws are the M2 self-tapping screws that "
          "hold a servo by its case."),
    ("screws",),
    ("table", ["Build", "What it is", "Steps"], [
        ["A  leg", "Three servos, a bracket, a thigh, a shin and a foot. The first on the bench stand", "A1 to A8"],
        ["B  body", "The tray the four abduction servos sit in, and the switch", "B1 to B3"],
        ["C  deck", "The lid, with the controller, the servo adapter, the IMU and the power board", "C1 to C3"],
        ["D  battery", "The pack and its door, last", "D1"]]),

    ("h", "Parts"),
    ("p", "Printed, 17 pieces for the robot and two for the bench:"),
    ("parts", [(1, "body"), (1, "deck"), (1, "battery_door"), (4, "hip_bracket"), (4, "thigh"), (4, "shin"), (4, "foot"),
               (1, "bench_stand"), (1, "fit_servo")]),
    ("p", "Bought. The full list with what is owned and what is still to buy is in "
          "[`hardware/bom.md`](../../hardware/bom.md):"),
    ("parts", [(12, "servo"), (1, "esp32"), (2, "adapter"), (1, "buck"), (1, "imu"), (1, "power"), (1, "battery"),
               (1, "switch")]),
    ("p", "One adapter stays on the bench with the laptop; the other rides on the robot. The power board is a piece "
          "of perfboard you solder yourself: [wiring and power](../04-wiring-and-power.md)."),
    ("table", ["Hardware", "Count", "Where"], [
        ["M3 x 6 button head", "32", "every bracket and every thigh onto its servo horn"],
        ["M3 x 8 button head", "22", "16 shins onto their horns, 4 deck, 2 battery door"],
        ["M3 x 10 button head", "4", "one per foot"],
        ["M3 heat-set insert", "10", "4 deck posts, 2 door posts, 4 shins"],
        ["M2 x 6 self-tapping", "52", "48 hold the servos by their cases, 4 hold the adapter"]]),
    ("note", "The servo's accessory bag should hold its horn, the horn's centre screw and a few small screws. What is "
             "in the bag, and whether the M2 screws listed here are the right thread for the holes in the case, is "
             "not confirmed: check it with the fit test before buying sixty of them."),
    ("p", "**Tools:** a soldering iron (inserts, power board), a 2 mm hex driver, a small cross-head driver, side "
          "cutters, a multimeter, and a clamp or two wood screws for the bench stand."),

    ("h", "Printing"),
    ("p", "PETG for everything that carries load, TPU for the feet, PLA is enough for the battery door. These "
          "settings are a starting point, not a tested recipe: 0.2 mm layers, 4 walls, 30 to 40 % infill, no "
          "supports except where the table says so."),
    ("table", ["Part", "Qty", "Lay it on the bed"], [
        ["fit test", "1", "flat. Print it first"],
        ["bench stand", "1", "on its side, so the upright and the base are both walls"],
        ["body", "1", "floor down, open top"],
        ["deck", "1", "underside down"],
        ["battery door", "1", "outer face down, rails up"],
        ["hip bracket A", "2", "horn face down. Front left and rear right"],
        ["hip bracket B", "2", "horn face down. The mirror image: front right and rear left"],
        ["thigh", "4", "outer face down, flanges up. The same part on all four legs"],
        ["shin", "4", "outer face down, hub up"],
        ["foot", "4", "flat face down, in TPU"]]),
    ("p", "The print files are in [`hardware/cad/stl`](../../hardware/cad/stl), one per part, already turned to "
          "the orientation above. About 290 g of PETG in total."),

    ("h", "Fit test"),
    ("p", "Print `fit_servo` before anything else. Twenty minutes of printing checks every assumption the leg makes "
          "about a servo nobody has measured yet."),
    ("img", "fit-servo", 0.62),
    ("table", ["Check", "It is right when", "If not"], [
        ["Lay a servo on the plate, its back on the four small holes", "all four holes line up with holes in the case",
         "measure the real spacing and correct `[servo]` in `params.toml`"],
        ["Drive one M2 screw through the plate into the case", "it bites and pulls the servo down without splitting anything",
         "the thread or the depth is different: note what the bag's screws are"],
        ["The servo's cable and plug through the window", "the plug passes without force", "widen `cable_window_mm`"],
        ["Hold a horn on the four counterbored holes", "an M3 x 6 goes through the plate into each horn hole and tightens",
         "check the horn's hole circle and thread"],
        ["Press an insert into the single hole", "it goes in straight with the iron and holds a screw", "adjust `insert_hole_mm`"]]),

    ("h", "Inserts"),
    ("p", "Ten brass inserts, pressed in with the soldering iron: set it a little above the temperature you print "
          "PETG at, rest the insert on the hole, and let its own weight and the heat take it down until it is flush. "
          "Do not push."),
    ("imgs", [("ins-body-top", "4 in the deck posts, from above"), ("ins-body-under", "2 in the door posts, from below")], 2),
    ("imgs", [("ins-shin", "1 in each shin, from the outer face")], 1),

    ("h", "Give every servo its number first"),
    ("warn", "All twelve servos leave the factory as number 1. Give each its own ID **before it is screwed into "
             "anything**, one servo on the cable at a time, and write the number on its case. Two servos with the "
             "same ID on one wire both answer at once, and finding them means taking the robot apart."),
    ("img", "wiring-bench", 0.92),
    ("table", ["Leg", "Abduction", "Hip", "Knee"], [
        ["front left", "1", "2", "3"], ["front right", "4", "5", "6"],
        ["rear left", "7", "8", "9"], ["rear right", "10", "11", "12"]]),
    ("p", "The commands, and what each should print, are in [set the servo IDs](../02-set-servo-ids.md). The same "
          "page centres each servo: a centred servo is what lets the horn go on at the right angle in the steps "
          "that follow."),
]
