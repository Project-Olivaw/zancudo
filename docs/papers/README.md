# Reading list

What to read around this robot, in the order it becomes useful. Every link here was opened
while the repository was written (December 2026); a few publishers refuse automated requests,
and those are marked "DOI checked through Crossref". Nothing is cited from memory.

## The servo and its bus

Start here. Zancudo's `zancudo-sts` crate was written from these, not from a summary.

- Waveshare, [ST3215 servo wiki](https://www.waveshare.com/wiki/ST3215_Servo) and
  [documentation page](https://docs.waveshare.com/ST3215_Servo): the electrical table used in
  `params.toml` (stall torque and current, speed, voltage range).
- Waveshare, [ST3215 2D drawing](https://files.waveshare.com/upload/0/08/ST3215-2D.zip): every
  servo dimension in the CAD.
- Feetech, STS3215 specification, translated copy hosted by Core Electronics:
  [PDF](https://core-electronics.com.au/attachments/uploads/sts3215-smart-servo-datasheet-translated.pdf).
  Rated load and current. It is the 7.4 V version's sheet; the 12 V version's own sheet was not
  found.
- Feetech, [communication protocol manual](https://files.waveshare.com/upload/2/27/Communication_Protocol_User_Manual-EN%28191218-0923%29.pdf)
  (hosted by Waveshare): packet format, instructions, checksum. See also Waveshare's
  [protocol page](https://docs.waveshare.com/Servo_Communication_Protocol).
- Waveshare, [ST3215 memory table](https://files.waveshare.com/upload/2/27/ST3215%20memory%20register%20map-EN.xls)
  and its [explanation](https://docs.waveshare.com/Memory_Map_Explanation/ST_Servo_Memory_Map_Explanation):
  register addresses, units, factory values.
- Waveshare, [ST3215 user manual](https://files.waveshare.com/upload/f/f4/ST3215_Servo_User_Manual.pdf).
- Waveshare, [Bus Servo Adapter (A) wiki](https://www.waveshare.com/wiki/Bus_Servo_Adapter_(A))
  and [schematic](https://files.waveshare.com/wiki/Bus-Servo-Adapter-(A)/Bus%20Servo%20Adapter%20(A)-Sch.pdf).
- Feetech's own libraries: [FTServo_Arduino](https://github.com/ftservo/FTServo_Arduino),
  [FTServo_Python](https://github.com/ftservo/FTServo_Python), and the
  [FT servo wiki](https://ftservo.github.io/ftservo-wiki/). The register names and the sync
  read and write framing in `zancudo-sts` follow these sources. Feetech's
  [serial bus servo catalogue](https://www.feetechrc.com/serial-port-series-steering-gear).
- [LeRobot](https://github.com/huggingface/lerobot): `src/lerobot/motors/feetech/` is a third,
  independent reading of the same control table, used here to cross-check addresses.
- [SO-ARM100](https://github.com/TheRobotStudio/SO-ARM100): the arm these servos are best known
  from. LeRobot's SO-101 assembly page is the source for "M3 x 6 in the horn, M2 x 6 in the
  case", which this design assumes until a servo is on the table.

## Modelling the servo

- Duclusaud et al., "Extended Friction Models for the Physics Simulation of Servo Actuators",
  [arXiv:2410.08650](https://arxiv.org/abs/2410.08650) (2024). How to identify a hobby servo's
  friction well enough for sim-to-real. The paper itself does not cover the STS3215; its
  repository does:
- [Rhoban/bam](https://github.com/Rhoban/bam), in particular
  [`bam/params/feetech_sts3215_12V`](https://github.com/Rhoban/bam/tree/main/bam/params/feetech_sts3215_12V):
  the identified armature, friction and command delay that `sim/` uses.

## Legged locomotion: the ground this stands on

- McGhee and Frank, "On the stability properties of quadruped creeping gaits", Mathematical
  Biosciences 3 (1968), [doi:10.1016/0025-5564(68)90090-4](https://doi.org/10.1016/0025-5564(68)90090-4).
  Why the walk lifts its feet in the order it does.
- Hildebrand, "Symmetrical gaits of horses", Science 150 (1965),
  [doi:10.1126/science.150.3697.701](https://doi.org/10.1126/science.150.3697.701)
  (DOI checked through Crossref). Duty factor and phase as the two numbers that name a gait.
- Raibert, "Legged robots", Communications of the ACM 29 (1986),
  [doi:10.1145/5948.5950](https://doi.org/10.1145/5948.5950) (DOI checked through Crossref).
- Ijspeert, "Central pattern generators for locomotion control in animals and robots: a review",
  Neural Networks 21 (2008), [doi:10.1016/j.neunet.2008.03.014](https://doi.org/10.1016/j.neunet.2008.03.014).
  The phase-oscillator view of what `zancudo-gait` does with one number.
- Lynch and Park, [Modern Robotics](https://hades.mech.northwestern.edu/index.php/Modern_Robotics):
  kinematics, done properly, free.
- Tedrake, [Underactuated Robotics](https://underactuated.mit.edu): why walking is hard.

## Small quadrupeds to learn from

- Kau et al., "Stanford Doggo: An Open-Source, Quasi-Direct-Drive Quadruped",
  [arXiv:1905.04254](https://arxiv.org/abs/1905.04254) (ICRA 2019);
  [project](https://github.com/Nate711/StanfordDoggoProject).
- [Stanford Pupper](https://github.com/stanfordroboticsclub/StanfordQuadruped): a hobby-servo
  quadruped with a calculated trot; the closest relative of this firmware's gait code.
  [Pupper v3 documentation](https://pupper-v3-documentation.readthedocs.io) and
  [monorepo](https://github.com/Nate711/pupperv3-monorepo).
- [Mini Pupper](https://github.com/mangdangroboticsclub/mini-pupper-ros).
- [SpotMicro](https://spotmicroai.readthedocs.io/), with
  [mike4192/spotMicro](https://github.com/mike4192/spotMicro) and
  [SpotMicroESP32](https://github.com/michaelkubina/SpotMicroESP32): the same idea on PWM servos.
- [OpenCat](https://github.com/PetoiCamp/OpenCat-Quadruped-Robot), [CHAMP](https://github.com/chvmp/champ),
  [mjbots quad](https://github.com/mjbots/quad), [WAVEGO](https://github.com/waveshare/WAVEGO).
- [Open Duck Mini](https://github.com/apirrone/Open_Duck_Mini) and
  [Open Duck Playground](https://github.com/apirrone/Open_Duck_Playground): a biped on these
  same servos, 1 Mbit/s bus, 50 Hz, trained in simulation. The existence proof for what comes
  after this repository.
- Katz, "A low cost modular actuator for dynamic robots", MIT thesis (2018),
  [dspace](https://dspace.mit.edu/handle/1721.1/118671). What a leg actuator looks like when
  torque is the design goal.
- Hyun et al., "High speed trot-running: Implementation of a hierarchical controller using
  proprioceptive impedance control on the MIT Cheetah", IJRR (2014),
  [dspace](https://dspace.mit.edu/handle/1721.1/98270).
- Bloesch et al., "State Estimation for Legged Robots: Consistent Fusion of Leg Kinematics and
  IMU", [RSS 2012](https://www.roboticsproceedings.org/rss08/p03.html).

## Learned locomotion: the next project

- Tan et al., "Sim-to-Real: Learning Agile Locomotion For Quadruped Robots",
  [arXiv:1804.10332](https://arxiv.org/abs/1804.10332) (RSS 2018). Actuator model and latency
  as the two things that close the gap: the reason `sim/` has both.
- Hwangbo et al., "Learning agile and dynamic motor skills for legged robots",
  [arXiv:1901.08652](https://arxiv.org/abs/1901.08652) (Science Robotics 2019).
- Lee et al., "Learning quadrupedal locomotion over challenging terrain",
  [arXiv:2010.11251](https://arxiv.org/abs/2010.11251) (Science Robotics 2020).
- Kumar et al., "RMA: Rapid Motor Adaptation for Legged Robots",
  [arXiv:2107.04034](https://arxiv.org/abs/2107.04034) (RSS 2021).
- Rudin et al., "Learning to Walk in Minutes Using Massively Parallel Deep Reinforcement
  Learning", [arXiv:2109.11978](https://arxiv.org/abs/2109.11978) (CoRL 2021);
  [legged_gym](https://github.com/leggedrobotics/legged_gym).
- Margolis and Agrawal, "Walk These Ways: Tuning Robot Control for Generalization with
  Multiplicity of Behavior", [arXiv:2212.03238](https://arxiv.org/abs/2212.03238) (CoRL 2022).
- Tobin et al., "Domain Randomization for Transferring Deep Neural Networks from Simulation to
  the Real World", [arXiv:1703.06907](https://arxiv.org/abs/1703.06907) (IROS 2017).
- Zakka et al., "MuJoCo Playground", [arXiv:2502.08844](https://arxiv.org/abs/2502.08844) (2025);
  [code](https://github.com/google-deepmind/mujoco_playground).

## Tools

- [MuJoCo documentation](https://mujoco.readthedocs.io) and
  [MuJoCo Menagerie](https://github.com/google-deepmind/mujoco_menagerie) (well-made models of
  real quadrupeds to compare against).
