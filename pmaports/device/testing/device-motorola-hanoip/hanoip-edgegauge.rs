//! The phone's plugin for edgegauge (exec channel): one `edgegauge.plugin/v1` report on stdout, installed
//! as /usr/lib/edgegauge/plugins.d/phone. It runs without root, so what only root knows is published
//! under /run by the unit that already has it (hanoip-health, hanoip-ml-charge). A figure that cannot be
//! read is null and its state is attention: a broken source must not look fine. The limits are read from
//! the scripts that enforce them, as hanoip-dashboard reads the charge limit.
//! Built with rustc alone (no cargo, no crates); scripts/test-edgegauge-plugin runs the tests at the bottom.
//! HANOIP_ROOT puts every path under another folder, for that test.

use std::fmt::Write as _;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

/// The dashboard page warns past this many seconds above the limit (gp('g.above', as, gt(600))).
const ABOVE_LONG_S: i64 = 600;
/// The dashboard page's battery ring warns under this.
const BATTERY_LOW_PCT: f64 = 20.0;

const GAUGE: &str = "sys/class/power_supply/qcom_qg";
const CHARGER: &str = "sys/class/power_supply/hanoip-pm6150-monitor-charger";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum State {
    Ok,
    Attention,
    Problem,
}

#[derive(Debug, PartialEq)]
enum Value {
    Number(f64, &'static str),
    Boolean(bool),
    Text(String),
}

struct Item {
    id: &'static str,
    en: &'static str,
    pt: &'static str,
    value: Option<Value>,
    state: State,
}

/// An item whose state comes from its value; a value that cannot be read is at least attention.
fn item(id: &'static str, en: &'static str, pt: &'static str, value: Option<Value>, state: State) -> Item {
    let state = match value {
        Some(_) => state,
        None => state.max(State::Attention),
    };
    Item { id, en, pt, value, state }
}

fn number(value: Option<f64>, unit: &'static str) -> Option<Value> {
    value.map(|n| Value::Number(n, unit))
}

fn hundredths(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// The phone's files, under `root` ("/" on the phone).
struct Phone {
    root: PathBuf,
}

impl Phone {
    fn path(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }

    fn read(&self, name: &str) -> Option<String> {
        fs::read_to_string(self.path(name)).ok().map(|s| s.trim().to_string())
    }

    fn integer(&self, name: &str) -> Option<i64> {
        self.read(name)?.parse().ok()
    }

    /// The number a shell script gives a variable by default: `HIGH=${HANOIP_ML_CHARGE_HIGH:-80}` is 80.
    fn script_default(&self, script: &str, variable: &str) -> Option<i64> {
        let text = self.read(&format!("usr/bin/{script}"))?;
        let start = format!("{variable}=${{");
        let line = text.lines().find_map(|l| l.strip_prefix(start.as_str()))?;
        let (_, rest) = line.split_once(":-")?;
        rest.split('}').next()?.parse().ok()
    }

    fn uptime_s(&self) -> Option<i64> {
        let text = self.read("proc/uptime")?;
        text.split(['.', ' ']).next()?.parse().ok()
    }

    /// Whether a unit has a process: its cgroup is gone or empty when it does not run.
    fn running(&self, unit: &str) -> Option<bool> {
        let slice = self.path("sys/fs/cgroup/system.slice");
        match fs::read_to_string(slice.join(format!("{unit}.service/cgroup.procs"))) {
            Ok(processes) => Some(!processes.trim().is_empty()),
            Err(e) if e.kind() == ErrorKind::NotFound && slice.is_dir() => Some(false),
            Err(_) => None,
        }
    }

    fn capacity(&self) -> Option<f64> {
        let percent = self.integer(&format!("{GAUGE}/capacity"))?;
        (0..=100).contains(&percent).then_some(percent as f64)
    }

    fn charging(&self) -> Option<bool> {
        let status = self.read(&format!("{GAUGE}/status"))?;
        Some(status == "Charging")
    }

    fn charge_limit(&self) -> Option<f64> {
        self.script_default("hanoip-ml-charge", "HIGH").map(|n| n as f64)
    }

    fn battery_item(&self) -> Item {
        let percent = self.capacity();
        let low = percent.is_some_and(|p| p < BATTERY_LOW_PCT);
        let state = if low { State::Attention } else { State::Ok };
        item("battery_percent", "Battery", "Bateria", number(percent, "pct"), state)
    }

    /// A limit nothing enforces is a problem, whatever its number.
    fn limit_item(&self) -> Item {
        let state = match self.running("hanoip-charge") {
            Some(true) => State::Ok,
            Some(false) => State::Problem,
            None => State::Attention,
        };
        item("charge_limit", "Charge limit", "Limite de carga", number(self.charge_limit(), "pct"), state)
    }

    fn charging_item(&self) -> Item {
        let value = self.charging().map(Value::Boolean);
        item("charging", "Charging", "Carregando", value, State::Ok)
    }

    /// The level while the charger fills the battery, 0 otherwise: what hanoip-dashboard holds against the
    /// limit. A battery resting above the limit without charging is normal on this phone.
    fn charging_level_item(&self) -> Item {
        let level = match self.charging() {
            Some(true) => self.capacity(),
            Some(false) => Some(0.0),
            None => None,
        };
        let state = self.above_limit_state(level);
        item("charging_percent", "Level while charging", "Nível em carga", number(level, "pct"), state)
    }

    /// Attention once hanoip-ml-charge has seen the battery charging above the limit for too long.
    fn above_limit_state(&self, level: Option<f64>) -> State {
        let above = level.zip(self.charge_limit()).is_some_and(|(l, limit)| l > limit);
        if !above || !self.path("run/hanoip-ml-charge.over").exists() {
            return State::Ok;
        }
        let since = self.integer("run/hanoip-ml-charge.over");
        match since.zip(self.uptime_s()) {
            Some((since, now)) if now - since < ABOVE_LONG_S => State::Ok,
            _ => State::Attention,
        }
    }

    /// What the whole phone draws from the cable, or what the battery gives when there is no cable
    /// (power.watts of hanoip-dashboard). The battery's own current is 0 while it is held at the limit.
    fn power(&self) -> Option<f64> {
        let present = self
            .integer(&format!("{CHARGER}/present"))
            .or_else(|| self.integer(&format!("{CHARGER}/online")))?;
        let (supply, current) = if present == 1 {
            let input = self.integer(&format!("{CHARGER}/input_current_now"));
            (CHARGER, input.or_else(|| self.integer(&format!("{CHARGER}/current_now")))?)
        } else {
            (GAUGE, self.integer(&format!("{GAUGE}/current_now"))?.abs())
        };
        let volts = self.integer(&format!("{supply}/voltage_now"))?;
        Some(hundredths(current as f64 * volts as f64 / 1e12))
    }

    fn power_item(&self) -> Item {
        item("power", "Phone power", "Potência do celular", number(self.power(), "w"), State::Ok)
    }

    fn voltage_item(&self) -> Item {
        let volts = self.integer(&format!("{GAUGE}/voltage_now"));
        let volts = volts.map(|uv| hundredths(uv as f64 / 1e6));
        item("voltage", "Voltage", "Tensão", number(volts, "v"), State::Ok)
    }

    /// hanoip-thermal's limits: attention where it pauses the charge, problem where it caps the CPU. It
    /// also skips a reading outside -30 to 100 °C.
    fn temperature_item(&self) -> Item {
        let tenths = self.integer(&format!("{GAUGE}/temp")).filter(|t| (-299..1000).contains(t));
        let hot = self.script_default("hanoip-thermal", "hot");
        let cap = self.script_default("hanoip-thermal", "cap");
        let state = match (tenths, hot, cap) {
            (Some(t), _, Some(cap)) if t >= cap => State::Problem,
            (Some(t), Some(hot), Some(_)) if t < hot => State::Ok,
            _ => State::Attention,
        };
        let celsius = number(tenths.map(|t| t as f64 / 10.0), "c");
        item("temperature", "Battery temperature", "Temperatura da bateria", celsius, state)
    }

    /// cycle_count is already the mean of the PMIC's 8 buckets (kernel patch 0200).
    fn cycles_item(&self) -> Item {
        let cycles = self.integer(&format!("{GAUGE}/cycle_count")).filter(|c| *c >= 0);
        item("cycles", "Cycles", "Ciclos", number(cycles.map(|c| c as f64), "count"), State::Ok)
    }

    /// The slot the ABL started, as hanoip-ml-abl-slot reads it: from U-Boot's copy of the ABL's command
    /// line, or from the kernel's own on a direct boot. Only the slot suffix leaves this function.
    fn boot_slot(&self) -> Option<&'static str> {
        let copy = self.path("proc/device-tree/chosen/u-boot,abl-bootargs");
        let source = if copy.exists() {
            copy
        } else if !self.path("sys/firmware/efi").is_dir() {
            self.path("proc/cmdline")
        } else {
            return None;
        };
        let line = fs::read(source).ok()?;
        String::from_utf8_lossy(&line)
            .split(|c: char| c == '\0' || c.is_whitespace())
            .find_map(|word| match word.strip_prefix("androidboot.slot_suffix=")? {
                "_a" => Some("a"),
                "_b" => Some("b"),
                _ => None,
            })
    }

    fn slot_item(&self) -> Item {
        let slot = self.boot_slot().map(|s| Value::Text(s.to_string()));
        item("boot_slot", "Boot slot", "Partição de boot", slot, State::Ok)
    }

    /// hanoip-health's answer. Before its deadline no answer is normal: it waits for the network.
    fn marked_item(&self) -> Item {
        let marked = match self.read("run/hanoip-slot-good").as_deref() {
            Some("yes") => Some(true),
            Some("no") => Some(false),
            _ => None,
        };
        let deadline = self.script_default("hanoip-health", "deadline");
        let waiting = self.uptime_s().zip(deadline).is_some_and(|(up, end)| up < end);
        let state = match marked {
            Some(true) => State::Ok,
            Some(false) => State::Problem,
            None if waiting && !self.path("run/hanoip-slot-good").exists() => State::Ok,
            None => State::Attention,
        };
        let value = marked.map(Value::Boolean);
        Item { id: "slot_marked_good", en: "Slot marked good", pt: "Partição aprovada", value, state }
    }

    /// Both halves: the kernel's watchdog armed (PID 1 feeds it) and hanoip-watchdog running.
    fn watchdog_item(&self) -> Item {
        let armed = self.read("sys/class/watchdog/watchdog0/state").map(|s| s == "active");
        let active = match (armed, self.running("hanoip-watchdog")) {
            (Some(false), _) | (_, Some(false)) => Some(false),
            (Some(true), Some(true)) => Some(true),
            _ => None,
        };
        let state = if active == Some(false) { State::Problem } else { State::Ok };
        item("watchdog_active", "Watchdog active", "Watchdog ativo", active.map(Value::Boolean), state)
    }

    /// The reboots in a row for a network that did not come back; hanoip-watchdog stops at its maximum.
    /// It writes the file at its first reset, so a missing file in its folder is none.
    fn resets(&self) -> Option<i64> {
        let folder = self.path("var/lib/hanoip/watchdog");
        match fs::read_to_string(folder.join("count")) {
            Ok(count) => count.trim().parse().ok().filter(|c| *c >= 0),
            Err(e) if e.kind() == ErrorKind::NotFound && folder.is_dir() => Some(0),
            Err(_) => None,
        }
    }

    fn resets_item(&self) -> Item {
        let resets = self.resets();
        let max = self.script_default("hanoip-watchdog", "max");
        let state = match (resets, max) {
            (Some(0), _) => State::Ok,
            (Some(n), Some(max)) if n >= max => State::Problem,
            _ => State::Attention,
        };
        let value = number(resets.map(|n| n as f64), "count");
        item("watchdog_resets", "Watchdog reboots in a row", "Reinícios seguidos do watchdog", value, state)
    }

    fn items(&self) -> Vec<Item> {
        vec![
            self.battery_item(),
            self.limit_item(),
            self.charging_item(),
            self.charging_level_item(),
            self.power_item(),
            self.voltage_item(),
            self.temperature_item(),
            self.cycles_item(),
            self.slot_item(),
            self.marked_item(),
            self.watchdog_item(),
            self.resets_item(),
        ]
    }
}

/// A JSON string.
fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c < ' ' => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn localized(en: &str, pt: &str) -> String {
    format!("{{\"en\":{},\"pt-BR\":{}}}", quote(en), quote(pt))
}

fn value_json(value: &Option<Value>) -> String {
    match value {
        None => "null".to_string(),
        Some(Value::Number(n, unit)) => format!("{{\"type\":\"number\",\"number\":{n},\"unit\":{}}}", quote(unit)),
        Some(Value::Boolean(b)) => format!("{{\"type\":\"boolean\",\"boolean\":{b}}}"),
        Some(Value::Text(t)) => format!("{{\"type\":\"text\",\"text\":{}}}", localized(t, t)),
    }
}

fn item_json(item: &Item) -> String {
    let state = match item.state {
        State::Ok => "ok",
        State::Attention => "attention",
        State::Problem => "problem",
    };
    format!(
        "{{\"id\":{},\"label\":{},\"value\":{},\"state\":\"{state}\"}}",
        quote(item.id),
        localized(item.en, item.pt),
        value_json(&item.value)
    )
}

/// The two daily sums, which the agent computes from its history.
fn sums_json() -> String {
    let energy = localized("Energy used today", "Energia usada hoje");
    let above = localized("Above the limit today", "Acima do limite hoje");
    format!(
        "[{{\"kind\":\"daily_energy\",\"id\":\"energy_today\",\"label\":{energy},\"power\":\"power\"}},\
         {{\"kind\":\"daily_time_above\",\"id\":\"above_limit_today\",\"label\":{above},\
         \"item\":\"charging_percent\",\"limit\":\"charge_limit\"}}]"
    )
}

fn report(phone: &Phone) -> String {
    let items: Vec<String> = phone.items().iter().map(item_json).collect();
    format!(
        "{{\"schema\":\"edgegauge.plugin/v1\",\"id\":\"phone\",\"title\":{},\"items\":[{}],\"sums\":{}}}",
        localized("Phone", "Celular"),
        items.join(","),
        sums_json()
    )
}

fn main() {
    let root = std::env::var_os("HANOIP_ROOT").map_or_else(|| PathBuf::from("/"), PathBuf::from);
    println!("{}", report(&Phone { root }));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// A made-up phone under its own folder, removed when the test ends.
    struct FakePhone {
        phone: Phone,
    }

    impl FakePhone {
        /// A healthy phone on the cable, held at the limit, like the real one.
        fn healthy(name: &str) -> FakePhone {
            let root = std::env::temp_dir().join(format!("hanoip-edgegauge-{name}-{}", std::process::id()));
            let fake = FakePhone { phone: Phone { root } };
            let gauge = [("capacity", "78"), ("status", "Not charging"), ("current_now", "0"), ("voltage_now", "4212528")];
            for (file, text) in gauge.iter().chain(&[("temp", "290"), ("cycle_count", "116")]) {
                fake.write(&format!("{GAUGE}/{file}"), text);
            }
            for (file, text) in [("online", "1"), ("current_now", "315960"), ("voltage_now", "5019024")] {
                fake.write(&format!("{CHARGER}/{file}"), text);
            }
            fake.write("usr/bin/hanoip-ml-charge", "HIGH=${HANOIP_ML_CHARGE_HIGH:-80}\n");
            fake.write("usr/bin/hanoip-thermal", "hot=${HANOIP_HOT_DC:-400} # tenths\ncap=${HANOIP_CAP_DC:-450}\n");
            fake.write("usr/bin/hanoip-health", "deadline=${HANOIP_DEADLINE:-600}\n");
            fake.write("usr/bin/hanoip-watchdog", "max=${HANOIP_WATCHDOG_MAX:-3}\n");
            fake.write("sys/fs/cgroup/system.slice/hanoip-charge.service/cgroup.procs", "11\n");
            fake.write("sys/fs/cgroup/system.slice/hanoip-watchdog.service/cgroup.procs", "12\n13\n");
            fake.write("sys/class/watchdog/watchdog0/state", "active\n");
            fake.write("proc/uptime", "24169.93 190963.96\n");
            fake.write("proc/cmdline", "console=tty0 androidboot.serialno=X androidboot.slot_suffix=_b\n");
            fake.write("run/hanoip-slot-good", "yes\n");
            fs::create_dir_all(fake.phone.path("var/lib/hanoip/watchdog")).unwrap();
            fake
        }

        fn write(&self, name: &str, text: &str) {
            let path = self.phone.path(name);
            fs::create_dir_all(path.parent().unwrap_or(Path::new("."))).unwrap();
            fs::write(path, text).unwrap();
        }

        fn remove(&self, name: &str) {
            let path = self.phone.path(name);
            let removed = if path.is_dir() { fs::remove_dir_all(path) } else { fs::remove_file(path) };
            removed.unwrap();
        }

        fn item(&self, id: &str) -> (Option<Value>, State) {
            let found = self.phone.items().into_iter().find(|i| i.id == id).unwrap();
            (found.value, found.state)
        }

        fn number(&self, id: &str) -> (Option<f64>, State) {
            match self.item(id) {
                (Some(Value::Number(n, _)), state) => (Some(n), state),
                (None, state) => (None, state),
                other => panic!("{id}: expected a number, got {other:?}"),
            }
        }

        fn flag(&self, id: &str) -> (Option<bool>, State) {
            match self.item(id) {
                (Some(Value::Boolean(b)), state) => (Some(b), state),
                (None, state) => (None, state),
                other => panic!("{id}: expected a boolean, got {other:?}"),
            }
        }
    }

    impl Drop for FakePhone {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.phone.root);
        }
    }

    #[test]
    fn a_healthy_phone_is_all_ok() {
        let fake = FakePhone::healthy("healthy");
        let bad: Vec<_> = fake.phone.items().iter().filter(|i| i.state != State::Ok || i.value.is_none()).map(|i| i.id).collect();
        assert!(bad.is_empty(), "{bad:?}");
        assert_eq!(fake.number("battery_percent").0, Some(78.0));
        assert_eq!(fake.number("charge_limit").0, Some(80.0));
        assert_eq!(fake.flag("charging").0, Some(false));
        assert_eq!(fake.number("voltage").0, Some(4.21));
        assert_eq!(fake.number("temperature").0, Some(29.0));
        assert_eq!(fake.number("cycles").0, Some(116.0));
        assert_eq!(fake.item("boot_slot").0, Some(Value::Text("b".into())));
        assert_eq!(fake.flag("slot_marked_good").0, Some(true));
        assert_eq!(fake.flag("watchdog_active").0, Some(true));
        assert_eq!(fake.number("watchdog_resets").0, Some(0.0));
    }

    #[test]
    fn a_phone_with_nothing_to_read_reports_nothing_as_fine() {
        let fake = FakePhone { phone: Phone { root: std::env::temp_dir().join("hanoip-edgegauge-absent") } };
        for i in fake.phone.items() {
            assert!(i.value.is_none(), "{} has a value", i.id);
            assert_ne!(i.state, State::Ok, "{} is ok with nothing read", i.id);
        }
    }

    #[test]
    fn power_is_the_cables_on_the_cable_and_the_batterys_without_it() {
        let fake = FakePhone::healthy("power");
        assert_eq!(fake.number("power").0, Some(1.59));
        fake.write(&format!("{CHARGER}/online"), "0");
        fake.write(&format!("{GAUGE}/current_now"), "-500000"); // discharging is negative
        assert_eq!(fake.number("power").0, Some(2.11));
        fake.write(&format!("{CHARGER}/online"), "1");
        fake.remove(&format!("{CHARGER}/current_now"));
        assert_eq!(fake.number("power"), (None, State::Attention), "no input current is not 0 W");
        fake.remove(&format!("{CHARGER}/online"));
        assert_eq!(fake.number("power"), (None, State::Attention));
    }

    #[test]
    fn above_the_limit_warns_only_while_charging_and_only_when_it_lasts() {
        let fake = FakePhone::healthy("limit");
        fake.write(&format!("{GAUGE}/capacity"), "82");
        fake.write("run/hanoip-ml-charge.over", "100");
        assert_eq!(fake.number("charging_percent"), (Some(0.0), State::Ok), "resting above the limit is normal");
        fake.write(&format!("{GAUGE}/status"), "Charging");
        assert_eq!(fake.number("charging_percent"), (Some(82.0), State::Attention));
        fake.write("run/hanoip-ml-charge.over", "23600"); // 569 s ago
        assert_eq!(fake.number("charging_percent").1, State::Ok);
        fake.write("run/hanoip-ml-charge.over", "23569"); // 600 s ago
        assert_eq!(fake.number("charging_percent").1, State::Attention);
        fake.write("run/hanoip-ml-charge.over", "nonsense");
        assert_eq!(fake.number("charging_percent").1, State::Attention);
        fake.remove("run/hanoip-ml-charge.over");
        assert_eq!(fake.number("charging_percent").1, State::Ok);
    }

    #[test]
    fn a_limit_nothing_enforces_is_a_problem() {
        let fake = FakePhone::healthy("charger");
        fake.write("sys/fs/cgroup/system.slice/hanoip-charge.service/cgroup.procs", "");
        assert_eq!(fake.number("charge_limit"), (Some(80.0), State::Problem));
        fake.remove("sys/fs/cgroup/system.slice/hanoip-charge.service");
        assert_eq!(fake.number("charge_limit").1, State::Problem);
        fake.remove("sys/fs/cgroup");
        assert_eq!(fake.number("charge_limit").1, State::Attention);
    }

    #[test]
    fn the_temperature_follows_hanoip_thermals_limits() {
        let fake = FakePhone::healthy("temperature");
        let cases = [("399", State::Ok), ("400", State::Attention), ("449", State::Attention), ("450", State::Problem)];
        for (tenths, state) in cases {
            fake.write(&format!("{GAUGE}/temp"), tenths);
            assert_eq!(fake.number("temperature").1, state, "{tenths}");
        }
        for absurd in ["-300", "1000", ""] {
            fake.write(&format!("{GAUGE}/temp"), absurd);
            assert_eq!(fake.number("temperature"), (None, State::Attention), "{absurd:?}");
        }
        fake.write(&format!("{GAUGE}/temp"), "290");
        fake.remove("usr/bin/hanoip-thermal");
        assert_eq!(fake.number("temperature"), (Some(29.0), State::Attention), "no limits to judge it by");
    }

    #[test]
    fn a_low_battery_is_attention() {
        let fake = FakePhone::healthy("low");
        fake.write(&format!("{GAUGE}/capacity"), "19");
        assert_eq!(fake.number("battery_percent"), (Some(19.0), State::Attention));
        fake.write(&format!("{GAUGE}/capacity"), "101");
        assert_eq!(fake.number("battery_percent"), (None, State::Attention));
    }

    #[test]
    fn the_slot_mark_may_be_pending_only_until_the_deadline() {
        let fake = FakePhone::healthy("mark");
        fake.write("run/hanoip-slot-good", "no");
        assert_eq!(fake.flag("slot_marked_good"), (Some(false), State::Problem));
        fake.remove("run/hanoip-slot-good");
        assert_eq!(fake.flag("slot_marked_good"), (None, State::Attention));
        fake.write("proc/uptime", "599.99 1.0");
        assert_eq!(fake.flag("slot_marked_good"), (None, State::Ok));
        fake.write("run/hanoip-slot-good", "maybe");
        assert_eq!(fake.flag("slot_marked_good"), (None, State::Attention));
    }

    #[test]
    fn the_watchdog_needs_the_kernels_and_the_service() {
        let fake = FakePhone::healthy("watchdog");
        fake.write("sys/class/watchdog/watchdog0/state", "inactive");
        assert_eq!(fake.flag("watchdog_active"), (Some(false), State::Problem));
        fake.remove("sys/class/watchdog/watchdog0/state");
        assert_eq!(fake.flag("watchdog_active"), (None, State::Attention));
        fake.remove("sys/fs/cgroup/system.slice/hanoip-watchdog.service");
        assert_eq!(fake.flag("watchdog_active"), (Some(false), State::Problem));
    }

    #[test]
    fn resets_are_none_until_the_first_and_a_problem_at_the_maximum() {
        let fake = FakePhone::healthy("resets");
        let count = "var/lib/hanoip/watchdog/count";
        for (text, value, state) in [("1", Some(1.0), State::Attention), ("3", Some(3.0), State::Problem)] {
            fake.write(count, text);
            assert_eq!(fake.number("watchdog_resets"), (value, state));
        }
        fake.write(count, "x");
        assert_eq!(fake.number("watchdog_resets"), (None, State::Attention));
        fake.remove("var/lib/hanoip/watchdog");
        assert_eq!(fake.number("watchdog_resets"), (None, State::Attention), "the watchdog never ran");
    }

    #[test]
    fn the_slot_comes_from_u_boots_copy_and_never_from_an_efi_command_line() {
        let fake = FakePhone::healthy("slot");
        fake.write("proc/device-tree/chosen/u-boot,abl-bootargs", "a=1\0androidboot.slot_suffix=_a\0");
        assert_eq!(fake.item("boot_slot").0, Some(Value::Text("a".into())));
        fake.remove("proc/device-tree/chosen/u-boot,abl-bootargs");
        fs::create_dir_all(fake.phone.path("sys/firmware/efi")).unwrap();
        assert_eq!(fake.item("boot_slot"), (None, State::Attention));
    }

    #[test]
    fn strings_are_escaped() {
        assert_eq!(quote("a\"b\\c\n\u{1}é"), "\"a\\\"b\\\\c\\u000a\\u0001é\"");
    }
}
