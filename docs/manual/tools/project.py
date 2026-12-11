"""What this manual is about. Everything project-specific that the shared tools need lives here.
Fill in every TODO, then run ../build.sh."""
NAME = "Zancudo"
SUBTITLE = "A four-legged robot on twelve serial bus servos: three per leg, one wire for all of them"
SUMMARY = ("**Designed and simulated. Not built yet:** these steps were written from the CAD, before any part was "
           "printed, and every picture is a drawing of the model. "
           "A quadruped with three servos per leg, built one leg at a time, the first of them on a bench stand. "
           "17 printed pieces, 12 servos, 58 M3 screws, 52 M2 screws and 10 inserts.")
AUTHOR = "Juan Manuel Young Hoyos"
HANDLE = "@Youngermaster"
VERSION = "1.0"
PLACE_DATE = "Medellín, December 2026"
REPO = "https://github.com/Project-Olivaw/zancudo"
KEYWORDS = "3D printing, robot, quadruped, serial bus servo, STS3215, ESP32"
PDF = "zancudo-assembly-manual.pdf"
STEP = "hardware/cad/zancudo-assembly.step"          # the whole robot as one STEP file, from the repository root

# (label, link, what is there): cover, About page, top of the Markdown manual
LINKS = [
    ("This robot", REPO, "This robot: CAD, print files, bill of materials, this manual"),
    ("Project Olivaw", "https://github.com/Project-Olivaw", "Everything else in Project Olivaw"),
]
FACTS = [("Status", "designed and simulated, not built yet"),
         ("Pieces", "17 printed, 12 servos, 110 screws, 10 inserts")]

CONTENT_MODULES = ["content_a", "content_b", "content_c"]      # text, in reading order
SHOT_MODULES = ["shots_a", "shots_b"]           # pictures

# part-name prefix -> colour, first match wins. Names are the component names in the STEP file.
# Screws (scr6_ ... scr20_), washers (wsh), inserts (ins_) and bearings (brg_) are coloured by the kit.
COLORS = [
    ("body", "#8d99a6"), ("deck", "#a7b2bd"), ("battery_door", "#f28c28"), ("hip_bracket", "#56636f"),
    ("thigh", "#3b4652"), ("shin", "#6f7c89"), ("foot", "#22272c"), ("bench_stand", "#a7b2bd"), ("fit_servo", "#8d99a6"),
    ("ref_servo", "#2b2f36"), ("ref_horn", "#c9ced4"), ("pcb_esp32", "#22272c"), ("pcb_adapter", "#2f7de1"),
    ("pcb_buck", "#2f7de1"), ("pcb_imu", "#7a52c7"), ("pcb_power", "#2e9e4f"), ("blk_", "#aab3bb"), ("hdr_", "#22272c"),
    ("swt_", "#22272c"), ("bat_", "#3a66c4"), ("m2s_", "#111111"), ("scr10_", "#7a52c7"),
]


def extra_parts(parts):
    """Bought parts that the STEP file does not carry (screws, boards, battery): name -> mesh.
    Build them with kit_hardware (screw, insert, box, cyl). Return {} if the STEP file has everything."""
    return {}
