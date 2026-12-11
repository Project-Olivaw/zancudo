//! `zancudo-bus`: the bench tool. Talks to the servos through the Waveshare Bus Servo Adapter (A)
//! on USB (jumper on B). `zancudo-bus help` lists the commands; `docs/02` to `docs/06` use them.

use std::io::{Read, Write};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use zancudo_bus::{Error, Port, Result, bench, ops};
use zancudo_core::params as p;

const HELP: &str = "\
zancudo-bus [--port PATH] [--baud N] COMMAND

  ports                 list the serial ports
  scan [MAX]            ping IDs 1 to MAX (default 20) and describe what answers
  set-id OLD NEW        change one servo's ID (connect only that servo)
  centre ID             make the present position the centre (2048); torque off
  configure ID|all      write the protection limits to the EEPROM and read them back
  read ID               print one servo's feedback
  jog ID DEGREES        turn one servo slowly by up to 30 degrees, then release it
  leg LEG [CYCLES]      run one leg (fl, fr, rl, rr) through the trot path in the air
  cycle [N] [IDS...]    time N feedback cycles (default 200) of the given IDs (default 1 to 12)
  off                   torque off, every servo

The port defaults to the first one that looks like the adapter (USB id 1a86:55d3).";

struct Serial(Box<dyn serialport::SerialPort>);

impl Port for Serial {
    fn transact(&mut self, tx: &[u8], expect: usize) -> std::io::Result<Vec<u8>> {
        self.0.clear(serialport::ClearBuffer::Input)?;
        self.0.write_all(tx)?;
        self.0.flush()?;
        let mut rx = Vec::with_capacity(expect);
        let mut buf = [0u8; 256];
        // Generous: 3 ms plus 2 ms per expected packet-sized chunk. USB adds its own latency.
        let deadline = Instant::now() + Duration::from_millis(30 + expect as u64 / 4);
        while rx.len() < expect && Instant::now() < deadline {
            match self.0.read(&mut buf) {
                Ok(n) => rx.extend_from_slice(&buf[..n]),
                Err(e) if e.kind() == std::io::ErrorKind::TimedOut => {}
                Err(e) => return Err(e),
            }
        }
        Ok(rx)
    }

    fn more(&mut self, n: usize) -> std::io::Result<Vec<u8>> {
        let mut rx = Vec::with_capacity(n);
        let mut buf = [0u8; 256];
        let deadline = Instant::now() + Duration::from_millis(30 + n as u64 / 4);
        while rx.len() < n && Instant::now() < deadline {
            match self.0.read(&mut buf) {
                Ok(k) => rx.extend_from_slice(&buf[..k]),
                Err(e) if e.kind() == std::io::ErrorKind::TimedOut => {}
                Err(e) => return Err(e),
            }
        }
        Ok(rx)
    }
}

fn find_port() -> Option<String> {
    let ports = serialport::available_ports().ok()?;
    ports
        .iter()
        .find(|port| matches!(&port.port_type, serialport::SerialPortType::UsbPort(u) if u.vid == 0x1a86 && u.pid == 0x55d3))
        .or_else(|| ports.iter().find(|port| port.port_name.contains("usbmodem") || port.port_name.contains("ttyACM")))
        .map(|port| port.port_name.clone())
}

fn open(port: Option<String>, baud: u32) -> Result<Serial> {
    let name = port
        .or_else(find_port)
        .ok_or_else(|| Error::Check("no adapter found: plug it in, or pass --port (see `ports`)".into()))?;
    let serial = serialport::new(&name, baud)
        .timeout(Duration::from_millis(2))
        .open()
        .map_err(|e| Error::Check(format!("cannot open {name}: {e}")))?;
    eprintln!("# {name} at {baud} baud");
    Ok(Serial(serial))
}

fn number<T: std::str::FromStr>(args: &[String], at: usize, what: &str) -> Result<T> {
    args.get(at)
        .and_then(|a| a.parse().ok())
        .ok_or_else(|| Error::Check(format!("expected {what} (see `zancudo-bus help`)")))
}

fn show(f: &ops::Found) {
    let fb = &f.feedback;
    println!(
        "id {:3}  model {}  firmware {}.{}  position {:4}  {:.1} V  {} C  load {}  status {:#04x}",
        f.id,
        f.model,
        f.firmware.0,
        f.firmware.1,
        fb.position_ticks,
        f32::from(fb.voltage_dv) / 10.0,
        fb.temperature_c,
        fb.load_permille,
        fb.status.0
    );
}

