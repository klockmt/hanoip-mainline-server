//! Unit tests of hanoip-edgegauge.rs (rustc --test); the package build does not read this file.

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
fn charging_warns_only_when_the_battery_stays_above_the_limit() {
    let fake = FakePhone::healthy("limit");
    fake.write(&format!("{GAUGE}/capacity"), "82");
    fake.write("run/hanoip-ml-charge.over", "100");
    assert_eq!(fake.flag("charging"), (Some(false), State::Ok), "resting above the limit is normal");
    fake.write(&format!("{GAUGE}/status"), "Charging");
    assert_eq!(fake.flag("charging"), (Some(true), State::Attention));
    fake.write("run/hanoip-ml-charge.over", "23600"); // 569 s ago
    assert_eq!(fake.flag("charging").1, State::Ok);
    fake.write("run/hanoip-ml-charge.over", "23569"); // 600 s ago
    assert_eq!(fake.flag("charging").1, State::Attention);
    fake.write("run/hanoip-ml-charge.over", "nonsense");
    assert_eq!(fake.flag("charging").1, State::Attention);
    fake.write(&format!("{GAUGE}/capacity"), "80");
    assert_eq!(fake.flag("charging").1, State::Ok, "a note left behind at the limit");
    fake.write(&format!("{GAUGE}/capacity"), "82");
    fake.remove("run/hanoip-ml-charge.over");
    assert_eq!(fake.flag("charging").1, State::Ok);
    fake.remove(&format!("{GAUGE}/status"));
    assert_eq!(fake.flag("charging"), (None, State::Attention));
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
