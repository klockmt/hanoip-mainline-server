# Running the phone as a server

How the Moto G60 is operated now that Duranium (Nura's systemd image) is the system on it: how to reach it, what runs,
how it is updated and how to get it back. What works is in [`STATUS.md`](STATUS.md); what broke and why is in
[`PITFALLS.md`](PITFALLS.md); the log of the work is [`DURANIUM.md`](DURANIUM.md) and the investigations are in
[`../NOTES.md`](../NOTES.md). Paths and addresses are variables from `.env` (`.env.example` lists them): nothing about
your phone goes in the repository.

The phone runs the 4.14 server's job on a mainline 7.3 kernel with systemd, from the image `26111401` (device package
`pkgrel 57`). The 4.14 server (OpenRC, chrony) is frozen as v0.2.2 on `main`; its old OpenRC notes are in the
git history of this page, not here.

## Reaching it

- **SSH accepts only two paths: the USB cable and the tailnet.** The file `/etc/nftables.d/02_hanoip-ssh.nft` (from the
  device package) loads before pmOS's `50_sshd.nft`, which would accept port 22 from every interface, and accepts it on
  `usb*` and `tailscale0` only. Ethernet and Wi-Fi get nothing. Keys only: password login is off
  (`60-hanoip-keys-only.conf`). Root login is off too; the login user administers with `sudo` (sudo-rs).
- `HANOIP_HOST` in `.env` is the address the scripts use: the USB gadget address while the cable is in, or the phone's
  Tailscale address (`100.x.y.z`) when it is out. `scripts/hanoip-ssh '<cmd>'` runs a command with the dedicated key;
  `scripts/hanoip-sudo '<cmd>'` runs it as root (the password goes over the ssh stdin and the command as base64, never in
  an argument list).
- On the same LAN `tailscale ping` is direct. When the PC is on another network it falls back to the DERP relay and long
  transfers can drop: Cloudflare WARP on the PC takes Tailscale's UDP. Pause it (`warp-cli disconnect`, then
  `warp-cli connect`) when working with the phone off the LAN, and keep copies short over a relay (`hanoip-ssh` gives up
  after about 30 s of silence). A relayed copy that stops can be finished by appending from the size the phone already has.
