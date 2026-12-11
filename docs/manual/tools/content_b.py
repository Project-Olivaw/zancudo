"""Manual text, part 2: one leg on the bench stand, then the body."""
BLOCKS = [
    ("h", "A  One leg, on the bench stand"),
    ("p", "The first leg is the front left one: servos 1, 2 and 3. It is built hanging from the stand, where it can "
          "move freely and be tested alone. Each servo must be **centred** (it reads 2048) before a horn or a part "
          "goes on it; in the pictures the leg is drawn slightly bent so the parts can be told apart, but you build "
          "it straight down."),
    ("step", "A1", "Abduction servo onto the stand", "servo 1", [(1, "bench_stand"), (1, "servo"), (4, "M2")], "a1",
     "Feed the cable through the window, seat the back of the servo against the upright and drive four M2 screws "
     "from behind. The horn points away from the upright. Snug, not tight: the screws cut their own thread in the case.", 7.0),
    ("step", "A2", "Hip bracket onto the horn", "", [(1, "hip_bracket"), (4, "M3x6")], "a2",
     "Bracket A for this leg. Its small plate goes flat on the horn, the shelf points away from the stand. Four "
     "M3 x 6 from inside the bracket into the horn. **Do this before the next step:** the hip servo will cover these screws.", 7.0),
    ("step", "A3", "Hip servo into the bracket", "servo 2", [(1, "servo"), (4, "M2")], "a3",
     "The servo stands on the shelf with its horn at the bottom, facing outwards. Four M2 screws through the "
     "bracket's back wall into the back of the servo. Lead its cable out through the wall's window.", 7.0),
    ("step", "A4", "Thigh onto the hip horn", "", [(1, "thigh"), (4, "M3x6")], "a4",
     "Flanges towards the stand, the round hole at the bottom. With the servo centred the thigh points straight "
     "down. Four M3 x 6 into the horn.", 7.5),
    ("step", "A5", "Knee servo onto the thigh", "servo 3", [(1, "servo"), (4, "M2")], "a5",
     "From the inner side, between the flanges: the horn goes into the round hole, and the face of the servo "
     "lies against the thigh. Four M2 screws from the outer face through the thigh into the servo.", 7.5),
    ("step", "A6", "Shin onto the knee horn", "", [(1, "shin"), (4, "M3x8")], "a6",
     "The shin's hub goes into the round hole from the outer side and meets the horn. With the servo centred the "
     "shin points straight down, in line with the thigh. Four M3 x 8 into the horn.", 7.5),
    ("step", "A7", "Foot", "", [(1, "foot"), (1, "M3x10")], "a7",
     "Push the TPU foot over the tongue at the end of the shin until the holes line up, then one M3 x 10 through "
     "the foot into the shin's insert. Stop when the head touches: TPU squashes.", 7.5),
    ("step", "A8", "Chain the cables and test", "", [], "a8",
     "Clamp the stand down. One cable from the adapter to servo 1, one from 1 to 2, one from 2 to 3, each with "
     "enough slack for the joint it crosses. Then run every check in "
     "[one leg on the bench](../03-one-leg-on-the-bench.md) before building another leg.", 7.5),
    ("good", "Stop here until the bench checks pass. They tell you which way this servo counts, whether the horns "
             "are on the right tooth, and how much load a joint sees. Three more legs built on a wrong assumption "
             "are three legs to take apart."),
    ("h", "A, three more times"),
    ("p", "Take the leg off the stand by its four M2 screws: the abduction servo stays with the leg. Build the other "
          "three on the stand the same way and give each the same bench test."),
    ("table", ["Leg", "Servos", "Bracket", "Difference from the first"], [
        ["front left", "1, 2, 3", "A", "the one above"],
        ["front right", "4, 5, 6", "B", "a mirror image: thigh and shin on the other side of the bracket"],
        ["rear left", "7, 8, 9", "B", "as the front left, turned to face backwards"],
        ["rear right", "10, 11, 12", "A", "as the front right, turned to face backwards"]]),
    ("note", "Thigh, shin and foot are the same parts on every leg; only the bracket has a left and a right. On the "
             "robot the knees of the front legs point forwards and those of the rear legs backwards, feet under the "
             "body."),

    ("h", "B  Body"),
    ("step", "B1", "Switch", "", [(1, "body"), (1, "switch")], "b1",
     "Solder its two wires first (it sits in the battery's positive lead, after the fuse), then press the switch "
     "into the opening in the left wall from outside until it snaps.", 6.5),
    ("step", "B2", "A leg into each corner", "x 4", [(4, "M2")], "b2",
     "Lower the leg so its abduction servo sits in the corner, its back against the inner wall and its cable "
     "through the window into the bay. Four M2 screws from inside the bay, through the wall, into the servo. "
     "Front left first, then the other three.", 8.0),
    ("step", "B3", "Check the numbers", "", [], "b3",
     "Before going on, read the number written on every servo against this picture. Front is the end the knees of "
     "legs 1 to 6 point to.", 7.5),
]