fn leg_command(bus: &mut dyn Port, args: &[String]) -> Result<()> {
    let name = args.get(1).map_or("", String::as_str);
    let leg = ["fl", "fr", "rl", "rr"]
        .iter()
        .position(|l| *l == name)
        .ok_or_else(|| Error::Check("which leg: fl, fr, rl or rr".into()))?;
    let cycles = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(3);
    let samples = bench::leg_test(bus, leg, cycles, 40.0, 3.0)?;
    let (mut load, mut temp, mut volt) = ([0i16; 3], 0u8, u8::MAX);
    for s in &samples {
        for j in 0..3 {
            load[j] = load[j].max(s.feedback[j].load_permille.abs());
            temp = temp.max(s.feedback[j].temperature_c);
            volt = volt.min(s.feedback[j].voltage_dv);
        }
    }
    println!(
        "{cycles} cycle(s), {} samples: largest load abduction {} hip {} knee {} (per mille), hottest {temp} C, lowest supply {:.1} V",
        samples.len(),
        load[0],
        load[1],
        load[2],
        f32::from(volt) / 10.0
    );
    println!("torque is off");
    Ok(())
}

fn cycle_command(bus: &mut dyn Port, args: &[String]) -> Result<()> {
    let n = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(200);
    let ids: Vec<u8> = if args.len() > 2 {
        args[2..].iter().filter_map(|a| a.parse().ok()).collect()
    } else {
        p::SERVO_IDS.to_vec()
    };
    let t = bench::cycle_time(bus, &ids, n)?;
    let (min, mean, max) = t.min_mean_max;
    println!(
        "{} servos, {} complete cycles, {} short",
        t.servos, t.complete, t.short
    );
    println!(
        "cycle {:.2} / {:.2} / {:.2} ms (min / mean / max); bytes alone {:.2} ms",
        min.as_secs_f64() * 1e3,
        mean.as_secs_f64() * 1e3,
        max.as_secs_f64() * 1e3,
        t.wire.as_secs_f64() * 1e3
    );
    println!(
        "left over per servo: {:.0} us (servo turnaround plus USB latency: an upper bound)",
        t.overhead_per_servo().as_secs_f64() * 1e6
    );
    println!("write the mean into docs/derivations/04-bus-timing.md and params.toml [bus]");
    Ok(())
}

fn run(args: &[String], port: Option<String>, baud: u32) -> Result<()> {
    let cmd = args.first().map_or("help", String::as_str);
    if cmd == "help" {
        println!("{HELP}");
        return Ok(());
    }
    if cmd == "ports" {
        for port in serialport::available_ports().map_err(|e| Error::Check(e.to_string()))? {
            println!("{}  {:?}", port.port_name, port.port_type);
        }
        return Ok(());
    }
    let mut serial = open(port, baud)?;
    let bus: &mut dyn Port = &mut serial;
    match cmd {
        "scan" => {
            let max = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(20);
            let found = ops::scan(bus, 1..=max)?;
            found.iter().for_each(show);
            println!("{} servo(s) on IDs 1 to {max}", found.len());
        }
        "set-id" => {
            let (old, new) = (number(args, 1, "the present ID")?, number(args, 2, "the new ID")?);
            ops::set_id(bus, old, new)?;
            println!("servo {old} is now servo {new}. Write {new} on its label before you unplug it.");
        }
        "centre" | "center" => {
            let id = number(args, 1, "an ID")?;
            println!("servo {id} now reads {} where it stands", ops::centre(bus, id)?);
        }
        "configure" => {
            let ids: Vec<u8> = if args.get(1).map(String::as_str) == Some("all") {
                p::SERVO_IDS.to_vec()
            } else {
                vec![number(args, 1, "an ID or `all`")?]
            };
            for id in ids {
                let changed = ops::configure(bus, id)?;
                if changed.is_empty() {
                    println!("servo {id}: already configured");
                }
                for (name, before, after) in changed {
                    println!("servo {id}: {name} {before} -> {after}");
                }
            }
        }
        "read" => show(&ops::describe(bus, number(args, 1, "an ID")?)?),
        "jog" => {
            let (id, deg): (u8, f32) = (number(args, 1, "an ID")?, number(args, 2, "degrees")?);
            let (before, after) = bench::jog(bus, id, deg)?;
            println!(
                "servo {id}: {before} -> {after} ticks ({:+} ticks for {deg:+} degrees)",
                after - before
            );
        }
        "leg" => leg_command(bus, args)?,
        "cycle" => cycle_command(bus, args)?,
        "off" => {
            let mut tx = [0u8; 8];
            let n = zancudo_core::frames::torque_off(&mut tx)?;
            bus.transact(&tx[..n], 0)?;
            println!("torque off sent to every servo");
        }
        other => return Err(Error::Check(format!("unknown command `{other}`\n\n{HELP}"))),
    }
    Ok(())
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut take = |flag: &str| {
        let at = args.iter().position(|a| a == flag)?;
        args.remove(at);
        (at < args.len()).then(|| args.remove(at))
    };
    let port = take("--port");
    let baud = take("--baud").and_then(|b| b.parse().ok()).unwrap_or(p::BUS_BAUD);
    match run(&args, port, baud) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