- Copies to the running Duranium over the USB (NCM) network need no limit (tested on 2026-12-21, issue #2). The 4.14 server and the Alpine rescue
  root do: throttle to 1 MB/s with `pv -L 1m`, as `push-firmware`, `push-modules` and `flash-boot-ssh` do, or the USB network may go down until a reboot.

## Status dashboard

`hanoip-dashboard` (device package, `hanoip-dashboard.service`, a dynamic user, no root and no sudo) serves one page and
its data on the Tailscale address only, port 8080:

- `http://<tailnet-address>:8080/` is the page; it asks `/api/status` only while the tab is visible. The page's own
  period is `PERIOD_MS` in `dashboard/index.html` (1 s).
- The live figures (CPU and its clocks, GPU, RAM, battery, power, body and the temperatures, the network rates, uptime,
  zram, OOM kills, watchdog) are read from the files on each request, at most 0.9 s old: a fresh answer every second. CPU
  and network rates are deltas between two samples, so the first answer after start has them null.
- Ping, services, Wi-Fi, Tailscale, the boot slot and the `/status` text come from
  `hanoip-status` and the commands, at most every 10 s (`slow_at` in the JSON is when they were read). A request never
  waits for them after the first one; it gets the last result, and a refresh runs in the background only while a page asks.
- `/api/status` is the JSON: the `/status` text, system (uptime, reboots, OOM kills, RAM, zram), boot (slot from the ABL,
  and whether it is marked successful), storage (the flash and the last backup), network (Wi-Fi, Ethernet (`network.ethernet.up`,
  the rule of `hanoip-ethernet-wifi`), Tailscale), services, watchdog and versions (kernel and the package's pkgrel).
- A field that cannot be read is `null` and the page shows `n/a`; nothing is approximated.
- The address is read at start (`tailscale ip -4`), so nothing about it is written in the repo.
- `hanoip-dashboard --data` prints the same JSON once, on the phone, for a check.

What the page shows: a health ring with six checks (SSH, the bot, Wi-Fi, Tailscale, the watchdog fed within 60 s, no
process killed for lack of memory), rings for the battery and the RAM, charts for the power draw, the CPU, the
temperatures, the ping, the network and the watchdog, bars for zram and the disks, the A/B slot, the services, and the
raw `/status` text. The charts hold only what the open page has seen, up to an hour; a reload starts them again. It warns
below 20 % of battery and from 85 % of RAM or of the internal storage. One column on a phone, a 12-column grid from 960 px, light
and dark.

The first request after the service starts waits for the first slow collection (over 6 s); after that an answer takes a
fraction of a second.

Checked on 2026-11-12: answers from the tailnet; refused on the USB address; no answer on the LAN address; the figures
change each second (image `26111201`). The owner tested the page on a phone and reports it is good. Only the page's look
on the phone was checked by hand; the data and the access were checked by `scripts/test-dashboard` and
`scripts/test-dashboard-page`.

## edgegauge (in the image since `26122501`, beside the dashboard until the comparison ends)

edgegauge is the monitoring agent that will replace the dashboard. Its repository is private until its v0.1.0. It runs
beside the dashboard, which stays as it is: the dashboard on port 8080, edgegauge on 8470, both on the tailnet only.

### How it gets into the image

`pmaports/device/testing/edgegauge` is a package of its own. Its files are not in this repository:
`scripts/edgegauge-source <edgegauge checkout>` builds the release of the commit the APKBUILD pins, in a clone under
`$HANOIP_SRC_DIR/edgegauge-build`, and puts the binary and the files beside the APKBUILD (gitignored) once they match
its sha512sums. The build gives the same bytes from any folder with the same Rust (`_rustc` in the APKBUILD). Another
commit: `UPDATE=1 EDGEGAUGE_COMMIT=<rev> scripts/edgegauge-source <checkout>`, then commit the APKBUILD.
`scripts/duranium-image` takes the apk when the files are there, and apk's `install_if` brings it in beside the mainline
package; without them it says so and builds the image without edgegauge.

| On the phone | Owner, mode | What it is |
|---|---|---|
| `/usr/bin/edgegauge` | root, 0755 | the agent (static, ARM64) |
| `/usr/lib/systemd/system/edgegauge.service` | root, 0644 | the sandboxed service |
| `/usr/lib/systemd/system-preset/20-edgegauge.preset` | root, 0644 | enables it, before the distribution's `disable *` |
| `/usr/lib/sysusers.d/zz-edgegauge.conf` | root, 0644 | the user `edgegauge`, made when the image is built |
| `/usr/lib/tmpfiles.d/edgegauge.conf` | root, 0644 | `/run/edgegauge/metrics.d` at boot |
| `/etc/edgegauge/config.toml` | root, 0644 | edgegauge's configuration for a phone (the image's confext) |
| `/usr/lib/edgegauge/plugins.d/phone` | root, 0755 | the phone's plugin, from the device package |
| `/var/lib/private/edgegauge/` | edgegauge, 0700 | the history, made at the first start; an update keeps it |

The user is in the image's `/etc/passwd`, so it exists before any service starts. Without a named user the D-Bus daemon
of this musl system would drop the agent's connection, and failed services would look fine. Do not edit
`config.toml` on the phone: the copy would hide that of every later image (`scripts/hanoip-etc-opaque` reports it).

### Commands, from the build to the way back

Run on the PC, in the main checkout. "You" means the person: it asks for a password, or the step needs the owner's word.

| # | Command | Who, and what it needs |
|---|---|---|
| 1 | `scripts/edgegauge-source <edgegauge checkout>` | anyone; Rust with the `aarch64-unknown-linux-musl` target |
| 2 | `scripts/setup-pmaports` | anyone |
| 3 | `scripts/pmb build --force device-motorola-hanoip && scripts/pmb build --force edgegauge` | you: `sudo` on the PC |
| 4 | `scripts/duranium-image --image-version=YYMMDDNN` | anyone (podman) |
| 5 | look inside the image (below) | anyone |
| 6 | send it, `systemd-sysupdate`, `scripts/slot-update`, reboot ([Updating the phone](#updating-the-phone)) | the owner's word: it writes `/usr` and the boot partitions of the slot that is not running, and reboots |

Step 5, with `$IMG` the image's `usr` partition file (paths are relative to `/usr`): `dump.erofs
--path=/bin/edgegauge "$IMG"` shows it as `root`, 0755; `dump.erofs --path=/lib/confexts/duranium-base-config/etc/passwd
--cat "$IMG"` has a line for `edgegauge`, and the other users keep their numbers (`systemd-timesync` 989,
`adguardhome` 105); `.../etc/edgegauge/config.toml` and `.../etc/systemd/system/multi-user.target.wants/edgegauge.service`
exist. If `edgegauge` is missing from the image, stop: `install_if` did not bring it in.

The first ten minutes after the reboot, over SSH (`scripts/hanoip-ssh '<command>'`, no `sudo`):

1. `cat /run/hanoip-slot-good` says `yes` (within 600 s of the boot), and `systemctl --failed` lists nothing new.
2. `scripts/hanoip-etc-opaque` on the PC is clean (it asks for the phone's `sudo`).
3. `id edgegauge && systemctl status edgegauge`; `journalctl -b -u edgegauge` has a `listening` line per tailnet address.
4. `journalctl -b | grep 'configures an IP firewall'` prints nothing (the unit's address filter is applied).
5. `/usr/lib/edgegauge/plugins.d/phone` prints a report.
6. `curl -s "http://$(tailscale ip -4):8470/api/v1/status"`: `failed_services` and `time.clock_synchronised` are not
   `null`, and the plugin `phone` has no `failure`.
7. From the PC: `DRY_RUN=1 scripts/compare-edgegauge --old http://<phone>:8080/api/status --new http://<phone>:8470/api/v1/status`.

### Seven days side by side

`scripts/compare-edgegauge` asks both at the same moment once a minute, holds each figure to its rule (exact, per
sample, or the mean of the run, each with its reason) and keeps only counters and a few examples in one small file. It
runs on the PC, which the phone's tailnet lets in; nothing is written on the phone:

```sh
systemd-run --user --unit=edgegauge-compare "$PWD/scripts/compare-edgegauge" \
  --old http://<phone>:8080/api/status --new http://<phone>:8470/api/v1/status
scripts/compare-edgegauge --report      # at any time; exit 1 while a figure differs or was not compared
```

Samples are lost while the PC is off or asleep. After a reboot of the PC, run the same command again: it goes on from
the state file (`~/.local/state/edgegauge-compare.json`). The two daily sums are compared from the first midnight on.

Figures of the dashboard with no counterpart, which leave the page when it goes (`GONE` in the script): the `/status`
text; the GPU's use and clock; the battery's own power, bypass, health and cycles per day; the cable's voltage, current,
USB type and PD mode; ping; reboots, OOM kills, the clock's offset, pressure, tainted, inodes, cooling; the boot mode
and the boot entries; the backup and the flash's wear; Wi-Fi, Ethernet and Tailscale state, DNS time and NIC errors;
the state of `sshd`, the bot and its heartbeat, containers, AdGuard's figures; the package and image versions and the
last update check.

### What it takes

The unit allows 128 MB (throttled from 96 MB), 128 tasks and half of one of the 8 cores. The phone has 3.5 GB with
2.7 GB free. In the first minutes on the phone (2026-12-25) edgegauge held 6 MB (7 at most) and used under 1 % of a core;
the dashboard, asked at the same times, 58 MB (71 at most) and 1 to 2 %. The history is appended about 300 times a day, 2.6 MB in all, each with `fdatasync`; a year is
about 54 MB, the limit 1 GB, and `/var` has 94 GB free. The plugin runs every 10 s. A broken configuration
makes the service restart every 5 s for as long as it lasts, which fills the journal; a port that is taken is tried again
and does not stop the sampling.

### The sandbox and the plugin

The unit leaves readable all that the plugin reads: `/sys` (power supplies, cgroups, watchdog, device tree) is only
read-only (`ProtectKernelTunables`, `ProtectControlGroups`); `/proc/uptime` and `/proc/cmdline` are whole (no
`ProcSubset=` or `ProtectProc=`); `/run`, `/var/lib/hanoip` and `/usr/bin` are read-only at most (`ProtectSystem=strict`);
`PrivateDevices` and `PrivateTmp` hide nothing it uses. `scripts/test-edgegauge-package` refuses a unit that hides any of
it. On the phone (2026-12-25) the plugin gave its 13 items under this unit, without a failure.

### Going back

SSH, DNS, charging, the thermal guard and the watchdog do not depend on edgegauge; it is in no unit's ordering, and
neither `hanoip-health` (sshd and an address) nor `hanoip-sentinel` (AdGuard, sshd, Tailscale) looks at it. A failing
edgegauge cannot keep a slot from being marked good.

| Wanted | Command on the phone | Who |
|---|---|---|
| Stop it until the next boot | `scripts/hanoip-sudo 'systemctl stop edgegauge'` | you, or the agent on request |
| Keep it off | `scripts/hanoip-sudo 'systemctl disable --now edgegauge'`; undo with `enable`. This hides the image's link in later images too, and `hanoip-etc-opaque` does not report it | on request |
| The whole previous image | `scripts/hanoip-sudo 'hanoip-slot-install --switch'`, then `scripts/hanoip-sudo reboot` | the owner's word |
| Out of the next image | build it from a checkout without the private files | with the next update |

The history stays in `/var`, and an image without edgegauge does not read it.

### The phone's plugin

The agent runs it without root, and it prints one report, `edgegauge.plugin/v1`. By hand, on the phone:
`/usr/lib/edgegauge/plugins.d/phone`.

A figure that cannot be read is `null` and its state is `attention`: a broken source does not look fine.

| Item | Read from | `attention` | `problem` |
|---|---|---|---|
| `battery_percent` | `qcom_qg/capacity` | under 20 % (the dashboard's ring) | |
| `charge_limit` | `HIGH` in `hanoip-ml-charge` | cannot tell whether `hanoip-charge` runs | `hanoip-charge` does not run |
| `charging` | `qcom_qg/status` | charging above the limit for 600 s (`/run/hanoip-ml-charge.over`; the dashboard's warning) | |
| `power` | the whole phone: the charger's input current × voltage on the cable, the battery's without it | | |
| `voltage` | `qcom_qg/voltage_now` | | |
| `temperature` | `qcom_qg/temp` | from `hanoip-thermal`'s HOT (40 °C) | from its CAP (45 °C) |
| `cycles` | `qcom_qg/cycle_count`, the mean of the 8 buckets | | |
| `boot_slot` | the ABL's command line, as `hanoip-ml-abl-slot` | | |
| `slot_marked_good` | `/run/hanoip-slot-good`, from `hanoip-health` | no answer after its 600 s deadline | the marking failed |
| `watchdog_active` | the kernel's watchdog is armed and `hanoip-watchdog` runs | | either is not |
| `watchdog_resets` | `/var/lib/hanoip/watchdog/count`; no file is 0 | 1 or more | `MAX` (3), when the watchdog stops rebooting |

The agent adds up two figures a day: `energy_today` from `power`, and `above_limit_today`, the time `battery_percent`
is above `charge_limit` while `charging` is true (the sum's `while`; an agent without it refuses the report). A battery
resting above the limit without charging is not counted, as on the dashboard.
`watchdog_resets` counts only the reboots in a row for a network that did not come back, not a hang that the hardware
watchdog ended. `cycles` is 200 when the PMIC's counters are empty: that is the kernel's estimate (patch 0200).

## Services

The device package's mainline subpackage (`device-motorola-hanoip-mainline`) installs the units, and its preset
(`hanoip.preset`) enables them. Each one that needs restored data waits for it with a unit condition, so
a boot without them is still a clean boot.

| Service | What it does | Check |
|---|---|---|
| `hanoip-charge.service` | Holds the battery at the 75-80 % limit on the cable; the mainline gauge reports the percentage, so `hanoip-qgd` is not needed. While the battery charges above the 80 % mark (the switch did not take), `/run/hanoip-ml-charge.over` holds the uptime at which it began | `hanoip-status` shows the charge line |
| `hanoip-thermal` | From 40 °C pauses charging, from 45 °C caps the CPU, at 55 °C warns on Telegram and powers off | `docs/BATTERY.md` |
| `hanoip-bot` | The Telegram bot: `/up`, `/status`, `/status -h`, `/status -t=MIN -g=MIN`, `/stop`, `/notes` (lists them); only the owner's private chat. Its secrets are in `/etc/hanoip/telegram.env`, restored by `scripts/restore-server` | `hanoip-bot --alert TEXT` sends one message |
| `hanoip-led` | The notification LED | `systemctl status hanoip-led` |
| `hanoip-health` (a one-shot at boot, not a daemon) | Once sshd runs and the phone has an address (`usb0` 172.16.42.1, or `wlan0` or `eth0`), gives the slot the ABL started its tries back (`hanoip-slot good`). If that has not happened within 600 s of the kernel start, it reboots (`reboot -f`), so the ABL counts a failed boot. The Ethernet-only path is still open (#28). The result of the marking is also in `/run/hanoip-slot-good` (`yes` or `no`), readable without root | `journalctl -u hanoip-health`; `fastboot getvar slot-successful:b` |
| `hanoip-usb-gadget` | The USB network (NCM) to the PC | `ip link` shows `usb0` |
| `hanoip-modem` and its helpers (qrtr, pd-mapper, tqftpserv, rmtfs) | Brings the modem up, which runs the Wi-Fi firmware (subpackage `device-motorola-hanoip-modem`) | `dmesg` shows `icnss: WLAN FW is ready` |
| `tailscaled` | The tailnet | `tailscale status` |
| `hanoip-dashboard` | The status page above | `curl` to its tailnet address, port 8080 |
| `hanoip-screen-off` | Keeps the screen off (see "The screen") | the screen stays dark |
| `systemd-timesyncd` | The clock (chrony is not used on Duranium) | `timedatectl` |
| zram | An lz4 swap (zstd before `pkgrel 76`), the mainline `postmarketos-zram-swap` | `swapon --show` |
| `adguardhome` | DNS for the LAN at `$HANOIP_DNS_IP` and on loopback; it runs only while the cable carries that address, see "AdGuard Home" | `nslookup example.com $HANOIP_DNS_IP` from a LAN client, with the cable in |
| `hanoip-adguard-cable` | Runs `adguardhome` only while `eth0` carries `$HANOIP_DNS_IP`; checked every 5 s | `systemctl status hanoip-adguard-cable` |
| `hanoip-adguard-admin.socket` | The AdGuard admin page on `$HANOIP_TAILNET_IP:3000`, tailnet only | `curl` to the tailnet address, port 3000, from a tailnet client |
| `hanoip-dns-guard.timer` | Every minute: AdGuard on DNS-over-TLS while it answers, plain 1.1.1.2 and 9.9.9.9 while port 853 is blocked; each switch is told on Telegram | `journalctl -u hanoip-dns-guard` |
| `hanoip-flash-guard.timer` | Once a day: tells the owner on Telegram when the UFS is more worn than what was last told (life used, spare blocks); what was told is in `/var/lib/hanoip-flash-guard/told` | `systemctl status hanoip-flash-guard`, `journalctl -u hanoip-flash-guard` |
| `hanoip-dns-warm` | After each start of `adguardhome`, asks it again for the names of the last 7 days, from 127.0.0.2 (kept out of the log and statistics) | `journalctl -u hanoip-dns-warm` ("warmed N of M") |

Switched off by the preset, because a headless server does not need them: avahi (mDNS, port 5353), rtkit, systemd-oomd,
the login prompt on the tty (`getty@`). LLMNR and mDNS are off in resolved (its stub stays; AdGuard binds `127.0.0.1` and `$HANOIP_DNS_IP`, never `0.0.0.0`),
and core files are not written.

**Wi-Fi off while Ethernet carries the server.** `hanoip-ethernet-wifi.service` (script `/usr/bin/hanoip-ethernet-wifi`)
runs `nmcli radio wifi off` while eth0 has carrier, an IPv4 address and a default route through it, and `nmcli radio wifi on`
when any of the three is gone (cable out, hub unplugged, lease lost). It samples once a second and changes the radio only
after five samples in a row agree. The radio is a software block (rfkill): the Wi-Fi firmware stays loaded and `hanoip-modem`
is not touched. NetworkManager keeps the radio state across reboots, so the unit decides at boot too, and stopping it turns
Wi-Fi on. Expect an SSH session over Wi-Fi to drop about 5 s after eth0 comes up. Check: `nmcli radio wifi` and
`ip -4 -o addr show dev eth0`. Tested with stand-ins only (`scripts/test-ethernet-wifi`), not yet on the phone. Known limit:
an eth0 with an address and a route but no uplink keeps Wi-Fi off, and then the phone is reachable over eth0 or USB only.

`systemctl is-system-running` says `running` when nothing failed (checked 2026-11-12, no failed unit). `hanoip-status` prints
the health of the phone, one group of values per line (`hanoip-status -h` says what each is and where it is read).

**`/etc/local.d` on Duranium.** The device package installs four scripts there (`10-hanoip-console`,
`20-hanoip-qbootctl`, `30-hanoip-cpufreq`, `40-hanoip-tailscale-dns`). Nothing on systemd ran that directory (no `rc-local`
unit on the phone, checked 2026-11-12), so the console setting, the CPU governor and the Tailscale DNS switch were not
applied at boot. Now `hanoip-local.service` runs the first, third and fourth after `tailscaled`, and
`scripts/test-duranium-boot` checks the unit. `20-hanoip-qbootctl` is left out on purpose: `hanoip-health` marks the slot
the ABL started, and `qbootctl -m` would mark slot a on every boot. Not yet on the phone: it comes with the next image.
The slot marking by `hanoip-health` is what worked on the phone (the boot at 17:48 UTC marked `_b`).

The bot's secrets (token, owner id) live only on the phone in `/etc/hanoip/telegram.env`; they are never printed, logged or
committed. The bot runs fixed commands: text from a message never reaches a shell.

## Tailscale and DNS

The phone does not need MagicDNS. On the 4.14 server `tailscaled` once rewrote `/etc/resolv.conf` to MagicDNS
(`100.100.100.100`), failed to restore it, and looped its own DNS through `tailscale0` (about 7,000 connections in
`TIME_WAIT`, a full conntrack table). The fix was to turn the DNS setting off:

```sh
tailscale set --accept-dns=false     # kept in the Tailscale state
resolvconf -u                        # if Tailscale did not restore the file, do it
tailscale debug prefs | grep CorpDNS # must say false
```

`resolv.conf` then points at the router again. Undo with `tailscale set --accept-dns=true`. The device package ships the
firewall file for Tailscale (`52_hanoip-tailscale.nft`): everything arriving on `tailscale0`, and UDP 41641 (which lets
two peers connect directly) only on `eth*` and `wlan*`. Logging in is still by hand, once: `tailscale up --accept-dns=false`.
On Duranium (checked 2026-11-12): `CorpDNS` is false, and `/etc/resolv.conf` is systemd-resolved's stub (`127.0.0.53`,
search `lan`). The script that reapplies this after a boot (`/etc/local.d/40-hanoip-tailscale-dns.start`) does not run
(see "`/etc/local.d` does not run on Duranium" above), so a Tailscale that turns DNS back on is not undone at boot.
`hanoip-status` still warns if `resolv.conf` shows the Tailscale DNS.

### Reaching the home LAN from the tailnet (subnet route)

The phone advertises the home LAN as a Tailscale subnet route, so the router's admin page and the other LAN devices answer
over the tailnet, for example from a phone on the cellular network. The router itself does not run Tailscale: the package
does not fit its 16 MiB flash. The phone is the gateway, so the route is up only while the phone is.

Set it once. `tailscale up` refuses to change settings unless every non-default flag is repeated, so list them first:

```sh
tailscale debug prefs | grep -E '"(RouteAll|RunSSH|ShieldsUp|CorpDNS|ExitNodeID|AdvertiseRoutes)"'
sudo tailscale up --accept-dns=false --advertise-routes=$HANOIP_LAN_SUBNET <the other non-default flags, if any>
```

Then approve the route in the admin console (Machines, the phone, Edit route settings), and on each client that should use
it turn on "Use subnet routes" in the Tailscale app. Check from the cellular network with `http://$HANOIP_ROUTER_IP`.

On the phone, the packaged fragment `52_hanoip-tailscale.nft` forwards from `tailscale0` and the replies from `eth*`; the
forward chain has policy drop, so nothing else is forwarded. `tailscaled` starts after `nftables.service` (a systemd
drop-in), but a reload of `nftables` after boot wipes Tailscale's `ts-forward` chains: run `sudo systemctl restart
tailscaled` after any `systemctl restart nftables`. A PC already on the LAN reaches the router by the local route, so
`tailscale ping` does not test the subnet route from there: test from outside.

## AdGuard Home (DNS for the home LAN, issue #25)

AdGuard Home (`adguardhome`) answers DNS for the home LAN on port 53, at `$HANOIP_DNS_IP` (in `.env`). It sends ad
domains to `0.0.0.0`. It runs only while the USB Ethernet adapter (`eth0`) carries that address, so it serves clients
only with the cable in.

**Design**

- **Cable only.** The static address `$HANOIP_DNS_IP` on `eth0` comes from the NetworkManager profile `hanoip-ethernet`,
  which the live phone has by hand (the installer that would create it is not committed yet). `hanoip-adguard-cable.service` checks every 5 s and runs AdGuard only while
  `eth0` carries that address. Wi-Fi gets its address by DHCP and does not carry `$HANOIP_DNS_IP`. So on Wi-Fi AdGuard is
  off and clients use the public resolvers.
- **Router.** Since 2026-12-05 a Cudy WR3000E v2 on stock firmware, with a WR3000 v1 as wired mesh satellite (the
  OpenWrt router and its `noresolv`/`strictorder`/`ra_dns` settings are gone; the checks below from 2026-11-29/30 are
  from it). DHCP hands out `$HANOIP_DNS_IP` (Preferred) and `1.1.1.1` (Alternate): the Cudy page has only these two
  fields. The router's own upstream is `1.1.1.1` and `8.8.8.8`, never AdGuard, because the phone's cable profile uses
  the router as DNS. IPv6 is off on the Cudy. "Override All Clients' DNS" stays off: it would send AdGuard's plain-DNS
  upstream back through the router (a loop). A client takes the new list at its next lease renewal (every 2 h) or after
  a reconnect. The router is set by hand in its web UI; this repo does not change it.
- **Admin page on the tailnet only.** `hanoip-adguard-admin.socket` listens on `$HANOIP_TAILNET_IP:3000` (the address is
  in a drop-in written by the installer). It starts `hanoip-adguard-admin.service`, which passes each connection to
  AdGuard's own admin page on `127.0.0.1:880`. The dashboard reads that page on loopback. The LAN address
  and the router get no answer there. An SSH tunnel to it does not work (see PITFALLS).
- **Login.** The page and the API ask for a login: user `hanoip`, password `HANOIP_ADGUARD_PASSWORD` from `.env`. Before
  2026-12-24 there was none, so any tailnet device or local process could change the DNS of the house. The phone keeps it in
  `/etc/credstore/adguard-auth` (root only), and the dashboard, `hanoip-dns-guard` and `hanoip-dns-warm` get it as a systemd
  credential. The API is on port 880 and not 3000: under 1024 no other local process can listen there while AdGuard is
  stopped and collect the login. To change the password, change `.env` and run `scripts/adguard-install` again. Five wrong
  logins over the tailnet lock the login out for 15 minutes for the phone's own units too, because they all come from loopback.
- **Firewall.** `54_hanoip-adguard.nft` opens port 53 (TCP and UDP) on `eth*` and `wlan*`, and nothing else.

**Settings and why** (`/var/lib/adguardhome/AdGuardHome.yaml`)

- `cache_size` 33554432 (32 MiB, was 4 MiB): more answers come from memory.
- `cache_optimistic` true: a stale answer is served while it refreshes, for at most 12 h.
- `ratelimit` 0 (was 20 per /24) on the live phone. Every client now asks AdGuard directly, so a limit of 20 queries per
  second per /24 would be shared by the whole house. AdGuard refused a CIDR in `ratelimit_whitelist` (see PITFALLS), so the
  limit is off. Port 53 answers only on the LAN and the tailnet.

**Install**

`scripts/adguard-install` sends one root script per step (`DRY_RUN=1` only prints them) and can run again at any time:

- (a) `/etc/hanoip/adguard.env`: the LAN address and subnet, read by the cable unit; `/etc/credstore/adguard-auth`: the login.
- (b) The tailnet drop-in `10-tailnet.conf` for the admin socket, then `daemon-reload`. The units and their scripts come with the
  image and are not copied: a copy in `/etc` hides every later version. Step (a) stops, with nothing changed, when it finds old ones.
- (c) The NetworkManager profile `hanoip-ethernet` on `eth0`: static address, the router as gateway and DNS. It is
  created, not brought up.
- (d) Keys of `AdGuardHome.yaml`: the cache, `ratelimit` (set to 0), the query log, the login and the API's address. Done as the
  `adguardhome` user, never as root. It stops the cable unit
  and AdGuard first, keeps the old file as `AdGuardHome.yaml.before-install`, and puts that back if AdGuard does not start.
- (e) `adguardhome.service` is disabled at boot; the cable unit starts it.
- (f) Enables the cable unit and the admin socket.

The cable unit does nothing without `/etc/hanoip/adguard.env`, and `adguardhome.service` does nothing without its YAML.

`scripts/test-adguard` runs the installer without the phone: the root scripts it would send are recorded, and step (d) is
run on a fixture YAML. The installer ran on the phone on 2026-12-05: the env file and the units were replaced, the YAML was
already set, and a reboot with the cable brought AdGuard back by itself.

**Checks** (2026-11-29/30; PC on Wi-Fi, 30 cold names unless said)

- Router to the phone over the cable, 30 pings: average 2.5 ms (min 1.8, max 3.8), no loss.
- PC to AdGuard over the cable, cold names: median 36.5 ms, p90 131 ms, max 383 ms; 30 of 30 answered.
- PC to AdGuard, one name repeated (cache): median 4 ms, p90 5 ms, max 26 ms; one timeout in ten, on the Wi-Fi path,
  not investigated.
- PC to 1.1.1.1, cold names: median 24 ms, p90 69 ms, max 207 ms.
- An ad domain returns `0.0.0.0` through AdGuard.
- Admin page: HTTP 200 from the PC over the tailnet. No answer from the LAN address or from the router.
- Router dnsmasq with its default order, 31 cold queries: AdGuard got one, 1.1.1.1 got almost all. Default order does
  not make AdGuard the first server.
- Router with `strictorder` and AdGuard off the cable: no answer for 90 s. With the default order and the same absence,
  answers come in about 22 ms.
- The PC after a DHCP renewal: resolvers are AdGuard, 1.1.1.1 and 8.8.8.8 (systemd-networkd). An ad domain was not
  blocked on it yet, because its resolver still held the router's IPv6 DNS (see the first limit below).

**Known limits**

- **IPv6 leak (OpenWrt router only).** On OpenWrt, DHCPv6 handed out the router's IPv6 address as DNS, so IPv6 lookups
  could skip AdGuard. The Cudy has IPv6 off (2026-12-05), so it hands out no IPv6 DNS; not re-measured on a client.
- **Phone on Wi-Fi, no AdGuard.** Without the cable AdGuard is off, and clients fall back to `1.1.1.1` after a timeout
  on the first server. Clients on the home Wi-Fi do get AdGuard while the cable is in (checked 2026-12-05).
- **Cable out, AdGuard off.** The admin page and the dashboard's AdGuard figures go down with it. This follows from the
  design; it was not checked.
- **Cold lookups cost more than cached ones.** Since 2026-12-05 the upstreams are `tls://security.cloudflare-dns.com`
  and `tls://dns.quad9.net` with `upstream_mode: parallel`: both block malware, and DNS-over-TLS keeps the names away
  from the ISP. Before, it was plain 9.9.9.9 in `load_balance`. 24 names from the laptop right after a cache clear, two
  runs each: 9.9.9.9 median 23 / 17, p90 49 / 84, max 219 / 229 ms; the new pair 16 / 10, 27 / 16, 48 / 18 ms. Cached:
  2-3 ms in both. In parallel mode the first answer wins, so a name only one of the two blocks can come back unblocked
  from the other. `hanoip-dns-guard` moves AdGuard to plain 1.1.1.2 and 9.9.9.9 after two minutes with the encrypted
  pair failing and plain answering, and back after five good minutes; AdGuard's `fallback_dns` (the same plain pair)
  covers single queries until then, but only after `upstream_timeout` (3 s since the installer sets it; it was 10 s). A list other than those two pairs is
  treated as a manual choice and left alone; `scripts/adguard-install` (step g) sets the encrypted pair. With a wrong
  login the guard's unit fails (it shows among the failed units). While AdGuard's API is not on port 880 (after an update from v3.0.1 or a
  restore, until `scripts/adguard-install` runs) the guard does nothing and says nothing. Not tested on the phone with port 853 really blocked yet.
- **The cache is in memory.** AdGuard cannot keep it across a restart. `hanoip-dns-warm` refills it from the query
  log (on disk) after each start: ~500 different name/type pairs a day here (2026-12-05), so it takes seconds. The
  32 MB cache is far from full; a bigger one would change nothing.
- **Restore resets it.** `scripts/restore-server` puts back the 4.14's YAML: loopback only, the old cache and rate limit.
  It also has no login and its API on port 3000: run `scripts/adguard-install` after every restore.
- **The tailnet subnet route reaches port 53 too.** A tailnet client that uses the route can query AdGuard.

**Not verified yet**

- A reboot with the cable in, to see AdGuard start by itself. A reboot needs the owner's word.
- A client on the cable side blocking ads for a full day.
- The time a client loses when AdGuard is absent (expected: one timeout per client).
- DHCPv6 DNS.

## Firewall

`/etc/nftables.nft` is loaded at boot (enabled). It starts with `flush ruleset` and includes `/etc/nftables.d/*.nft` in name
order; the first match wins. Checked on the phone on 2026-11-12: all the files below are there, and the effective input
chain has policy `drop`, with SSH accepted only on `usb*` and `tailscale0` and dropped from any other interface. `50_sshd.nft` is a symlink to pmOS's `nftables.avail`.

| File | From | Does |
|---|---|---|
| `01_wwan.nft` | pmOS | Drops everything on `wwan*` and `qmapmux*` |
| `02_hanoip-ssh.nft` | this repo | SSH only over `usb*` and `tailscale0`; the AdGuard page (3000), the dashboard (8080) and edgegauge (8470) refused over `usb*` |
| `10_dhcp.nft` | pmOS | DHCP on `usb*` and `wlan*` |
| `50_ausweisapp2.nft`, `50_localsend.nft` | pmOS | Ports of those apps |
| `50_sshd.nft` | pmOS | Accepts port 22 from everywhere; the file above wins first |
| `51_hotspot.nft` | pmOS | Hotspot rules (accepts 53 on `wlan*`, used by AdGuard) |
| `54_hanoip-adguard.nft` | this repo | DNS (port 53) on `eth*` and `wlan*` for AdGuard Home |
| `51_usb_inet.nft` | pmOS | Accepts **everything** coming in over `usb*` |
| `52_hanoip-tailscale.nft` | this repo | Everything on `tailscale0`, forwarding from `tailscale0` to the LAN (the subnet route) and back only the replies, UDP 41641 only on `eth*` and `wlan*` |

Do not open a port, weaken a rule, enable password login or add a public-facing service without a decision. To change a
rule on the running phone without wiping Tailscale's own tables, use `nft insert rule` and `nft replace rule`; a reload of
`/etc/nftables.nft` starts with `flush ruleset` and also wipes Tailscale's `ts-forward` chains, so run `sudo systemctl
restart tailscaled` after it.

## The screen

The screen is off from the start of the boot and stays off after every reboot (`hanoip-screen-off.service`). The kernel
cuts the panel supplies (`vddio`, `lab`, `ibb`, from the LCDB and the PM6150L) and the backlight, and the phone keeps
running, with SSH and Tailscale. The boot parameter `hanoip_splashfb.screen_off=1` does this; the image built by
`scripts/mkbootimg-kernel` carries it.

There is no command to switch the screen on a running system. It comes back with a reboot of an image built without the
parameter (the 4.14 way, `scripts/mkbootimg-kernel` with `KERNEL_CMDLINE="ignore_loglevel fbcon=font:SUN12x22"`, flashed
to `boot_b`). Do not use `echo 4 > /sys/class/graphics/fb0/blank`: it only touches the backlight and does not blank the
screen. The kernel log is still written; follow it over SSH.

## Memory, disks and what the kernel offers

- **zram**: zstd on the frozen 4.14, lz4 on the mainline since pkgrel 76 (#32), 150 % of RAM, `swappiness=180`, `page-cluster=0`. On a sample of real files zstd packed 2.24x at about
  34 MiB/s, against lz4's 1.65x at about 180 MiB/s. Not measured under real memory pressure (issue #32).
- **btrfs** is built in (`CONFIG_BTRFS_FS`). The NAS partitions that used it are no longer mounted.
- **Containers**: user, PID and network namespaces, the `pids` and `devices` cgroups, `br_netfilter` (built in), `overlayfs`,
  `veth`, `macvlan`. Use `crun`: the `runc` of Alpine edge panics on 4.14 (the mainline kernel has not been tested with it).
  Not available on the 4.14: WireGuard (use Tailscale), `CFS_BANDWIDTH`, swarm/overlay networks.
- **Watchdog**: `/dev/watchdog0` is `qcom_wdt` with a 20 s timeout, active (checked 2026-11-12). systemd feeds it: the
  device package sets `RuntimeWatchdogSec=20` (`90-hanoip-watchdog.conf`), and `systemctl show` reports
  `RuntimeWatchdogUSec=20s` and `WatchdogDevice=/dev/watchdog0`. That only covers a hang of PID 1: on 2026-12-05 the
  services stalled while PID 1 kept feeding, and the phone stayed hung until someone pressed the button. Since pkgrel 66
  `hanoip-watchdog.service` runs the 4.14 script under systemd: it sends `WATCHDOG=1` every 10 s (`WatchdogSec=2min`); a
  stall gets it restarted, a second stall within 30 minutes reboots (`StartLimitAction=reboot-immediate` since pkgrel
  67: `reboot-force` still unmounts and syncs), and a gateway
  silent for 5 minutes reboots as on the 4.14 (at most 3, until a day after the last one; none in the first 15 minutes). A crash is not
  restarted, so a broken script shows as a failed unit instead of a reboot loop. That `WATCHDOG=1` reaches systemd from
  the script, and that a silent script is killed, was checked on the phone with transient units (2026-12-06). What a
  hang leaves behind is in **Debugging a hang** below. On 2026-12-06 that was not enough: the disk stopped completing
  writes, AdGuard, tailscaled and sshd froze with it, and the script, which only pings the gateway and runs
  `systemd-notify` (both in memory), kept reporting fine for 1.5 h. `hanoip-sentinel.service` (pkgrel 67) covers it:
  every 10 s it writes and fsyncs `/var/lib/hanoip/sentinel-alive` in a thread, and when a write has not finished in
  90 s it writes the reason to the kernel log, lists the blocked tasks (sysrq `w`) and crashes the kernel (sysrq `c`);
  `90-hanoip-sentinel.conf` sets `kernel.panic=10`, so the phone reboots, and a panic keeps the RAM log. From pkgrel 68, after
  30 s stuck and again before the crash it sends the storage's state (in flight on `sdb`, `loop0` and the root, CX
  level, UFS clock and runtime PM, UFS error counters, I/O pressure, blocked tasks) to the kernel log and to Telegram,
  over a connection loaded beforehand (no disk, no DNS). From pkgrel 70 each report is followed by the kernel log as a
  file (`hanoip-kernel-stuck-*.txt`, `hanoip-kernel-crash-*.txt`), read from `/dev/kmsg` after a sysrq `w`, so the
  blocked tasks' stacks leave the phone before the crash (#53). Its memory is
  locked and that path runs no program from the disk. The same daemon asks AdGuard for a name on `127.0.0.1`, reads
  sshd's banner (every 30 s: each probe logs a `[preauth]` line) and asks tailscaled's local API for its state; three
  bad checks restart that service and tell Telegram, and if AdGuard or sshd are still down 3 minutes after the first
  failure it reboots (crashing the kernel if that reboot hangs). tailscaled only gets restarts: it is also down when
  the internet is. A restart needs the disk, so for a stalled disk the crash is what brings the services back. Under
  it, `kernel.hung_task_panic=1` with a 240 s timeout panics on any task blocked that long. The dashboard's watchdog ring reads the sysfs
  timeout, so it shows the time since the last feed; its resets count reads `n/a`, because that count is kept by the
  4.14 feeder. A stopped watchdog on Duranium is not tested (open item 4 in [`DURANIUM.md`](DURANIUM.md)).
- **Kernel modules** load (patch 0010). The module tree has to come from the same build as the running kernel;
  `scripts/push-modules` copies it and checks the release.

**Root filesystem and I/O scheduler: ext4 and `mq-deadline`** (decided 2026-12-20, issues #33 and #34). f2fs was faster on
`fsync`-bound writes (about 2x) but had a DNS tail about 3x longer under heavy writes, `none` made no difference to DNS
latency, and moving the root means rewriting `userdata`. The figures and their limits are in `NOTES.md`; reproduce them
with `scripts/bench-fs-ufs`. Btrfs has its own issue.

**Flash wear:** the dashboard reads the UFS health descriptor: the life used, in steps of 10 % (the phone read 30 to 40 %
on 2026-12-20), and the spare blocks (normal, warning at 80 % used, critical at 90 %). `hanoip-flash-guard` checks it once
a day and tells the owner on Telegram when either gets worse. `DRY_RUN=1 python3 /etc/hanoip/hanoip-flash-guard` (as
root) shows what it would send.

## Updating the phone

An update has two halves: `systemd-sysupdate` writes the new `/usr`, and `scripts/slot-update` writes the kernel, the initramfs and the command
line into `boot`, `vendor_boot` and `dtbo` of the slot that is not running, because the ABL starts the phone from there and reads nothing from the ESP.
The device package and the kernel are built on the PC with
pmbootstrap, which asks for your sudo password, so the person runs it. Done once for `26111201`:

```sh
scripts/setup-pmaports                                             # pmaports checkout + this repo's packages
scripts/pmb build --force device-motorola-hanoip                   # the device package (sudo: you run it)
scripts/duranium-image --image-version=YYMMDDNN                    # the image, from Nura's duranium-build (mkosi, podman)
```

Then look inside the image before sending it (`dump.erofs --path=/share/... --cat`; the paths are relative to `/usr`), check
that `pkgrel` reads the new value, compress the `usr` and `usr-verity` files with `zstd`, and copy them and the `.efi` to
`/var/tmp/hanoip-update/` on the phone. Make that folder yours first, so that no other process can swap a file after the
hashes are compared; the command fails when somebody else owns it:

```sh
scripts/hanoip-ssh 'd=/var/tmp/hanoip-update; mkdir -p $d && [ -O $d ] && [ ! -L $d ] && chmod 755 $d'
```

Compare the hashes on both ends, then:

```sh
scripts/hanoip-sudo 'systemd-run --unit=hanoip-update-now --collect --wait /usr/lib/systemd/systemd-sysupdate update'   # writes the free /usr pair
scripts/hanoip-sudo '/usr/lib/systemd/systemd-sysupdate list'     # the new version must be "current", not "partial"
scripts/slot-update IMAGE.efi BASE.dtb                            # writes the slot that is not running and makes it the next one
scripts/hanoip-sudo reboot
```

- `BASE.dtb` is the device tree inside the U-Boot image (`docs/MAINLINE.md`, section 7i).
- The update runs as a service of the phone, so a lost SSH connection does not cut it. A version left "partial" needs
  `systemd-sysupdate vacuum` before the update is tried again.
- **Do not reboot between the two.** `systemd-sysupdate` replaces the `/usr` of the other slot, so until `slot-update` has written that slot the phone
  has no fallback. After `sysupdate` alone, the phone keeps starting the old version.
- **To go back a version:** `scripts/hanoip-sudo 'hanoip-slot-install --switch'` and reboot. The other slot starts as it is.
- A new version has three tries. If it never becomes reachable the ABL starts the other slot (about 11 minutes when it does not find its `/usr`)
  and `hanoip-health` tells the owner on Telegram.

After the reboot, `scripts/hanoip-etc-opaque` must say "no opaque directory in the /etc overlay, no copy over the image's units,
scripts or firewall files", with no "only on the phone" line. `/etc` is an overlay
(the image's confext below, the phone's changes in `/var/lib/extensions.mutable/etc`); a directory first created on the
phone where the image had none hides that directory in every later image, and a copy of a unit, script or firewall file hides the
image's. `--fix` clears both (then reboot); a copy that hid a file is moved to `/var/lib/hanoip/etc-copies`. Package scripts (`post-upgrade`) do not run on an image update, so a file they
used to delete stays until it is deleted by hand.

- The installed version stays in the slot it runs from, which is never written. `/usr/bin/hanoip-ml-abl-slot` says which one that is.
- `userdata` is not part of an update. It is written only from the rescue
  root with `scripts/duranium-write-userdata`, which erases it: run `scripts/restore-server` after every write.
- Scripts that change something take `DRY_RUN=1` (print and stop). `scripts/check-repo` is the gate before every commit;
  `scripts/test-*` need no phone.

## Getting it back

- **A slot that failed its three tries** is marked unbootable and the ABL starts the other one. `scripts/slot-update` writes it again. By hand:
  check with `fastboot getvar slot-unbootable:b`, then `fastboot set_active b` and `fastboot reboot`.
- **Neither slot starts:** with the cable, `fastboot boot` the U-Boot image kept on the PC. It starts Duranium from `userdata` with the UKI on the ESP.
  The Alpine root in `super` is the last resort: U-Boot goes to it when Duranium's EFI fails (tested on 2026-12-21 with an image patched by hand to
  skip EFI; no script builds that one).
- **`poweroff` with power on the cable** turns the phone off and on again. To keep it off, unplug it.
- **A bad image**: the phone does not come back over the network. Hold Volume Down while powering on, or use fastboot,
  and set the other slot active. The backups of `boot_b` and `vendor_boot` are on the PC in `$HANOIP_BACKUP_DIR`; a phone
  that does not boot cannot hand its own backup back, which is why they live on the PC.
- **Never write the `misc` backup back as it is** (it starts with `bootonce-bootloader` and would drop the phone into the
  bootloader once); zero those bytes first. If you zero the in-use slot's `dtbo` for a test, restore it before any reboot.
- **The battery must not die**: it clears the PMIC data (the cycle counters). `scripts/restore-cycle-counts` puts the
  counters back; `restore-server` restores the cycle-count marker.
- **Rebooting with the raw `reboot()` syscall** (`scripts/reboot-bootloader` does) skips the clean shutdown, so the boot's
  log is not written. Use `reboot` when the log matters.
- **What recovers by itself, and what does not** (issue #17; the Duranium column is not tested yet):

  | Failure | 4.14 server | Duranium (2026-11-12; none of it tested on the phone) |
  |---|---|---|
  | Userspace hang | `hanoip-watchdog` fed `/dev/watchdog`; the phone reset in about a minute | systemd feeds `qcom_wdt` (20 s); a hang of PID 1 stops the feed, so the hardware resets the phone. A stall of `hanoip-watchdog` itself gets it restarted, two reboot. A stalled disk (2026-12-05 and 2026-12-06: PID 1 alive, services hung, `hanoip-watchdog` still fine) is caught by `hanoip-sentinel` since pkgrel 67: kernel crash and reboot after 90 s |
  | AdGuard, sshd or tailscaled hung or dead | not covered | `hanoip-sentinel` (pkgrel 67) restarts it after three bad checks (30 s; 90 s for sshd) and tells Telegram; AdGuard or sshd still down 3 minutes later reboots, once a day at most; after that it only restarts the service and says so |
  | Network lost (gateway silent for 5 minutes, no USB link) | the watchdog service stopped feeding on purpose, up to 3 resets in a row, and told Telegram after the reset | `hanoip-watchdog.service` reboots (pkgrel 66), with the same limits and the message after the reset |
  | Kernel hang | no, the Qualcomm watchdog had no device node | `qcom_wdt` is armed and nothing feeds it, so it should reset in about 20 s |
  | sshd down after a boot | not covered | `hanoip-health` reboots after 600 s without sshd and an address; the slot then counts a failed boot. `scripts/test-duranium-boot` covers the script, not the phone |
  | Power cut | not tested | not tested |

  On the 4.14, stopping the feeder was safe (the magic close was written); killing it with `kill -9` left the watchdog armed.
- **Debugging a hang** (pkgrel 66). What survives one, from the most to the least likely to hold its last minutes:
  - `/var/log/hanoip/blackbox.log` (and `.1`): `hanoip-blackbox` writes a line every 30 s and syncs it at once, with free
    memory, zram in use, PSI (memory, I/O, CPU: some/full avg10), load, tasks blocked on I/O and their names, and the four
    largest processes; before each sample it copies the kernel's warnings and worse (`kmsg <level>` lines), so the
    hang detectors' reports reach the disk even when journald stalls. Its memory is locked and it runs at `Nice=-10`, so it is the last to stall. Rising memory pressure
    and zram before the end point at memory; blocked tasks and I/O pressure at the disk.
    `scripts/hanoip-sudo 'tail -n 20 /var/log/hanoip/blackbox.log'`.
  - The journal of the boot before: `journalctl -b -1`. It now syncs every 30 s (`SyncIntervalSec=30s`), not every
    5 minutes, so less is lost. `journalctl -b -1 -u hanoip-watchdog` shows a watchdog timeout.
  - pstore (`/sys/fs/pstore`, archived by `systemd-pstore` to `/var/lib/systemd/pstore`): the kernel has ramoops
    (4 MiB at `0x9d800000`, console and `/dev/pmsg0`; the console zone only gets what passes `quiet`, errors and worse).
    It depends on the reset: after a panic it held the oops once (`docs/DURANIUM.md`, the fbcon oops of 2026-11-11) but not after the sysrq panic of 2026-12-06 (the journal had it, the disk being fine), after a
    clean `systemctl reboot` it was empty, and with `/sys/kernel/reboot/mode` set to `warm` too (2026-12-06): the
    kernel reset through U-Boot's EFI runtime ("Remapping and enabling EFI services"), which ignores the mode. Keeping
    it would need ramoops moved (the stock recovery's `0xaf000000` survived a reboot) in U-Boot's device tree, which
    the kernel uses: a new U-Boot in `boot_a`/`boot_b`.
  - The kernel's hang detectors (kernel `pkgrel 2`): a task in D state for 120 s, a soft or hard CPU lockup and a stalled
    workqueue print a warning with a backtrace (errors, so they pass `quiet` into the journal and the ramoops console).
    A hard lockup panics. Since pkgrel 67 a hung task panics too (`kernel.hung_task_panic=1`), with the timeout raised to
    240 s (`90-hanoip-sentinel.conf`) so a slow disk spinning up does not; until then a hung task only warned.
  - `hanoip-sentinel`'s reason line (`hanoip-sentinel: stuck for ...`) and the blocked tasks it lists (sysrq `w`) go to
    the kernel log just before it crashes the kernel. pstore kept none of it on 2026-12-15; from pkgrel 70 the same log
    reaches Telegram as a file before the crash.
