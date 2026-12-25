# Moto G60 (hanoip), mainline Linux and Duranium: where it stands

State on 2026-12-25 (release v3.0.1 plus the security fixes of the audit and edgegauge, not released yet). The phone runs as a headless server on Linux 7.3 from kernel.org with Duranium
(postmarketOS with systemd, immutable `/usr`, A/B updates), image `26122501`, started by the ABL itself from
either slot, with no U-Boot, and everything but edgegauge (private until its v0.1.0) is published on GitHub with the scripts to rebuild and update it. Many rows were checked on
an earlier image, which they name. The rows below that say "4.14" describe the earlier downstream server, frozen as
v0.2.2; the Duranium and mainline rows at the bottom are the running system. How the phone is run:
[`HOMELAB.md`](HOMELAB.md). What broke and where it is kept from breaking again: [`PITFALLS.md`](PITFALLS.md). The
kernel plan: section 5 below; the mainline work: [`MAINLINE.md`](MAINLINE.md). Open work: the GitHub issues, roadmap
#20.

| Area | State | Since | Evidence |
|---|---|---|---|
| Downstream kernel (4.14, cool585 Cybertron v18) | pmOS edge boots on its own from `boot_b` + `vendor_boot_b`, 104 GB root on `userdata`; package `pkgrel 12` with patches 0001-0010 | 2026-10-24 | `scripts/test-kernel-config`; section 4 below |
| Access | SSH over the USB cable and the tailnet only, keys only | 2026-11-04 | `scripts/test-firewall`; HOMELAB |
| Subnet route to the home LAN | The router's admin page opens over the tailnet from a phone on the cellular network, with "Use subnet routes" on. On 2026-11-14 the rules were hand-made files on the phone (`53_hanoip-tailscale-forward.nft` and a systemd drop-in); since 2026-12-24 (image `26122402`) only the packaged rules are loaded: the hand-made file, still there until then, let the LAN open connections into the tailnet. The page was not opened again from the cellular network since | 2026-11-14 | owner checked the page from the cellular network, 2026-11-14; `scripts/test-firewall`; HOMELAB, "Reaching the home LAN from the tailnet" |
| AdGuard Home on the USB cable: DNS for the LAN at `$HANOIP_DNS_IP` (issue #25) | Answers while the USB Ethernet (`eth0`) carries `$HANOIP_DNS_IP`: 30 of 30 cold names from the PC, and an ad domain returns `0.0.0.0`. Off on Wi-Fi by design | 2026-11-29/30; reboot 2026-12-05 | Reboot 2026-12-05: AdGuard started by itself with the cable, then DNS answered `example.com` from the PC and returned `0.0.0.0` for an ad domain; HOMELAB, "AdGuard Home", "Checks"; `scripts/test-adguard` checks the units and the installer |
| AdGuard admin page on the tailnet only | `$HANOIP_TAILNET_IP:3000` answers over the tailnet (HTTP 200 from the PC); no answer from the LAN address or the router | 2026-11-29/30 | HOMELAB, "Checks"; `scripts/test-adguard` (units and drop-in) |
| AdGuard login | The API answers 401 without the login and 200 with it, over the tailnet and on loopback; the DNS guard, the warm-up and the dashboard use it, also after a reboot (image `26122403`) | 2026-12-24 | `scripts/test-adguard`; DURANIUM, "Images `26122401` to `26122403`" |
| Router hands out AdGuard first (DHCP) | Cudy WR3000E v2 since 2026-12-05: the PC's Wi-Fi, on a fresh lease, got AdGuard and 1.1.1.1, and `doubleclick.net` through AdGuard returns `0.0.0.0`. Before, on OpenWrt: AdGuard, 1.1.1.1 and 8.8.8.8 (2026-11-29/30) | 2026-12-05 | HOMELAB, "AdGuard Home"; the router is set by hand, no test |
| AdGuard cache and settings | Cache 32 MiB with optimistic serving; a repeated name answers in a median 4 ms, against 36.5 ms for a cold name (PC, cable) | 2026-11-29/30 | HOMELAB, "Checks" |
| AdGuard: open | IPv6 DNS leak, seen on the OpenWrt router (DHCPv6 handed out the router's IPv6 address as DNS). The Cudy that replaced it on 2026-12-05 has IPv6 off; not re-measured on a client. `scripts/adguard-install` ran on the phone on 2026-12-05: the env file and the three units were replaced, the YAML was already set | - | HOMELAB, "Known limits"; PITFALLS, "DNS and AdGuard Home" |
| AdGuard: not verified | A client on the cable blocking ads for a full day; time lost per client when AdGuard is absent (expected: one timeout); DHCPv6 DNS | - | not checked yet |
| Kernel modules | load (patch 0010); the tree must come from the running kernel's build | 2026-11-01 | `scripts/test-kernel-config`; PITFALLS |
| Wi-Fi (WCN3990) | works: 2.4/5 GHz, WPA3, back after a reboot; the userspace is the `-modem` subpackage. A 24 h hold was not measured | 2026-10-30, packaged 2026-11-01 | `scripts/test-modem-package`; `userspace/modem/README.md` |
| Battery percentage, charge limit, heat | `hanoip-qgd` (Rust), `hanoip-charge-limit` (holds 80-82 % on the cable), `hanoip-thermal` | 2026-10-28 | `scripts/test-qgd`, `test-charge-limit`, `test-thermal`; `BATTERY.md` |
| Cycle counters | restored (`bms/cycle_counts` writable), kept across reboots | 2026-11-01 | `scripts/test-cycle-counts`, `test-restore-cycle-counts` |
| Telegram bot and `/status` | Rust since 2026-11-01; the package no longer needs `python3`. Commands checked on Telegram by the owner (issue #22) | 2026-11-01 | `scripts/test-bot`, `scripts/test-status` |
| A/B slot | `qbootctl -m` at every boot marks slot b successful | 2026-10-24 | PITFALLS (docs only) |
| zram | lz4, 5.2 GB, priority 300 (zstd before image `26122003`) | 2026-12-20 | `swapon --show`, `comp_algorithm` on the phone; `scripts/test-deviceinfo` |
| Containers | namespaces, `pids`/`devices` cgroups, NAT/bridge; use `crun` (the `runc` of Alpine edge panics on 4.14) | 2026-11-01 | NOTES; `scripts/test-kernel-config` |
| Watchdog | software `/dev/watchdog`; left unfed it restarted the phone in about 45 s; nothing feeds it at boot (issue #17) | 2026-11-01 | NOTES |
| Hang watch on Duranium | image `26120504` (device `pkgrel 66`, kernel `pkgrel 2`): `hanoip-watchdog.service` active at boot (`WatchdogUSec=2min`), `hanoip-blackbox.service` writes `/var/log/hanoip/blackbox.log` every 30 s with kernel warnings copied, the kernel's hang detectors are on (`/proc/config.gz`, `hung_task_timeout_secs` 120), the journal syncs every 30 s (issue #17). On 2026-12-06, 12 minutes after that boot, the disk stopped completing writes and the phone froze for 1.5 h with none of it resetting the phone: `hanoip-watchdog` only pings the gateway. The black box showed a clean last line (memory free, no pressure, nothing blocked). `hanoip-sentinel` (pkgrel 67, `scripts/test-sentinel`) is built for that and runs in image `26120506` (pkgrel 68, which also sends the storage state to Telegram when a write is stuck) with `kernel.hung_task_panic=1` (240 s) and `kernel.panic=10`; a deliberate panic brought the phone back in 78 s. On 2026-12-07 it caught a real stall (writes held before the UFS disk, the UFS clock-scaling worker blocked) and crashed the kernel after 90 s. Both UFS runtime PM states read `active` (turned off by hand the day before), so runtime PM is not the trigger. The fix, UFS clock scaling off (`90-hanoip-ufs.rules`, `pkgrel 69`), is in the next row | 2026-12-06 | `scripts/test-watchdog`, `scripts/test-blackbox`, `scripts/test-mainline-kernel-package`; `docs/HOMELAB.md` |
| UFS clock scaling off and the kernel log on Telegram (issues #52, #53) | image `26121502` (device `pkgrel 70`, kernel `pkgrel 2`), running since 2026-12-15: `clkscale_enable` reads 0 from `/usr/lib/udev/rules.d/90-hanoip-ufs.rules` and the UFS clocks run at their top rate; `systemctl is-system-running` says `running`, nothing failed, slot b marked successful; the sentinel's state line carries `ufs_clkscale=0`. A simulated stall (a copy of the sentinel, a write that never finishes, sysrq `c` dropped) sent both reports and both kernel-log files to Telegram. Not yet seen: a real stall with clock scaling off | 2026-12-15 | `scripts/test-sentinel`; `docs/DURANIUM.md` |
| DNS latency under load (issues #51, #55) | image `26121801` (device `pkgrel 72`, kernel `pkgrel 3`), running since 2026-12-18: cached names from a LAN PC at 1000 queries/s answer with a p99 of 4.0 ms (14.4 before) and, with every CPU busy, 6.6 to 9.1 ms (37.2 before); the cause was the query log's batch of 1000 and the USB interrupt on a little core. `HZ=250` with lazy preemption: no change idle or at light load, about 5 % more context switches per second, half the idle timer interrupts, and a p99 under full saturation inside the noise (9.1 against 6.6 ms). `fq_codel`: during a 4 GB upload from the phone the DNS p99 went from 11.5 to 5.2 ms. Not measured: HZ 100, the cost of the 100 us wake-up limit on the big cores in heat and battery | 2026-12-18 | `NOTES.md` "DNS latency, the 250 Hz tick and fq_codel"; `scripts/test-duranium-boot`, `scripts/test-adguard`, `scripts/test-mainline-kernel-package` |
| Root filesystem and I/O scheduler (issues #33, #34) | ext4 and `mq-deadline` stay, chosen from measurements on the phone (f2fs faster on `fsync` writes, worse DNS tail under heavy writes; `none` no different for DNS); kyber not measured | 2026-12-20 | `NOTES.md`; `scripts/bench-fs-ufs`, `scripts/test-bench-fs-ufs`; `docs/HOMELAB.md` |
| Flash wear on the dashboard and on Telegram (issue #58) | image `26122001` (device `pkgrel 74`): the dashboard shows life used and spare blocks in words, confirmed by the owner (life step 4, spare normal); `hanoip-flash-guard.timer` scheduled, one run without error; no alert has been sent on the phone (nothing got worse) | 2026-12-20 | `docs/DURANIUM.md`; `scripts/test-flash-guard`, `scripts/test-dashboard-page`, `scripts/test-bot` |
| Ethernet comes back after the hub drops the host role (issue #54) | Seen from `/run` on 2026-12-17: two real drops during a heavy upload from the phone came back in about 50 s each with no replug, and a role dropped by hand came back with `eth0` at 480 Mbit/s in 29 s. In image `26121801` the same script is in `/usr`; a new drop with that image was not seen yet. Why the hub drops under load is not known | 2026-12-17 | `docs/PITFALLS.md`; `scripts/test-duranium-boot` |
| btrfs | built in (kernel config). The NAS disk's two partitions mounted read-write and `btrfs scrub` found no errors until 2026-12-18, when the server stopped mounting them; the disk is untouched (issue #19) | 2026-11-04 | `scripts/test-kernel-config`; `docs/HOMELAB.md` |
| Samba, Syncthing and the NAS disk | Removed from the source on 2026-12-18: the two services, their firewall rule, the disk's mounts, their users, the dashboard fields and the restore steps. The disk and its data were not touched, and the images since `26122001` no longer carry them. Issue #27 (their checks from a client) was closed as not planned | 2026-12-18 | `CHANGELOG.md` (2.0.0); `scripts/test-firewall`, `scripts/test-dashboard`, `scripts/test-duranium-boot`, `scripts/test-restore-server` |
| Front LED as a power indicator | solid with the cable in, a short flash every 3 s on the battery; checked by eye after the fix | 2026-11-04 | `scripts/test-led`; `docs/PITFALLS.md` |
| USB host through a hub | Ethernet, a UAS disk at 24.6 MB/s and PD charging in bypass work (issue #3). On Duranium (kernel 7.3, `hanoip-usb-role` at boot): the hub enumerates at 480 Mbit/s when it is plugged into the running system. After a reboot with the hub on the cable the role alone left everything at 12 Mbit/s (the NAS read at 990 kB/s, 2026-11-14); a Type-C reconnection (port type source, then dual) brought hub, disk and Ethernet to 480 without a replug, and `hanoip-usb-role boot` does it (`pkgrel 57` leaves a port that is already host alone). With the hub: plugged into the running system, after a reconnection and after a reboot with the hub on the cable, everything at 480, 0 TX errors on `eth0`, the disk read at 30 MB/s over UAS, about 90 Mbit/s of internet both ways. On `26111401`, ten reboots in a row passed: each boot at 480 with `eth0` as the default route and the boot marked good (`docs/DURANIUM.md`, "USB host at 480 Mbit/s with two hubs"). `eth0` takes the default route, `ping -I eth0 1.1.1.1` 0% loss; the NAS mounts read-write with btrfs error counters at 0, charging holds at the limiter (PD 5 V / 3 A, the phone sinks) | 2026-11-14 | `docs/PITFALLS.md` (hub on the cable); `scripts/test-duranium-boot` ("USB role at boot") |
| Bridgesil USB-C hub with WCH `1a86:e398` Ethernet, PD charger on the hub (issue #41, partly checked) | On the phone (image `26111401`-era package, 2026-11-24): the hub does the data role swap itself and enumerates at 480 Mbit/s; `eth0` links in NCM at 1000 Mbit/s with no configuration switch; the phone sinks PD and charges (about 1 A into the battery while below the limiter) with Ethernet in use. Two bugs found and fixed in `pkgrel 59` (random MAC, ARP conflict with `wlan0`: `docs/PITFALLS.md`), tried by hand on the phone and tested without it. Speed to a wired 1 Gbit/s notebook with `iperf3`: about 260 Mbit/s up and 335 Mbit/s down, the USB 2.0 limit: the device tree has `maximum-speed = "high-speed"` and no SuperSpeed PHY, so nothing sits on the USB 3 bus. With the server device tree (`kernel/mainline/dts`) in a U-Boot started by `fastboot boot` (RAM only, nothing written, 2026-11-24): the QMP USB 3 PHY probes with no error and `maximum_speed` of the gadget is `super-speed`, but the xHCI SuperSpeed port of the hub stays in `RxDetect` in both cable orientations, so the hub still runs at 480 Mbit/s; U-Boot has no driver for that PHY (its own USB gadget does not come up with this tree); `lstopo`, `lscpu` and sysfs show the real caches, and the sound card and cameras are gone, with no failed unit. Not checked yet: 10 and 100 Mbit/s, a repeated replug, the package installed on the phone, the SuperSpeed link (issue #42; see the USB 3 row below). The server tree on the phone is issue #43. Other hubs, tried on a notebook and not this one: hub 2 is a USB 3 hub (the notebook sees its SuperSpeed half `05e3:0626` and its USB 2 half `05e3:0610`); with the phone behind hub 2 the notebook never enumerated the phone. A USB 2 device on the same hub port was not tested | 2026-11-24 | `scripts/test-ethernet-wifi` ("hub ethernet addressing"); issue #41; NOTES.md, section 2026-11-29 (hub 2) |
| USB 3 (SuperSpeed) on the phone | Does not work so far. With the USB 3 PHY on, the xHCI SuperSpeed port stays in `Link=RxDetect` in both cable orientations, so the phone's USB runs at 480 Mbit/s (USB 2.0). A direct cable to a notebook also negotiates 480 Mbit/s at both ends, while that notebook's SuperSpeed ports link at 5000M with a USB 3 pendrive. The cause is open: the cable, the PHY state at link time, or the reset order. Patches 0197 to 0199 (SM7150 PHY tables, SIGDET, combo mode) are in the series and have no link measurement yet | 2026-11-29 | NOTES.md, section "USB 3 on the phone: state on 2026-11-29"; issue #42 |
| Not supported | WireGuard (not in 4.14; Tailscale instead), a hardware watchdog (no device node), `CFS_BANDWIDTH` (needs `!SCHED_WALT`), swarm/overlay networks | | NOTES |
| Package update flashes `boot` and `vendor_boot` | boot-deploy's images from the repo's deviceinfo boot; the 2026-10-30 hang was `console=tty0` first in the command line, now `console=ttyMSM0,115200n8` first; a package update flashed both partitions and booted (issue #21, v0.1.13) | 2026-11-02 | `scripts/test-deviceinfo`; NOTES |
| Duranium (Nura's systemd image) on `userdata`, slots a and b | The running system, since 2026-11-11: image `26111401` with device package `pkgrel 57` (`26111304` is the fallback; the details of each image are in `DURANIUM.md`). The paragraph below was written at image `26111201` (`pkgrel 54`) and keeps the checks of that date. Kernel 7.3.0, delivered by `systemd-sysupdate` over the USB cable (`/var/tmp/hanoip-update`, hashes checked). Slot b boots it with the new U-Boot from `boot_b`: `fastboot getvar slot-successful:b` is `yes`, `unbootable:b` is `no`, and the ABL reports `_b` (`/usr/bin/hanoip-ml-abl-slot`). Ten reboots in a row on slot b came back each time on `_b`, with SSH on the tailnet and the health mark set; at each check systemd still showed `starting`, waiting for the NAS disk devices (the mounts are `nofail`). Earlier, on slot a: `running` with nothing failed, sshd up 12.7 s into the boot, the rollback from a UKI broken on purpose, a kernel panic, a Bluetooth unit that no longer runs. The login user administers with `sudo`, root login is refused, the root `authorized_keys` no longer comes back at boot, and from the LAN no TCP port answers. **Checked on image 26111303 (2026-11-14):** Wi-Fi off for 3 min with SSH, the tailnet and the internet over `eth0`, Wi-Fi back by itself; the watchdog (`qcom_wdt`, effective timeout 20 s) reset a phone whose PID 1 was frozen, about 15 to 20 s later, back on the same image; one boot with sshd held off by a self-removing fault: `hanoip-health` rebooted at 601 s and the next boot was marked good. A 24 h run: the owner reports more than 24 h in service with the dashboard working (2026-11-12 to 2026-11-13); `scripts/check-uptime` checks the next one. **Not checked yet:** `boot_a` with the new U-Boot (still the previous one; backups verified), the disk mounted by itself (at boot or when it arrives) | 2026-11-12 | [`DURANIUM.md`](DURANIUM.md), sections "Where it stands" and "Update 26111103 and the slot b boot"; `scripts/test-duranium-boot`, `scripts/test-duranium-image`, `scripts/test-dashboard` |
| Status dashboard (tailnet only) | `hanoip-dashboard` (Python 3 stdlib, no root) serves the page and `/api/status` on the Tailscale address, port 8080, with the `/status` text, system, boot slot and its success mark, Wi-Fi, Tailscale, services (the NAS and Samba fields were removed on 2026-12-18), watchdog and versions; a null field is unavailable, never a guess. The page (rings, bars and charts, polling every second while visible) and the live figures read on every request are in `pkgrel 54`, on the phone since image `26111201`: answers through the tailnet in 0.25 to 0.4 s with the figures changing each second; the page was looked at only in a headless browser. Verified from the tailnet; refused on USB; no answer on the LAN; slot b reported as `b` | 2026-11-12 | [`HOMELAB.md`](HOMELAB.md#status-dashboard); `scripts/test-dashboard`, `scripts/test-dashboard-page` |
| edgegauge beside the dashboard (tailnet only) | image `26122501` (device `pkgrel 98`): the page and `/api/v1/status` on port 8470 of the tailnet addresses only, every figure read, the phone's plugin without a failure, 6 MB of memory. The 7 days of comparison with the dashboard started on 2026-12-25 and are not over | 2026-12-25 | DURANIUM, "edgegauge in the image"; `scripts/compare-edgegauge --report`; `scripts/test-edgegauge-package`, `scripts/test-edgegauge-plugin` |
| Mainline kernel | the goal again (section 5). Linux 7.3 (our tree, `kernel/mainline`, with the hardware watchdog on) boots RAM-only through our U-Boot to our test initramfs: USB network and serial, 8 CPUs with cpufreq, battery read in hold on the cable, UFS read-only with reads matching the backup, and an unfed `qcom_wdt` resets the phone back to the server by itself. A root in super's free region (Alpine edge + pmOS repo, OpenRC) boots by itself to Wi-Fi through the modem, Tailscale (SSH over the tailnet in 133 s), nftables, chrony and a 75-80 % charge limit, with every other disk read-only; U-Boot in `boot_a` reads the kernel from UFS and boots that root with no PC (from slot a itself, SSH in 113 s; slot a then marks itself successful, so both slots work; slot b, the server, is active again), and a boot that stalls reboots by itself after 5 minutes; the server's own services are still missing (issue #6) | 2026-11-08 | [`MAINLINE.md`](MAINLINE.md), sections 7 to 7d |
| Boot with no U-Boot | both slots, image `26122102` (issue #6): the ABL starts Duranium itself. Updates, switching slots with no cable, the fallback of a version that stops booting (3 tries, 641 s), abrupt resets, the rescue by cable, the hub with Ethernet and AdGuard Home, and a start after `poweroff` were tested, and the fallback in both directions | 2026-12-21 | `docs/MAINLINE.md` 7i; `scripts/test-slot`, `scripts/test-slot-install`, `scripts/test-abl-direct` |
| Hub swapped for a PC cable | After a boot with the hub, the PC gets an address and reaches the phone with no manual step, image `26122105`; swaps of 3 s and 15 s | 2026-12-21 | done by hand; `scripts/test-duranium-boot`; PITFALLS |

## 1. Device
| Item | Value |
|---|---|
| Model | Moto G60, codename `hanoip`, XT2135-1 (LATAM, `retbr`) |
| SoC | SM7150 (`qcom,sdmmagpie`, soc_id 365, msm-id `0x16d`). `ro.board.platform=sm6150` is only Motorola's platform name |
| RAM / storage | 4 GB LPDDR4x, 128 GB UFS (Samsung) |
| Bootloader | MBM-3.0, UEFI (`fastboot getvar kernel: uefi`), unlocked (`flashing_unlocked`), verity disabled |
| Partitions | A/B (`boot_a/b`, `vendor_boot_a/b`, `dtbo_a/b`, `vbmeta_a/b`). There is no dedicated `recovery` partition; the recovery lives in the ramdisk. Since 2026-10-23 `adb reboot recovery` enters a LineageOS recovery |
| Android | Originally 12, kernel 4.14.357 (`openela-Cybertron-v18-ksu`, from cool585), KernelSU, root adb through `su`. The installed system turned out to be LineageOS 22.1 (Android 15) with the same kernel |
| Stock boot image | Android header **v3** (kernel ~42 MB, ramdisk ~19.7 MB); cmdline and offsets (`0x8000`/`0x1000000`) come from `vendor_boot` |
| Panel | `tm_ili7807s_fhd_vid`, 1080×2460 |
| Stock serial console | `ttyMSM0`, GPIO44 (TX) / GPIO45 (RX), function `qup12`, 1.8 V, 115200 8N1 (no access to the hardware) |


## 2. Collected material and where it is
- Partition backups (outside the repository, with `SHA256SUMS`): `$HANOIP_BACKUP_DIR/` with `boot_{a,b}`, `vendor_boot_{a,b}`, `dtbo_{a,b}`, `vbmeta_{a,b}`, `persist`, `modemst1/2`, `fsg_{a,b}`, `misc`, `abl_{a,b}`.
- Device data (without identifiers): `docs/device-info/` with `fastboot-getvar.txt`, `android-runtime.txt`, `kernel-android.config`, `running.dtb`, `running.dts`, `SUMMARY.md`.
- Project DTS: `kernel/dts/sm7150-motorola-hanoip.dts`.
- Device package draft (live copy outside the repo): `$PMAPORTS_DIR/device/testing/device-motorola-hanoip/`, with a versioned copy in `pmaports/` of this repo.


## 3. Sources used
- Guide: https://wiki.nura.eco/wiki/SM7150_Mainlining
- Kernel: `sm7150-mainline/linux` (GitHub). Tested: fuyuki's fork, branch `next` (6.6-rc1), tag `v6.13.4` and tag `v7.1_rc3` (the one pmOS packages today).
- pmaports: snapshot of the `sm7150-mainline/pmaports` mirror, later updated to the official `main` of 2026-10-13.
- U-Boot: `sm7150-mainline/u-boot`, branch `sdm845-based` (`qcom_defconfig`), later `tauchgang`. Since 2026-12-20
  (issue #36) the build starts from upstream U-Boot (`v2026.01`, then `v2026.10`: `MAINLINE.md` 7g, booted
  from RAM on 2026-12-21) and takes the fork's SM7150 work as patches
  (`MAINLINE.md`, section 7f). That image booted Duranium on the phone from RAM on 2026-12-20 (`fastboot boot`, nothing
  flashed). `boot_b` has held the `v2026.10` build since 2026-12-21 (`MAINLINE.md` 7h); `boot_a` holds the fork build.
- Hardware reference: cool585's repository (`android_kernel_motorola_sm6150`, branch `v18`), used to understand the hanoip overlays and as the downstream kernel.
- Wi-Fi firmware package for later: `sm7150-mainline/firmware-qcom-sm7150-ath10k`.


## 4. Downstream path (works)

- **Kernel:** cool585's 4.14 tree (commit `b92cb6cd`) built with clang/lld, packaged as `pmaports/device/downstream/linux-motorola-hanoip` (installs `Image.gz` and the base DTB `qcom/sdmmagpie-hanoi-base.dtb`).
- **Image layout:** `boot.img` header v3 with only the kernel; the pmOS initramfs (LZ4 legacy), cmdline and DTB go in `vendor_boot`; the stock `dtbo` applies the board overlay.
- **Patch needed:** `kernel/downstream-patches/0001-...`, so the loop device re-reads the partition table after `LOOP_SET_BLOCK_SIZE` (UFS has 4096-byte sectors).
- **Rootfs:** a GPT image with 4096-byte sectors on `userdata`, written through the Lineage recovery because Motorola's fastboot refuses `userdata`.
- **Firewall:** nftables with all set backends built in.
- **Boot test sequence:** stock kernel + own initramfs (first signs of life), then the pmOS initramfs, then `fastboot boot` of the full image, then flashing `boot_b`/`vendor_boot_b`/`userdata`. Details and pitfalls in `NOTES.md`.
- **Wi-Fi:** see `userspace/modem/README.md`.


## 5. Kernel plan (2026-11-07)

*Carried out: Duranium on mainline 7.3 has been the server since 2026-11-11 and v1.0.0 (2026-11-14) is that system; the text below is the plan as written.*

Mainline is the goal again: first make it boot on this phone, then make it the server. Until then the downstream 4.14
server keeps running on slot `b`, frozen as release v0.2.2.

- **Start from what boots.** Linux 7.3 from kernel.org (the release tarball, checked against `sha256sums.asc`) plus the patches in `kernel/mainline/patches` runs
  on this phone RAM-only: the ABL `fastboot boot`s our U-Boot, which `fastboot boot`s the kernel with the DTB built
  into U-Boot (`MAINLINE.md`, section 7).
- **RAM-only until approved.** Every test is a `fastboot boot`; a test initramfs locks every disk read-only and never mounts
  `userdata`, which holds the server. Nothing is flashed until the user approves it.
- **Then the server pieces**, each with its test: the charge limit (the PM6150 charger is not upstream yet), a hardware
  watchdog, Wi-Fi and the modem, the USB network, Tailscale and the firewall. Packaging can move to systemd.
- **Next: Nura's Duranium as the server** (immutable, A/B updates with rollback; decided by the user on 2026-11-08,
  in all of `userdata`, in place of the 4.14). Our U-Boot already has what it needs (EFI, `blkmap`), and its LUKS2
  unlocks by itself with a blank passphrase (`MAINLINE.md`, section 7e). In order, each with its test: a pmaports
  package of our 7.3 kernel; a mainline device package that boots through EFI; a firmware package built only
  locally (the vendor blobs are not ours to publish); systemd units for the modem start, the charge limit and the
  guard; a `duranium-build` image (console) set up without the on-screen first-boot wizard; U-Boot's EFI boot of
  `userdata` through `blkmap`. Slot b then holds our U-Boot and the Alpine root in super as the rescue system.
  Last, after a verified backup of the 4.14 root and a new confirmation from the user: `userdata` is written.
  The server's services move with it. The steps in detail: [`DURANIUM.md`](DURANIUM.md).
- The 2026-11-02 plan (our own hardened 4.14 kernel) is on hold; the 4.14 still gets fixes while it is the server.

## 6. Pending, 2026-11-29

Open items, from the USB 3 and NCM work of 2026-11-29. Each one says what it needs and who decides it.

- **USB 3 on the phone (issues #42, #41).** SuperSpeed does not link. The xHCI port stays in `Link=RxDetect`, and the phone
  negotiates 480 Mbit/s on a direct cable. The cause is open: cable, PHY state at link time, or reset order. Next: a cable
  known to carry SuperSpeed pins, or a USB 3 pendrive through the phone's cable, then read `pcs_status` at the attach.
  Needs: the cable and the phone on the notebook.
- **Patches 0197 to 0200 boot** since kernel pkgrel 1 (built 2026-11-29 from the 200-patch tree `81dacd70`), on the phone in
  every image since `26120503`; SuperSpeed still does not link (#42).
- **NCM stall (issue #2).** Not seen on Duranium with the timer patch: full speed, and 24 GB in 10 minutes with copies both ways at once (2026-12-21).
  7.3 without the patch, the 4.14 and the Alpine rescue root were not tested.
- **Hub 1 result (issue #41).** The notes do not record a result for hub 1. The USB 2 pendrive test on the hub port was
  dropped by the user. Needs: a new test only if the hub is tried again.
- **Debug kernel as default.** The ESP entry `hanoip-dbg3-test.conf` boots first, with the fallback `hanoip-dbg-test.conf`.
  The PHY dump only runs after a RAM boot of the server-DT U-Boot. A normal boot uses the installed U-Boot, whose production
  DT disables the PHY. Making the dump appear on normal boots means writing the server U-Boot to `boot_a` or `boot_b`. Needs
  the user's word.
- **Build tree hazard.** `scripts/build-mainline-kernel` runs `reset --hard base` in
  `$HANOIP_SRC_DIR/hanoip-mainline-7.3`, which is on branch `usb3-sm7150-tables` with 195 commits outside the series. Its tip
  is kept in `backup/usb3-sm7150-tables-before-wip-drop`. Do not run the script there. Needs: point `HANOIP_MAINLINE_DIR`
  at a clean tree, or decide what to do with that branch.
- **Patch 0075 (sunfish WIP) is kept.** It creates the PHY node and the Type-C mux link (`orientation-switch`). Removing it
  changes the validated tree and needs a test of the Type-C orientation. Needs: a decision.
- **`reboot-bootloader` hides errors.** `scripts/reboot-bootloader` runs its root command with `|| true`. On 2026-11-29 the
  Tailscale call timed out, and the script went on as if it had worked. Needs: a test that a failed command stops the script.
- **Cache files in git.** The device package's `__pycache__` shows as untracked, and one file of it was committed by mistake
  and removed before the push. Needs: an ignore rule.
- **Local branches out of date.** `feat/server-dtb` does not carry the beta renumbering, so merging it again conflicts on the
  series. The `beta` checked out in another worktree is behind `origin/beta`. Needs: each owner syncs their own.
- **Uncommitted work of another session.** About fourteen modified or untracked files in the working tree (NOTES, dashboard
  and status scripts). They are not from this change. Needs: their owner's commit.
