# First stand

Not done yet: a plan. In the simulator the robot stands up from its belly in about four seconds
and holds 112 mm at the hip within a millimetre (`sim/tests/test_walk.py::test_it_stands`).
This page is how to find out whether the real one agrees.

## Before

- [ ] IDs set, servos configured, every joint calibrated
- [ ] `status`: `servos 12/12`, supply above 11 V, nothing hot
- [ ] the robot on a table with a towel under it, or hanging from a strap under its belly with
      the feet just touching
- [ ] the USB cable has slack
- [ ] a finger over the Enter key

## Stand, in the air first

Lift the robot by its body, or prop the belly on a box so the legs hang free.

```
arm
```

What should happen: the LED goes solid. The legs move slowly (60°/s) from wherever they hang to
a crouch, all four at once. Then the body rises to standing height at 40 mm/s. With the legs in
the air nothing rises; the feet move down instead.

Send `v 0 0 0` every second or two to keep the link alive, or it will sit down and drop torque
after three seconds: that is the link watchdog, and seeing it work once is part of the test.

Look at each leg: thigh forward on the front legs, backward on the rear, knees folding towards
the middle of the body, feet under the hips. A leg that points the wrong way has a wrong sign
or a wrong ID: Enter, then back to [the bench checks](03-one-leg-on-the-bench.md).

`status` while it holds the pose: loads near zero in the air.

## Stand, on the table

Enter (torque off). Set it down on its belly, legs folded roughly under it. `arm`.

It gathers its legs with the belly still on the table, then pushes up. Standing:

- hip point 112 mm above the table (the top of the deck is at about 132 mm): measure it;
- `status` load: the simulator predicts about 70 per mille of duty on the knees. Much more
  means friction or a calibration error fighting itself; one leg much more than the others means
  that leg is carrying the robot;
- push down gently on the body: it gives a few millimetres and returns. The servos' position
  loop is the only spring;
- supply voltage under load, hottest servo.

Try `h 80`, `h 120`, `h 100`.

Leave it standing for five minutes, sending `v 0 0 0`. Read `status` every minute and write the
temperatures down. This is the first real number for the torque budget's open question: what
this servo can hold continuously inside a printed leg.

## Sit

```
sit
```

It lowers to 62 mm and releases. The last 55 mm are a drop onto the belly: the legs cannot
fold further with the knees limited to 120°. Onto a towel, the first times.

## If it faults

The console says which fault and which servo ID. `status`, fix the cause, `clear`, `arm`. The
list is in [troubleshooting](09-troubleshooting.md).

## Done when

- [ ] it stands at the commanded height, level, for five minutes
- [ ] no servo above 50 °C at the end
- [ ] Enter drops it instantly, every time
- [ ] going quiet sits it down by itself
