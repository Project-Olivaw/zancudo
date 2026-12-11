"""Manual text, part 3: the deck and its wiring, the battery, first power."""
BLOCKS = [
    ("h", "C  Deck"),
    ("step", "C1", "Boards onto the deck", "", [(1, "deck"), (1, "esp32"), (1, "adapter"), (1, "imu"), (1, "buck"),
                                               (1, "power"), (4, "M2")], "c1",
     "The servo adapter stands on its four pillars with four M2 screws. The ESP32 sits between the two cable-tie "
     "slots, USB port towards the edge, held by a cable tie over foam tape. The IMU, the 5 V converter and the "
     "power board go on foam tape. **The IMU must lie flat and square to the deck:** it is how the robot knows "
     "it has fallen.", 8.0),
    ("h", "C2  Wiring"),
    ("p", "Do the wiring with the deck lying beside the body, then close it. Power first:"),
    ("img", "wiring-power", 0.92),
    ("p", "Each leg's chain of three servos ends in one cable that comes into the bay through its window and up "
          "through the deck's port to one header on the power board: four chains, none carrying more than three "
          "servos. Then the signals:"),
    ("img", "wiring-signals", 0.92),
    ("table", ["From", "To", "Wire"], [
        ["battery +", "fuse holder, then switch, then power board +", "16 AWG"],
        ["battery -", "power board GND", "16 AWG"],
        ["power board", "four leg chains (three-pin servo cables)", "servo cable"],
        ["power board", "adapter screw terminal, + and GND", "22 AWG"],
        ["power board", "5 V converter in; converter out to ESP32 VIN and GND", "22 AWG"],
        ["adapter servo port", "a spare header on the power board (carries the data line)", "servo cable"],
        ["ESP32 TX2 (GPIO17), RX2 (GPIO16), GND", "adapter RXD, TXD, GND; jumper on A", "jumper wires"],
        ["ESP32 D21, D22, 3V3, GND", "IMU SDA, SCL, VCC, GND", "jumper wires"]]),
    ("warn", "Set the 5 V converter to 5.0 V with a multimeter **before** connecting the ESP32 to it. Check the "
             "polarity of every servo header against a servo cable before plugging one in: the pin order of the "
             "cable is an assumption until you have one in your hand. Details and the reasons for the fuse and the "
             "wire sizes: [wiring and power](../04-wiring-and-power.md)."),
    ("step", "C3", "Close the deck", "", [(4, "M3x8")], "c3",
     "Tuck the cables into the bay, clear of the battery's space in the middle, and lower the deck onto the four "
     "posts. Four M3 x 8.", 8.0),

    ("h", "D  Battery"),
    ("step", "D1", "Battery and door", "", [(1, "battery"), (1, "battery_door"), (2, "M3x8")], "d1",
     "Robot on its back, switch off. The pack lies in the middle of the bay with its leads towards the rear; the "
     "door's two rails press it against the deck. Two M3 x 8 into the door posts. Plug the battery in last, and "
     "unplug it whenever the robot is not in use.", 8.0),
    ("img", "done", 0.70),

    ("h", "First power"),
    ("p", "Nothing here is a walk yet. The order matters: flash and calibrate with the robot lying on its belly or "
          "hanging from a strap, legs free."),
    ("table", ["Do", "Expect", "Page"], [
        ["Flash the firmware over USB, battery unplugged", "the console prints its banner and `servos 0/12`", "[flash](../05-flash.md)"],
        ["Switch on, type `status`", "`servos 12/12`, a supply voltage above 11 V, no faults", "[flash](../05-flash.md)"],
        ["Calibrate each joint", "every joint reads near 2048 with the leg straight down", "[calibrate](../06-calibrate.md)"],
        ["`arm` with the legs in the air", "the legs gather slowly; Enter drops them at once", "[first stand](../07-first-stand.md)"],
        ["`arm` on the table", "it stands, level, 112 mm at the hip", "[first stand](../07-first-stand.md)"],
        ["`v 20 0 0`, repeated", "it walks, one foot at a time", "[first walk](../08-first-walk.md)"]]),
    ("table", ["If", "Look at"], [
        ["`servos 0/12`", "TX and RX swapped at the adapter, jumper not on A, adapter without 12 V"],
        ["`servos 9/12`", "one leg's chain is unplugged: the missing numbers are that leg's"],
        ["a leg moves the wrong way", "a servo in the wrong place: read the numbers against step B3"],
        ["it sits down by itself after three seconds", "nothing is wrong: it does that when no command arrives"],
        ["anything else", "[troubleshooting](../09-troubleshooting.md)"]]),
    ("good", "When it has stood, walked and been measured, replace this manual's warning on the first page with the "
             "date, and each drawing that turned out wrong with a photograph."),
]
