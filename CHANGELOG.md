# Changelog

All notable changes to this project are written here, newest first. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the versions follow
[Semantic Versioning](https://semver.org/). While the version was below 1.0 the project was not stable yet:
the interface (install and flash scripts, `.env` variables, device package) changed between releases.

Up to v0.1.14 the notes lived only in the message of each annotated tag; this file condenses them.
`git tag -n99 <tag>` shows the original text, including what was and was not tested.

## [Unreleased]

## [4.0.0] - 2026-12-25

AdGuard Home asks for a login, the home network can no longer reach the tailnet through the phone, and a second monitoring page, edgegauge,
runs beside the dashboard. Tested as image `26122501` (device package `pkgrel 98`, kernel `pkgrel 5`, unchanged). The version is a major one
because the update needs steps by hand: without them the AdGuard page does not open.

What changed for the user:
- **AdGuard Home has a login**, on the page and on the API. Any tailnet device could change the DNS of the whole house before.
- **The fixes of a security audit** of the whole repository: the firewall, the files that root reads, the reboots a neighbour could cause, the
  passwords and the files with the phone's identity. The list is under Security.
- **A second page, edgegauge**, on port 8470 of the tailnet, beside the dashboard on 8080. It is another project, private until its v0.1.0: an image
  built from this repository alone has no edgegauge and loses nothing else.

From v3.0.1:
1. Set `HANOIP_ADGUARD_PASSWORD` in `.env`.
2. Update as usual, `systemd-sysupdate` and then `scripts/slot-update` (`docs/HOMELAB.md`, "Updating the phone").
3. Run `scripts/adguard-install`. Until then the admin page does not open and the dashboard shows no AdGuard figures.
4. Run `scripts/hanoip-etc-opaque --fix` and reboot: old copies in `/etc` would hide the new units.

How it was tested: `scripts/check-repo` runs the tests of every script without the phone. On the phone, on 2026-12-24 and 25:
- four images installed, in both slots, 74 or 75 s from the reboot command to SSH. The first two showed faults that the third corrected;
- the image of this release after 84 minutes: `running`, nothing failed, the slot marked good, 82 % and not charging, DNS answering;
- from the home network only port 53 answers (22, 880, 3000, 8080 and 8470 do not), AdGuard's API answers 401 without the login, and both pages
  refuse a foreign host name;
- edgegauge beside the dashboard for the first 81 minutes, one sample a minute, both always answering. Every figure compared agrees but two: the
  dashboard shows more power (1.75 W, 1.25 W) and a higher lowest clock. The energy each one adds up by itself agrees (1.28 W and 1.35 W on
  average over 9 minutes), so the dashboard seems to measure its own answer. The clock was not explained.

Known issues:
- Not tried on the phone: a hung service or a silent gateway up to the new reboot limits, a flood of SSH connections, a connection from the home
  network to a tailnet device (the rule was read), the pages over the USB cable, and a charge past the limit.
- edgegauge answers 403 to the phone's short tailnet name, because the kernel's host name is another. The full `.ts.net` name and the address
  work. Fixed in edgegauge, not in this image.
- edgegauge does not replace the dashboard yet: the comparison runs until 2027-01-01.
- Filling the DNS cache after a boot takes about 2 minutes, 28 to 46 s before, while the query log still holds the load tests of 2026-12-17 and 18.
- The known issues of v3.0.1 still hold.

### Added

- The image can carry the edgegauge agent beside the dashboard, on port 8470, tailnet only: a package `edgegauge` whose
  files `scripts/edgegauge-source` builds from a checkout of its private repository (`docs/HOMELAB.md`). Without them the
  image is built without it. It runs on the phone since the image `26122501`.
- `scripts/compare-edgegauge` compares the dashboard's figures with edgegauge's for days and lists those with no
  counterpart.
- A plugin for the edgegauge monitoring agent reports the battery, the power, the boot slot and the watchdog, each with its
  state (`hanoip-edgegauge.rs`, `docs/HOMELAB.md`). The device package installs it as `/usr/lib/edgegauge/plugins.d/phone`.
  The day's time above the charge limit counts only while charging, so it needs an
  edgegauge that knows the sum's `while`.
- `hanoip-health` writes `yes` or `no` to `/run/hanoip-slot-good` after marking the boot slot, for readers without root.
- `scripts/hanoip-etc-opaque` also reports a copy of edgegauge's configuration that hides the image's.
- The firewall refuses edgegauge's port (8470) over the USB cable, as it does the dashboard's.
- `hanoip-ml-charge` notes in `/run/hanoip-ml-charge.over` since when the battery has been charging above the charge limit.

### Security

- Files that root reads on the phone are staged in a private folder, no longer under a fixed name in `/tmp` or `/var/tmp`, where a
  compromised local service could swap them (`slot-update`, `flash-boot-ssh`, `push-modules`, `mainline-make-root`, `backup-server`, `bench-fs-ufs`).
- `hanoip-slot-install` refuses images in a folder that another user can write to or swap.
- AdGuard Home's admin page and API ask for a login (`HANOIP_ADGUARD_PASSWORD` in `.env`). Any tailnet device could change the DNS of the
  whole house. **After the update, set the password and run `scripts/adguard-install`**: until then the admin page does not open, the dashboard shows no AdGuard figures and
  `hanoip-dns-guard` does not switch to plain DNS when the encrypted servers are blocked.
- `scripts/adguard-install` edits AdGuard's configuration as AdGuard's own user, no longer as root.
- The home LAN can no longer open connections into the tailnet through the phone: only replies pass. The AdGuard page and the
  dashboard are refused over the USB cable.
- A flood of DNS queries or SSH connections, or a silenced gateway, can no longer keep the phone rebooting: `hanoip-sentinel` reboots
  for a service once a day at most, `hanoip-watchdog` for the network three times.
- Files with the phone's identity or a password are readable by their owner only: the modem's EFS copies on the phone, `.env`, the
  partition backups and the device tree of `abl-read-handover`. `collect-device` copies to shared storage only with `DEST=`.
- `sh -x` no longer prints the phone's sudo password in any script.
- The builds stop at a source whose hash is not the one in this repository (`build-image`, `build-kernel`, `build-mainline-kernel`).
- `push-firmware` takes only plain file names from the collection, and works from any folder.
- `check-repo` also finds private addresses, tokens and the values of `.env`, in the index and in commits not pushed yet, and no longer prints
  what it found. The addresses it missed are out of the docs and tests; the git history still has them.
- The dashboard answers only when opened by its address or a tailnet name, and bounds idle connections.
- The black box log is readable by root only, and a process name can no longer write a line in it.
- The DNS warm-up has a limit on memory and time.
- A message with a broken character can no longer stop the Telegram bot.
- `scripts/adguard-install` no longer copies the image's units to `/etc`, where they hid every later version, fixes included.
  **After the update, run `scripts/hanoip-etc-opaque --fix` and reboot**: it now finds those copies, scripts in `/etc/hanoip` included, and moves them away, and lists firewall files that no image carries.

## [3.0.1] - 2026-12-21

A PC plugged in where the hub was reaches the phone over USB again; in v3.0.0 it could see no phone until a reboot. Tested as image `26122105`
(device package `pkgrel 82`, kernel `pkgrel 5`, unchanged).

What changed for the user:
- **The hub can be swapped for a PC cable**, with no command and no reboot, after a boot with the hub too.
- Updating and restoring the phone copy at full speed, about 30 MiB/s over the cable, instead of 1 MB/s.

From v3.0.0: the usual update, `systemd-sysupdate` and then `scripts/slot-update` (`docs/HOMELAB.md`, "Updating the phone").

How it was tested: `scripts/check-repo` runs the tests of every script without the phone. On the phone, on 2026-12-21:
- the update installed from slot b into slot a over the cable and booted to `running`, SSH after 23 s;
- a boot with the hub, then the hub swapped for the notebook's cable by hand: ping and SSH over the cable, still there 30 s later. The PC came
  3 s after the hub left. On image `26122104`, which lacked the last fix, this same swap failed with the PC some 20 s later;
- the same scripts, run from memory on `26122104`, with a PC, then the hub, then the PC 15 s after the hub left: the network came back;
- 24 GB in two copies each way at once for 10 minutes, every hash right.

Known issues:
- When the old hub recovery had run to its end with a PC on the cable, the port did not work as a device again until a reboot (`dwc3: failed to
  enable ep0out`). The recovery no longer gets there in that case, but why the port stays stuck was not found: its steps, run one by one, did
  not cause it.
- With the hub taken off in the first minutes after a boot, `hanoip-dns-warm` shows as failed and the system as `degraded`: it is stopped with
  AdGuard Home. Nothing else is affected.
- The recovery of a hub that really died now starts 10 s later. It was tested without the phone only.
- The known issues of v3.0.0 still hold.

### Changed
- `slot-update`, `restore-server` and `bench-fs-ufs push`, which only talk to the running Duranium, copy at full speed instead of 1 MB/s. On its
  7.3 kernel, with the NCM timer fix, the USB network held 32 MiB/s to the phone and 40 MiB/s from it, and 10 minutes of two copies each
  way at once (24 GB): every hash right, 1198 of 1198 pings answered. The 4.14 server and the Alpine rescue root were not tested, so the
  scripts for them keep the limit. (#2)

### Fixed
- A PC plugged in after a boot with the hub reaches the phone over USB again. Such a boot leaves the network gadget off, and nothing started it when
  the hub left, so the PC saw no phone, and 20 s later `hanoip-usb-role watch` took it for a hub and went back to the host role. The watch now
  starts the gadget again, with the DHCP server that boot had skipped, and `hanoip-usb-gadget` no longer fails on a second run
  (configfs refuses to replace its link). It needs an image with device package `pkgrel 82`.
- `hanoip-usb-recover` no longer takes a hub that a person unplugged for a dead one. It went through all its steps and left the port in the host
  role with a PC on the cable. It now waits 10 s first, and stops when nothing, or a PC, is on the cable.

## [3.0.0] - 2026-12-21

The phone's own bootloader (the ABL) now starts the server itself: U-Boot is out of the boot path. It was tested as image `26122102`
(device package `pkgrel 79`, kernel `pkgrel 5`), in both slots. The major version changes because an update made the old way, with
`systemd-sysupdate` alone, no longer changes what the phone starts.

What changed for the user:
- **An update has two halves.** `systemd-sysupdate` writes the new `/usr`, then `scripts/slot-update` writes the kernel and the initramfs into the
  slot that is not running. Do not reboot between the two: until the second one runs, the phone has no fallback.
- **Going back a version** is the other slot, `hanoip-slot-install --switch` and a reboot, no longer an entry of systemd-boot.
- A version that stops booting is given up after three tries and the other slot starts by itself, with a Telegram message.
- The phone changes slots without the cable, which `qbootctl -s` could not do here.
- A boot is about 16 s faster: systemd counts 11.4 s instead of 27.4 s, with no hub plugged.
- The dashboard shows the slot and whether the boot was direct.

From v2.0.0: install an image with device package `pkgrel 79` with `systemd-sysupdate` and boot it through U-Boot as before, then run `scripts/slot-update`,
reboot, and run it once more from the new slot. Keep the U-Boot image on the PC: it is the rescue.

How it was tested: `scripts/check-repo` runs the tests of every script without the phone. On the phone, on 2026-12-21:
- each slot written from the other one and booted, over the USB cable and over the tailnet;
- a slot broken on purpose, so that it does not find its `/usr`: three resets, then the other slot by itself, SSH after 641 and 640 s, in
  both directions;
- the slot switch compared byte by byte with what `fastboot set_active` writes, then used live;
- three resets with `sysrq b` while writing, one with the power button held, and a `poweroff`: all came back to `running`;
- the hub: Ethernet at 1 Gbit/s, 1000 of 1000 queries answered by AdGuard Home, 400 MB each way;
- the rescue with the cable: `fastboot boot` of the U-Boot image started Duranium, and a version patched by hand started the Alpine root in `super`.

Known issues:
- Not tested: a power cut while a partition table is being written (it happens at every good boot and at every slot switch; both copies have a
  checksum and the backup is written first), and a start with the button from fully off with no power on the cable.
- With power on the cable, `poweroff` turns the phone off and on again.
- A version that does not find its `/usr` keeps the server down for about 11 minutes before the other slot starts.
- No script builds the U-Boot image that goes straight to the Alpine rescue root.
- The known issues of v2.0.0 that are not about U-Boot in the boot partitions still hold.

### Added
- `hanoip-slot-install` and `scripts/slot-update` install a direct boot (no U-Boot) in the slot that is not running: hashes, slot
  and `/usr` checked first, every partition read back, and only then the new slot made active, with three tries. The running
  slot is never written and stays as the fallback. `hanoip-slot-install --switch` goes back a version. (#6)
- `hanoip-slot switch` makes the other slot active from the running phone, as `fastboot set_active` does. `qbootctl -s` cannot: it
  expects both slots in one partition table and this phone has each in its own UFS LUN. (#6)
- `hanoip-health` tells the owner on Telegram, once, when the ABL gave up on the installed slot and started the other one. (#6)
- The dashboard shows how the phone booted (direct or U-Boot), and the slot on a direct boot too. (#6)
- `scripts/abl-direct-images` builds `boot`, `vendor_boot` and `dtbo` images that let the phone's own bootloader (ABL) start
  Duranium with no U-Boot (#6). On the phone, from slot a:
  6 boots to a `running` system, about 16 s faster than through U-Boot; a kernel hung on purpose came back by
  itself, and a slot that never boots fell back to slot b. Updates and the hub were tried after that. With it come
  `scripts/abl-wrap-image`, `scripts/abl-read-handover` (what the ABL handed over) and `scripts/test-abl-direct`.

### Changed
- Updating takes a second step: after `systemd-sysupdate`, `scripts/slot-update` writes the slot that is not running
  (`docs/HOMELAB.md`, "Updating the phone"). U-Boot is no longer in the boot partitions of the author's phone; it stays in the repository as
  the source of the device tree and as the rescue from the PC. (#6)
- The kernel has `CONFIG_SCSI_UFS_BSG`, so the UFS boot LUN, which goes with the active slot, can be changed from the running phone
  (`linux-motorola-hanoip-mainline` `pkgrel 5`). (#6)
- `hanoip-health` gives the running slot its three tries back (`hanoip-slot good`) instead of marking it successful while the other
  slot can take over. The ABL starts a successful slot for ever: on 2026-12-21 one that no longer found its `/usr` restarted for
  9 minutes, until it was stopped by hand. (#6)

## [2.0.0] - 2026-12-21

U-Boot is now built from upstream U-Boot, DNS answers faster under load, and the phone stays up with no hub on the
cable. It was tested as image `26122004` (device package `pkgrel 77`, kernel `pkgrel 4`), started by U-Boot `v2026.10`
from `boot_b`. The major version changes because Samba, Syncthing and the NAS disk are gone, not because of a new base.

What changed for the user:
- **Removed: Samba, Syncthing and the NAS disk mounts.** Clients of the share have no server to reach after this update.
  Nothing migrates, and the data stays on the disk.
- U-Boot is upstream `v2026.10` plus 12 patches of this repository, no longer a build of the `sm7150-mainline` fork.
- Off the hub, Wi-Fi connects by itself and the phone no longer reboots every 5 minutes.
- Ethernet comes back by itself when the hub drops the USB host role.
- AdGuard answers cached names faster: at 1000 queries/s the p99 went from 14.4 to about 4 ms, and with every CPU busy
  from 37 to between 6.6 and 9.1 ms.
- UFS clock scaling is off, because it was blocked during a disk stall, and the sentinel sends the kernel log to
  Telegram when the disk stalls.
- The flash wear is shown in words on the dashboard, and a Telegram message tells when it gets worse.
- The body temperature reads the case thermistor, not the PMIC die.
- The kernel ticks at 250 Hz with lazy preemption, and zram uses lz4.

A new image does not bring everything: the AdGuard settings are set by running `scripts/adguard-install`, and the body
temperature needs the new U-Boot in the boot partition, since the device tree is inside it.

How it was tested: every change in the image, the kernel and U-Boot has its `scripts/test-*` (run by
`scripts/check-repo`, without the phone). On the phone: image `26122004` boots with no failed unit and its slot is marked
good; off the hub it stayed up for 12 minutes, over Wi-Fi and the tailnet; the hub was then plugged and unplugged in the
same boot, and Ethernet, AdGuard and Wi-Fi took turns by themselves. U-Boot `v2026.10` was started from RAM first, then
written to `boot_b`, and booted normally from there. The DNS, scheduler, zram and filesystem figures were measured on
the phone.

Known issues:
- Not tested on the phone, only without it:
  - U-Boot `v2026.10` with the hub plugged at boot, or starting the Alpine rescue root, and the device tree's server variant
    with the thermistor fix;
  - the recovery of a hub that dies (`HC died`) with `hanoip-usb-recover`;
  - a wear message really sent, and `hanoip-bot --alert` when Telegram fails;
  - `n/a` network rates with no default route;
  - the sentinel with a hung AdGuard since the fix of #61. When nothing listens on AdGuard's port it leaves it to systemd;
  - `restore-server` without the Samba and Syncthing steps, `scripts/build-mainline-kernel` with `-mtune` (the phone's kernel comes
    from the package build), and the last fix of `bench-fs-ufs crash` (results synced before the reset).
- `boot_a` keeps the previous U-Boot, where the body temperature is still the PMIC die.
- Why the hub drops the host role under a heavy transfer is not known (#56). Two real drops were recovered with the
  script run by hand; on an image, only a drop made by hand.
- No real disk stall has been seen with the new report, and the 14 days of watching for one with clock scaling off,
  which started on 2026-12-15, are not over (#52). pstore still keeps nothing across a reset.
- Not measured: the kernel with and without `-mtune`, a 100 Hz tick, zram under memory pressure, and what the wake-up
  limit on the big cores costs in heat and battery.
- USB 3 SuperSpeed still does not link (#42), and the NCM stall fix of v1.1.0 is still not proven (#2).
- The images were built with workarounds for Alpine edge that are not in the scripts (`docs/DURANIUM.md`, image
  `26121502`).
- The U-Boot build checks the pinned commit and tree of the tag, not its signature, which was checked by hand.

### Added
- `hanoip-flash-guard` tells the owner on Telegram, once a day at most, when the phone's UFS is more worn than what was
  last told: life used (steps of 10 %) or spare blocks (warning at 80 % used, critical at 90 %). Tested without the
  phone by `scripts/test-flash-guard`. On the phone since image `26122001` (`device-motorola-hanoip` `pkgrel 74`): the
  timer runs and one check ended without error; no message was due yet, so none was sent. (#58)
- `scripts/bench-fs-ufs` compares filesystems and mount options on the phone's UFS by measurement (#33): fio 4K random
  and sequential writes (direct, and with `fsync` after every write), 4K random reads, 2000 small files with `fsync`
  and 3000 SQLite commits. Each arm (`ext4`, `f2fs`, or `ext4:lazytime,discard` for mount options) is a fresh
  filesystem on a loop device over a file in the root, so no partition and not `userdata` is written; the arm order
  rotates each round. `BENCH_AGE="50 80 90"` also fills each filesystem to those levels, deletes 40 % of its files,
  refills it and overwrites 25 % of its blocks before measuring. `bench-fs-ufs crash ARM TRIALS` writes durable records
  (file and directory `fsync`), resets the phone with `sysrq b`, and after the boot counts the records it had promised
  that are missing or damaged, the mount time and the `fsck` result; it takes the server down for about two minutes
  per trial. It needs a static aarch64 `fio` (`HANOIP_FIO_BIN` in `.env`) and sends files at 1 MB/s. `DRY_RUN=1`
  prints the plan. Tested without the phone by `scripts/test-bench-fs-ufs` (a fake disk and a fake command runner),
  and run on the phone. An arm can also carry a `mkfs` feature and an I/O scheduler
  (`fs[+feature][:mount,options][@scheduler]`, such as `ext4+fast_commit` or `f2fs@none`); the disk's scheduler is put
  back after the arm and on any exit. The sequential write job is four times the size of the others. `BENCH_DNS=1`
  measures instead the DNS latency of a second AdGuard Home (localhost only) whose data is on the filesystem under
  test, with the disk idle and under writes.

### Changed
- `scripts/build-mainline-uboot` builds U-Boot from upstream U-Boot (the signed tag `v2026.10`, the latest stable release,
  commit and tree pinned) plus a series of 12 patches in `kernel/mainline/uboot/base`, instead of the
  `sm7150-mainline/u-boot` fork (`v2026.01-rc3` plus its changes) with two board diffs. The fork's SM7150 device tree,
  `blkmap` hex fix and text offset are patches 0001-0003; the board work is split by topic. The change of base left the
  embedded device tree and the default environment's variables as they were in the fork build; the SMBIOS vendor reads
  `U-Boot`, not `U-Boot Tauchgang`. `QCOM_UFS` is `UFS_QCOM` in `server.config`. Tested without the phone
  (`scripts/test-mainline-uboot`), and booted Duranium on the phone from RAM (`fastboot boot`): ABL slot, watchdog and
  health mark as before. In `boot_b` since 2026-12-21, with the thermistor fix of #60, and booted from there; `boot_a`
  keeps the previous build. (#36)
- zram swap uses lz4 instead of zstd: 3 to 4 times faster on the phone for about 21 % less compression (#32).
  On the phone since image `26122003` (`device-motorola-hanoip` `pkgrel 76`).
- The mainline kernel and the C tools of the device package are built with `-mtune=cortex-a76.cortex-a55`; the
  instruction set does not change. In userspace zstd the gain measured was 0 to 3 %; the kernel was not measured.
  On the phone since image `26122003` (kernel `pkgrel 4`). (#38)
- The dashboard shows the flash wear in words (such as "30 a 40 % usada" and "normal") instead of the raw numbers.
  Tested by `scripts/test-dashboard-page`, and seen working by the owner on image `26122001`. (#58)
- `hanoip-bot --alert` exits 1 when Telegram did not take the message, so `hanoip-flash-guard` can send it again. Tested
  without the phone (`scripts/test-bot`).
- The Ethernet of the hub uses `fq_codel` instead of `pfifo_fast` (#55). The kernel had no `fq_codel`: it is built in
  now and is the default queue. During a heavy transfer from the phone the DNS answers waited behind it in a
  1000-packet queue and some were dropped (2819 of 4000 once, on 2026-12-17, with the hub dropping at the same time).
  Kernel `pkgrel 3`, in image `26121801`. Tested by `scripts/test-mainline-kernel-package`, and on the phone, switching
  the queue at run time during a 4 GB upload from the phone with 200 queries/s from a LAN PC (3 runs each):
  p50 / p99 5.0 / 11.5 ms with `pfifo_fast`, 3.3 / 5.2 ms with `fq_codel`. No packet was lost in those six runs, so the
  loss of 2026-12-17 is not shown to come from the queue.
- DNS under load keeps its latency: with every CPU busy at 1000 queries/s the p99 is 6.6 ms instead of 37 ms (#55).
  The USB (xHCI) interrupt landed on a little core, behind the busy tasks. `hanoip-usb-role watch` now keeps it on
  CPU 6, a big core, looking it up by name on every look (the hub dropping and coming back registers it again), and
  limits the wake-up latency of the big cores 6 and 7 to 100 us: without the limit the pinned interrupt waited for
  the core to wake and the median at 50 queries/s went from 3.2 to 4.2 ms (3.1 with it). Device package `pkgrel 72`.
  Tested by `scripts/test-duranium-boot`, and on the phone (first with the script run from `/run`, now in image `26121801`):
  medians of 3 runs of 20 s, cached names from a LAN PC, the phone cooled below 47 °C between runs. Idle at 50/s:
  p99 4.1 ms (4.8 before). The little cores still sleep deep; the cost of the limit on the big cores in heat and
  battery was not measured (the phone is on power, the charge limit holds it at 75-80 %).
- AdGuard answers cached names with a p99 of 4.7 ms instead of 14.4 ms at 1000 queries/s (#55). The query log was
  written in one go every 1000 entries and the other queries waited for it: `size_memory` is now 100 (p99 14.9, 7.0,
  4.8 ms at 1000, 300, 100; 4.2 with the log off; 29 at 3000), the same bytes reach the flash (about 300 per query).
  The log's `interval` is 7d instead of 90d: it only renames its file when the interval ends and keeps the old one, so
  90d meant up to 180 days and 400 MB on the flash. `cache_optimistic_max_age` is 48 h (`2d`, as AdGuard writes it
  back), so a name used once a day answers from the cache. Set by `scripts/adguard-install` (the YAML step), tested by
  `scripts/test-adguard`, and measured on the phone from a LAN PC (medians of 3 runs of 20 s, load of cached names).
- The kernel ticks at a server rate (#51): `HZ=250` instead of the phone's 1000, and lazy preemption
  (`PREEMPT_LAZY`) instead of full; `PREEMPT_DYNAMIC` lets `preempt=full` on the command line bring the old model
  back without a rebuild. On 7.3 arm64 offers no `PREEMPT_VOLUNTARY`. Kernel `pkgrel 3`, in image `26121801`. Tested by
  `scripts/test-mainline-kernel-package`, and measured on the phone against HZ 1000: `stress-ng --cpu 8` 1300 to 1305
  bogo ops/s (no change), context switches 696 k/s against 660 k/s (about 5 % more), idle timer interrupts 6 to 48
  per second per CPU against 37 to 86. `preempt=lazy` and `preempt=full` (switched at run time) are equal within
  noise. With all 8 CPUs saturated the DNS p99 rose from 6.6 to 9.1 ms, inside the noise of that case; idle and light
  load did not change. HZ 100 was not measured (#51).

### Fixed
- The body temperature reads the case thermistor again instead of falling back to the PMIC die: `quiet_therm` was
  described on a PM6150 input with nothing wired, and now uses PM6150L channel 0x55, as the stock device tree does. It
  is the same thermistor as the ROM temperature, so the two show the same value. The fix is in U-Boot's device tree.
  Tested without the phone (`scripts/test-server-dtb`), then on it from RAM and from `boot_b`. (#60)
- Wi-Fi comes up again off the hub: from image `26122001` systemd named the interface `wld0` (naming scheme v261, after
  the device tree alias `wifi0`), and no NetworkManager profile matched it. `10-hanoip-wlan.link` keeps it `wlan0`.
  Tested without the phone (`scripts/test-ethernet-wifi`) and on it, off the hub (image `26122004`,
  `device-motorola-hanoip` `pkgrel 77`): Wi-Fi connects at boot and SSH answers over the tailnet. (#59)
- The phone no longer reboots every 5 minutes off the hub: `hanoip-sentinel` took AdGuard Home, which the cable unit
  stops on purpose while `eth0` lacks the LAN address, for a hung one. Nothing on its port counts as stopped; a query
  taken and never answered still leads to the restart and the reboot. Tested without the phone (`scripts/test-sentinel`)
  and on it, off the hub (image `26122004`): 12 minutes up with no restart asked. (#61)
- `hanoip-status` shows `n/a` for the network rates when there is no default route, instead of `0 kbit/s`. Tested
  without the phone by `scripts/test-status`. In the image since `26122002` (`device-motorola-hanoip` `pkgrel 75`), where
  only the rates with a route were seen. (#46)
- Ethernet comes back by itself when the hub loses the USB host role (#54). On 2026-12-17 a power dip on the hub (a fan
  switched on) dropped the host role while the hub stayed on the cable, and Ethernet, the tailnet and AdGuard stayed
  gone until a replug. `hanoip-usb-role watch` now reconnects the Type-C port when no PC takes the gadget within
  20 s (at most 3 times an hour), and `hanoip-usb-recover` sees a hub of any make (it looked for the old hub's id).
  Device package `pkgrel 71`. Tested by `scripts/test-duranium-boot` and on the phone, with the new script run from
  `/run`: the host role dropped by hand came back after 29 s, with `eth0` at 480 Mbit/s, and two real drops of the
  hub during a heavy transfer from the phone came back after about 50 s each, with no replug. On image
  `26121801` the role dropped by hand came back too, in 31 s; a real drop was not seen there yet. Why the hub drops
  under a heavy transfer is still open (#56).
- The kernel log of a stuck disk now reaches Telegram (#53). After each of its two reports (30 s stuck, and just
  before it crashes the kernel), `hanoip-sentinel` asks the kernel for the blocked tasks' stacks (sysrq `w`) and
  sends the kernel log, read from memory (`/dev/kmsg`), as a file (`hanoip-kernel-stuck-*.txt`,
  `hanoip-kernel-crash-*.txt`). On 2026-12-15 the crash left nothing behind: not in the journal, the black box or
  pstore. Device package `pkgrel 70`. Tested by `scripts/test-sentinel`, and on the phone: the log was read from
  `/dev/kmsg` (729 lines, 0.03 s), and a simulated stall on the phone (a write that never finishes, sysrq `c`
  dropped) sent both reports and both files, the final one 1 s before the crash would come. The read stops after 3 s
  and keeps the newest 4 MB: the kernel's 128 KB ring took 3 MB of messages during six reads on the phone, and an
  endless log no longer ends in a timeout with nothing sent. Not yet seen during a real stall.
- UFS clock scaling is off (`90-hanoip-ufs.rules`, device package `pkgrel 69`). On 2026-12-07 every write stalled
  before reaching the disk while the UFS clock-scaling worker was blocked, until `hanoip-sentinel` crashed the kernel
  after 90 s. The sentinel's storage report now also says whether the UFS clock scales (`ufs_clkscale=`). Built and
  tested without the phone (`scripts/test-sentinel`) (#52). On the phone since 2026-12-15 in image `26121502`
  (device `pkgrel 70`): `clkscale_enable` reads 0 and the UFS clocks run at their top rate.
- `hanoip-usb-recover` recovers only the USB hub under the Type-C port, which carries the Ethernet (#28). It no longer
  stops or unmounts anything, and it waits for the hub alone. Tested without the phone (`scripts/test-duranium-boot`);
  whether it brings a dead hub back is not proven on the phone.

### Removed
- Samba, Syncthing and the NAS disk mounts. The services, their firewall rule, the mount units, the `hdshare` and `syncthing`
  users, the dashboard's NAS and Samba fields and the restore steps for them are gone from the device package and the scripts.
  Device package `pkgrel 73`. The disk and its data were not touched. In the image since `26122001`. (#19, #27)

## [1.1.0] - 2026-12-06

The server keeps itself up. A hang of the disk or of AdGuard, sshd or tailscaled now brings the phone back by itself,
leaves a record of what happened, and tells Telegram. This is image `26120506` (device package `pkgrel 68`, kernel
`pkgrel 2`), running on the phone.

What changed for the user:
- `hanoip-sentinel` restarts AdGuard, sshd or tailscaled when they stop answering, reboots when AdGuard or sshd stay
  down, and crashes the kernel to reboot when the disk stops completing writes (90 s), sending the storage's state to
  Telegram first. A hung task (240 s) panics, and a panic reboots in 10 s. Two hangs on 2026-12-05 and 2026-12-06 had
  left the phone frozen until someone pressed the button.
- `hanoip-blackbox` writes memory, pressure and blocked tasks to disk every 30 s; the kernel's hang detectors are on;
  the journal syncs every 30 s; `hanoip-watchdog` runs under systemd again.
- AdGuard Home on the LAN, set up by `scripts/adguard-install`, with DNS-over-TLS upstreams guarded and a warm cache.
- `scripts/hanoip-etc-opaque` finds `/etc` directories on the phone that hid what new images bring.
- Dashboard figures, the bot heartbeat, the charge cycle counter, the subnet route to the home LAN, and fixes for
  eth0's name, the NCM TX stall, the PATH of services and the chrony dispatcher.

How it was tested: every change has its `scripts/test-*` (run by `scripts/check-repo`, without the phone). On the
phone: image `26120506` boots with no failed unit; a deliberate kernel panic brought it back in 78 s; the sentinel's
checks and its Telegram report were run there; the blackbox and the detectors were seen working.

Known issues: why the disk stalled is still open (a UFS runtime PM experiment is running by hand; the governor and
scheduler study points at the UFS voltage vote); pstore keeps nothing across a reset (ramoops needs moving in U-Boot);
not tested on the phone: the server device tree and the U-Boot built with it (#41, #43), USB 3 SuperSpeed (#42),
`quiet_therm` (#44), the status page with the new figures; the getty mask never reaches the image (agetty runs fine).

### Added
- `hanoip-sentinel` (pkgrel 68) reports the storage's state when a write has been stuck for 30 s and again just before it crashes the kernel: requests in flight on the UFS disk, the loop and the root, the CX power level, the UFS clock and runtime PM state, its non-zero error counters, I/O pressure and the tasks blocked on I/O. The line goes to the kernel log and to Telegram over a connection made without the disk or DNS (token, TLS context and Telegram's address loaded beforehand), each read bounded by a timeout. The black box only keeps the last write that completed and pstore stays empty, so this is what records the stall itself. Checked by `scripts/test-sentinel` (fake sysfs tree with a read that never returns, fake Telegram), which fails on the previous script; on the phone the state read took 0.17 s and a test report reached Telegram. In image `26120506` it starts at boot (#17).
- `hanoip-sentinel` (pkgrel 67) keeps AdGuard Home, sshd and tailscaled answering and resets the phone when the disk stalls. Every 10 s it writes and fsyncs a file; when a write has not finished in 90 s it writes the reason to the kernel log, lists the blocked tasks and crashes the kernel (sysrq `w`, `c`), and `kernel.panic=10` reboots. It asks AdGuard for a name, reads sshd's banner and asks tailscaled's local API; three bad checks restart that service and tell Telegram, and AdGuard or sshd still down 3 minutes later reboot (tailscaled only gets restarts). On 2026-12-06 the disk stopped completing writes, AdGuard, tailscaled and sshd froze, and nothing reset the phone for 1.5 h (`docs/HOMELAB.md`). Checked by `scripts/test-sentinel` against fakes (a FIFO with no reader stands for the stalled disk), which fails without the script; its three checks answered on the phone. In image `26120505` it starts at boot. A deliberate panic (sysrq `w`, `c`, the sentinel's own path) brought the phone back by itself in 66 s (ping) and 78 s (SSH), with the panic in the journal; pstore stayed empty (#17).
- `hanoip-blackbox` (pkgrel 66) writes a line to `/var/log/hanoip/blackbox.log` every 30 s, synced at once, with free memory, zram, pressure (PSI), load, the tasks blocked on I/O and the largest processes, plus the kernel's warnings and worse, so a hang leaves evidence on disk (`docs/HOMELAB.md`, "Debugging a hang"). Checked by `scripts/test-blackbox` and on the phone (one sample, and an error written to `/dev/kmsg` was copied, an info one was not), then in image `26120504`: the unit runs at boot and writes a line every 30 s (#17).
- Port 53 (TCP and UDP) on the LAN interfaces `eth*` and `wlan*` for AdGuard Home, in its own firewall fragment (#25).
- `scripts/adguard-install` sets AdGuard Home up on the phone through `scripts/hanoip-sudo`: the cable unit's env file, the units, the NetworkManager profile, the YAML (cache and `ratelimit` 0) and the enables. Checked without the phone by `scripts/test-adguard`; run on the phone on 2026-12-05, and a reboot with the cable brought AdGuard back by itself (#25).
- The AdGuard units (`hanoip-adguard-cable.service`, `hanoip-adguard-admin.socket` and `.service`) ship in `device-motorola-hanoip` (pkgrel 63), moved to the mainline subpackage with `adguardhome` (#25).
- `kernel/mainline/dts/sm7150-motorola-hanoip-server.dts` and `scripts/build-server-dtb`: the server's device tree, built from U-Boot's chain at `clusteridle-venus` with the sound card, the audio codecs, the camera sensors and the NFC controller left out, the USB 3 PHY on (the hub ran at USB 2.0, about 300 Mbit/s at most) and the caches described, so `lstopo` and `lscpu` can print their sizes. Tested without the phone (`scripts/test-server-dtb`); not booted yet, the way to get it onto the phone is open (#41)
- The mainline QGauge reports `cycle_count` again, as the 4.14 gauge does: it restores the 8 cycle buckets from the SDAM at probe, counts a cycle per bucket from the charger's STATUS and ONLINE (and at shutdown), writes them back and reports their integer average (`kernel/mainline/patches/0196-power-supply-qcom_qg-report-the-charge-cycle-count.patch`). An empty or unreadable SDAM starts each bucket at 200: an estimate, not a measurement. Tested without the phone (`scripts/test-battery-cycles`); on the phone since kernel pkgrel 1 (`cycle_count` reads 116 on image `26120506`)
- Subnet route to the home LAN: the phone advertises the LAN to the tailnet, so the router's admin page opens from a phone on the cellular network. `52_hanoip-tailscale.nft` forwards from `tailscale0` and the replies from `eth*`, and `device-motorola-hanoip` (pkgrel 58) removes the hand-made `53_hanoip-tailscale-forward.nft` on install and upgrade. Checked by the owner on 2026-11-14 (`docs/HOMELAB.md`, "Reaching the home LAN from the tailnet"); `scripts/test-firewall` checks the rule without the phone.
- `scripts/hanoip-boot-log [0|-N]` prints the warnings and errors of one boot from the phone's persistent journal, through `scripts/hanoip-sudo`. It needs the phone, so the test suite does not run it.
- The Telegram bot writes its heartbeat to `/run/hanoip-bot/heartbeat` every 30 s, and the dashboard shows how old it is. Checked by `scripts/test-bot`, including the Rust unit test; on image `26120506` the heartbeat is 1 s old.
- `hanoip-boot-entries.timer` counts the boot entries on the ESP every 5 min into `/run/hanoip-boot-entries.json`, and the dashboard shows how many have no tries left (`boot.rollback`). Checked by `scripts/test-boot-entries`; on the phone it first ran on image `26120506` after the `/etc` fix below (`{"entries": 2, "bad": 0}`).
- The dashboard's `/api/status` gains the figures of the metrics contract: pressure, load, kernel taint, cooling and clock sync in `system`; failed units, AdGuard Home's counters (loopback), the bot's heartbeat and the boot rollback in `services` and `boot`; and the NIC errors and the day's energy, above-limit time and cycles, kept in `/var/lib/hanoip-dashboard`. Checked by `scripts/test-dashboard` with fixtures; on image `26120506` `/api/status` answers on the tailnet.
- The status page shows the new figures, each with its grade (ok, atenção, crítico). Checked by `scripts/test-dashboard-page`; not opened on the phone yet.
- `hanoip-dns-guard` (a timer, every minute) keeps AdGuard Home on its DNS-over-TLS upstreams (Cloudflare's malware-blocking resolver and Quad9, queried in parallel) and drops it to plain 1.1.1.2 and 9.9.9.9 when they stop answering while plain DNS works, as a provider blocking port 853 would; it goes back after five good minutes. Each switch is told on Telegram; an internet outage changes nothing. `hanoip-dns-warm` asks AdGuard again for the names of the last 7 days after each start, so its cache (memory only) is warm after a reboot; its queries come from 127.0.0.2, kept out of the query log and statistics. Both ship in `device-motorola-hanoip` (pkgrel 64) and are set up by `scripts/adguard-install` (new steps g and h, which also set AdGuard's fallback servers). Checked by `scripts/test-dns-guard` and `scripts/test-dns-warm` against fakes, and `scripts/test-adguard`; both run on the phone since 2026-12-05 (the guard every minute, the warm-up after each AdGuard start) (#50).

### Changed
- A task blocked for 240 s now panics the kernel, and a panic reboots 10 s later (`90-hanoip-sentinel.conf`: `kernel.hung_task_panic=1`, `hung_task_timeout_secs=240`, `kernel.panic=10`; pkgrel 67). Until now a hung task only warned at 120 s, so a stalled disk froze the phone for good; 240 s leaves room for a NAS disk spinning up. In image `26120505` (`sysctl` shows the three values) (#17).
- `hanoip-watchdog.service` reboots with `StartLimitAction=reboot-immediate`, not `reboot-force`, which still unmounts and syncs and never ends on a stalled disk. Checked by `scripts/test-watchdog`, which fails on the old unit (pkgrel 67, #17).
- The mainline kernel (`linux-motorola-hanoip-mainline` pkgrel 2) turns on the hang detectors: hung tasks (120 s), soft and hard lockups (the buddy detector) and workqueue stalls print a warning with a backtrace; only a hard lockup panics (a hung task panics too since `hanoip-sentinel`, see below). Only the config changes (the 200 patches are those of pkgrel 1, which runs on the phone). Checked by `scripts/test-mainline-kernel-package`, which failed before, by `olddefconfig` on the merged config, and in image `26120504` on the phone (`/proc/config.gz` has the detectors, `hung_task_timeout_secs` is 120) (#17).
- The journal syncs to disk every 30 s, not every 5 minutes, so a hang takes less of it (pkgrel 66, #17).
- AdGuard's upstream timeout is 3 s, not 10 s: with the encrypted pair blocked, each uncached lookup waited the full timeout before the plain fallback answered. `scripts/adguard-install` sets it (#50).
- Kernel patches 0196 to 0198 give the SM7150 USB 3 PHY its own tables (the seven writes the SDM845 ones lack), keep its SIGDET at the stock 0xba and keep the combo mode without DP. Built with `scripts/build-mainline-kernel` (198 patches); booted with kernel pkgrel 1 and later. Known issue: SuperSpeed still does not link (#42)

### Fixed
- Files a new image brings into some `/etc` directories never reached the phone: `/etc` is an overlay, and a directory first created on the phone (by `systemctl enable`, `scripts/adguard-install` or by hand) where the image had none is made opaque, so it hides that directory in every later image. `hanoip-boot-entries.timer` had never run behind an opaque `timers.target.wants`; eight directories were opaque. `scripts/hanoip-etc-opaque` lists them and what they hide, and `--fix` deletes the phone's copies equal to the image's, keeps what only the phone has and clears the mark (a reboot applies it). Checked by `scripts/test-etc-opaque`, which fails without the script; on the phone `--fix` and a reboot left no opaque directory, the timer enabled and running and every service up (2026-12-06, #17).
- A userspace hang or a lost network reboots the phone on Duranium again: `hanoip-watchdog` ran only under OpenRC, and PID 1's own watchdog notices only a hang of PID 1, so on 2026-12-05 the services hung and the phone stayed hung until someone pressed the button. `hanoip-watchdog.service` (pkgrel 66) runs the same script, which tells systemd it is alive (`WatchdogSec=2min`, two stalls reboot) and reboots when the gateway is silent for 5 minutes. Checked by `scripts/test-watchdog`, which failed before, and on the phone with transient units (the notes reach systemd, a silent script is killed), then in image `26120504`: active at boot with `WatchdogUSec=2min` . It did not catch the hang of 2026-12-06: it only pings the gateway, which still answered, so it kept telling systemd it was fine; `hanoip-sentinel` covers a stalled disk (#17).
- The USB-host NIC is `eth0` again on image 26120502: its newer base let udev rename it to `enu1u4`, so `hanoip-ethernet` did not come up and AdGuard stayed off on the LAN. The device package (pkgrel 65) ships `10-hanoip-usb-eth.link`. Checked by `scripts/test-ethernet-wifi`, which failed before; the same rule, placed by hand in `/etc/systemd/network` on the phone, brought the cable and AdGuard back (2026-12-05).
- The ROM and body temperatures are read from the PMIC thermistors again (`nvm-therm-adc`, `quiet_therm`): the ADC-TMs were off in the device tree. The server DTB and the production U-Boot enable them; on the phone `nvm-therm-adc` reads (26.9 °C on image `26120506`); known issue: `quiet_therm` does not convert on PM6150 yet (#44)
- The kernel package build failed in its cleanup with `rm: can't remove .../.git/objects/...`: the detached `git gc` that `git commit` and `git am` start in the source tree pruned objects while abuild removed the tree. `_git()` in the kernel APKBUILD now runs with `gc.auto=0` and `maintenance.auto=false`. Checked by `scripts/test-mainline-kernel-package`, which fails on the old helper; three kernel builds in a row finished with no cleanup error.
- The Duranium image failed to install `postmarketos-base-core` 80 (`failed to commit usr/sbin: Is a directory`). postmarketOS edge merged `/usr/sbin` into `/usr/bin` on 2026-09-11, and the base package ships that link. `scripts/duranium-image` now puts `usr/sbin -> bin` in the base image's `mkosi.skeleton`, which mkosi copies before the packages are installed. Checked by `scripts/test-duranium-image`, which fails on the old script; every image since runs on the phone.
- The NCM network stalled under sustained TX: `ncm_tx_timeout()` did not restart its flush timer when `ndo_start_xmit()` returned NETDEV_TX_BUSY, so the NTB waited for more packets. Kernel patch 0199 takes the upstream fix (78585f90), on the phone since kernel pkgrel 1; the cause is not proven on the phone (#2).
- The status dashboard showed "Wi-Fi caiu" while Wi-Fi was off on purpose and Ethernet carried the server, and its health score counted Wi-Fi as a failure. With Ethernet up the Wi-Fi pill is neutral ("Wi-Fi desligado (Ethernet)") and the health check counts it as ok; the Ethernet state (`network.ethernet.up` in `/api/status`) uses the rule of `hanoip-ethernet-wifi`. Checked without the phone (`scripts/test-dashboard`, `scripts/test-dashboard-page`); not opened on the phone
- The body temperature in `/status` and in the dashboard's `body_temp_c` is `quiet_therm` when it converts, else the PMIC die temperature (`pm6150-thermal`), which `hanoip-status -h` labels as such. The case thermistor does not convert on PM6150 yet (#44)
- Services find `ip`, `modprobe` and `swapon` again: systemd 262 starts them with `PATH=/usr/local/bin:/usr/bin`, so on an image built on 2026-11-25 `hanoip-modem` (Wi-Fi), `hanoip-usb-gadget` and zram failed at boot. `90-hanoip-path.conf` sets `DefaultEnvironment` with the sbin directories (`pkgrel` 61). Tested by `scripts/test-device-mainline-subpackage`; on the phone, image 26112401 booted with the three units failed, and started once the PATH was set by hand.
- `hanoip-usb-gadget` can be restarted: it linked the NCM function with `ln -sf`, which put the link inside the function directory the second time and failed, so after a hub on the cable the PC never got `usb0` back until the next boot (#41)
- `scripts/build-mainline-uboot` builds again with OpenSSL 4 (the host tools no longer use libcrypto, the target image is not affected), and `HANOIP_UBOOT_DT=<name>` builds a U-Boot with another device tree, such as the server's, into its own object directory and `out/u-boot-hanoip-dt-<name>.img`, never the production image (#41)
- The Bridgesil hub's Ethernet (WCH `1a86:e398`) gets an address: `eth0` keeps the chip's own MAC (NetworkManager's random one made it drop every reply, so DHCP failed) and `arp_ignore=1` stops `wlan0` from answering the ARP probe for `eth0`'s address (NetworkManager read it as a conflict, `eth0` got no route and Wi-Fi stayed on). Tested without the phone (`scripts/test-ethernet-wifi`); both settings were also tried by hand on the phone, the package is on the phone since image `26112401`; the hub itself was not plugged in since (#41)
- `tailscaled` starts after `nftables.service` (a systemd drop-in in `device-motorola-hanoip`): a reload of nftables wipes the `ts-forward` chains Tailscale adds, and the subnet route stopped working until `tailscaled` was restarted. `scripts/test-firewall` checks the drop-in and its install line.
- The NetworkManager chrony dispatcher runs on Duranium: it moved to `/usr/lib/NetworkManager/dispatcher.d` (the `/etc` confext is `noexec`) and exits when `rc-service` is absent. It failed with "Permission denied" on every network change (2026-11-28, #48).
- `serial-getty@ttyMSM0` no longer leaves the system `degraded` on Duranium: on images without agetty the unit failed at every boot, so the package masks it (2026-11-28). Known issue: the mask never reaches the image, since mkosi's `systemctl preset-all` drops links that `package()` leaves in `/etc`; images since then ship agetty and the getty runs fine on `ttyMSM0` (checked on image `26120506`).

- The server's USB 3 PHY gets the two rails the stock device tree gives it (pm6150 L4 and pm6150l L3, as `vdda-phy-supply` and `vdda-pll-supply`); the server tree set neither, so the PHY ran on whatever the bootloader left on. Tested without the phone: `scripts/test-server-dtb` failed on the old tree and passes on this one. The link to the hub is not checked on the phone yet (#42)
- The `qcom_qg` charge cycle counter is back in the kernel: patch 0200 (`beta`'s `0196`) was missing from the series, so the next image would have lost `cycle_count`, which the dashboard reads. Checked by `scripts/test-battery-cycles`; the build tree of the 200 patches compiles it.
## [1.0.1] - 2026-11-14

Documentation only. Nothing in the image, the packages, the scripts or the phone changed: v1.0.0 is still the system that runs.

### Changed
- The repository is `hanoip-mainline-server` (it was `hanoip-pmos`): `README.md`, `AGENTS.md`, `NOTICE`, `NOTES.md`, `CONTRIBUTING.md`, the issue template link and the compare links in `CHANGELOG.md` use the new name; GitHub redirects the old one. The patch files under `kernel/mainline/uboot` keep the old name in their text, because their hashes are checked.
- The documentation is about Duranium on mainline Linux, not plain postmarketOS: `README.md` opens with what runs now (Duranium image `26111401`, Linux 7.3, our U-Boot), how the pieces fit and what was verified, and keeps the 4.14 tutorial as a legacy section (v0.2.2); `AGENTS.md` "Server setup" describes the systemd services and the image and update flow instead of OpenRC; `docs/STATUS.md`, `docs/DURANIUM.md`, `docs/MAINLINE.md`, `docs/HOMELAB.md` and `docs/BATTERY.md` say which parts are history of the 4.14 server and which hold now.

### Tested
`scripts/check-repo` (every `test-*`, none needs the phone) passed on the commit that is tagged. Nothing was run on the phone: the text was checked against the repository and the earlier notes, not against the device.

### Known issues
The README has no step-by-step install of Duranium on a phone that has never run it; it says so. Samba and Syncthing from a real client (#27) and the new U-Boot in `boot_a` are still to be checked.

## [1.0.0] - 2026-11-14

The move from the downstream 4.14 server to the mainline one: Linux 7.3 from kernel.org with this project's patches,
started by U-Boot, running Duranium (postmarketOS with systemd, an immutable `/usr` with A/B updates and an automatic
rollback) as a headless server reached over SSH. The 4.14 server stays described as v0.2.2. No image, APK or update file
is attached to the release: they are built locally with the scripts in this repository.

### Added
- `hanoip-ethernet-wifi.service` in `device-motorola-hanoip` (pkgrel 56): Wi-Fi goes off while eth0 has carrier, an IPv4 address and a default route through it, and comes back on when any of the three is gone, including at boot without Ethernet. It polls once a second and changes the radio only after five samples in a row agree, so a flapping cable does not toggle it. `scripts/test-ethernet-wifi` checks it with stand-ins (not on the phone).
- `scripts/check-uptime`: the release gate for the 24 h run. It reads the phone's uptime and passes once the current boot has run 24 h with no hub or disk event in its kernel log (`HC died`, `USB disconnect`, a file system forced read-only, issue #28). Read-only on the phone; `scripts/test-check-uptime` checks it with a stand-in.
- `hanoip-dashboard.service` in `device-motorola-hanoip` (pkgrel 54): the server of the status page, enabled by the preset. It runs as a dynamic user, without root or sudo, and listens only on the Tailscale address, port 8080. `/` serves the page and `/api/status` the JSON: the `hanoip-status` text, the same figures as numbers under `metrics` (CPU, GPU, RAM and ROM, battery, power, body and ping, for the charts; each one that does not parse is null), the system, boot slot and its success mark, the NAS disk and its last scrub, Wi-Fi, Tailscale, Samba on the tailnet, the services, the watchdog and the versions (the package writes its pkgrel to `/usr/share/device-motorola-hanoip/pkgrel`). A value it cannot read is null. The figures are live: CPU and its clocks, GPU, RAM and ROM temperatures, battery, power, body, the network rates, uptime, RAM, zram, OOM kills and the watchdog are read from `/proc` and `/sys` on each request, at most 0.9 s old, without a command; the CPU and network rates are deltas, null until the second sample. Ping, services, the NAS disk, Wi-Fi, Tailscale, the boot slot and the `/status` text refresh at most every 10 s in the background, and no request after the first one waits for them. The JSON gains `slow_at` (when those were read; `at` is when the live figures were), and `metrics` keeps its shape with null values. The page still polls every 5 s (`PERIOD_MS`). `scripts/test-dashboard` checks it without the phone: section 6 compares the figures with `hanoip-status` for a 4.14 and a mainline tree, and section 4b times a request during a refresh.
- `dashboard/index.html` in `device-motorola-hanoip`: a read-only status page in Portuguese, one file with no network dependency, for the `/api/status` JSON the phone serves. It polls every 1 s only while the page is visible, reads `slow_at` to show the age of the ping and services figures, and shows missing values as "n/a" (with the reason in a dimmer span where one is known). A failed read keeps the last values on screen and marks them stale after 5 s. The status is a bento of charts (a 60 min window kept in memory), each health check shows its own state, and the phone layout stacks every tile below 480 px. `scripts/test-dashboard-page` checks it without the phone.
- `scripts/restore-server keys` adds the login user's other authorized public keys from the 4.14 backup (the Termux phone, another PC) to the ones the image has, through sudo, without replacing the file and without ever sending a private key. The new image only had the key of the PC that built it. `scripts/test-restore-server` checks it.
- `scripts/restore-server` (with `DRY_RUN=1`): after a write of `userdata`, puts the 4.14 server's data back from its backup over the USB as root: the Wi-Fi profiles, Tailscale's node state, AdGuard Home, Samba (config and password database), Syncthing (identity, folders, and the owner of its NAS folder), the bot's secrets and the cycle-count marker, with their owners and modes, throttled to 1 MB/s, then restarts the services. `restore-server password` sets the login user's sudo password from `HANOIP_SUDO_PASSWORD` (a hash over the ssh stdin, never printed) and `restore-server harden` turns root login off and removes root's key, only after `scripts/hanoip-sudo` works. `scripts/test-restore-server` runs it against a simulated phone and fails when an unrelated file is sent, a secret is printed, or harden runs without sudo.
- The Duranium preset switches off what a headless server does not need, as the 4.14 server had it: `avahi-daemon` (mDNS on 5353), `rtkit-daemon`, `systemd-oomd` and `getty@` (the screen is off). `systemd-resolved` stops answering LLMNR (5355) and mDNS but keeps its stub for the phone's own lookups, which leaves port 53 to AdGuard Home on loopback. Core files are not stored, the journal is limited to 200 MB, and `hanoip-screen-off.service` switches the backlight off at boot. `scripts/test-duranium-boot` checks each one.
- The mainline subpackage depends on what the 4.14 server's package list had that the Duranium base does not: `btop`, `btrfs-progs` (+ `-extra`), `debootstrap`, `doas`, `fastfetch`, `hwloc-tools` (`lstopo`), `iperf3`, `libdrm-tests`, `memtester`, `smartmontools`, `stress-ng`, `sudo-rs`, `tar`, `wget`, `tzdata`, `openssl`, `gcompat`, `libstdc++`, `musl-utils`, plus the three services' packages. The OpenRC and postmarketOS 4.14 pieces stay out. `scripts/test-duranium-boot` checks the list.
- `hanoip-thermal.service` and `hanoip-led.service` in the mainline subpackage, enabled by the preset together with `hanoip-bot.service`: the heat protection (pause charging at 40 °C, cap the CPU at 45 °C, power off at 55 °C) and the power LED that the 4.14 server ran under OpenRC. Stopping the heat protection lifts the paused charge and the CPU cap. `scripts/test-duranium-boot` checks them.
- The 4.14 server's services as systemd units in `device-motorola-hanoip-mainline`: `adguardhome.service`, `smb.service` and `syncthing.service` (Alpine ships only OpenRC scripts for them), each off until its restored data is there (AdGuard's config, Syncthing's identity) and, for Samba and Syncthing, off while the NAS disk is away; the NAS partitions as `mnt-hd\x2da.mount` and `mnt-hd\x2db.mount` (`WantedBy`, so a missing disk never stops the boot); and sysusers entries: `hdshare` keeps the 1000 it had, because the Samba share's files on the NAS disk belong to that number, and `syncthing` and `adguardhome` take the IDs the image gives them (the 4.14's 105 and 106 are chrony and dnsmasq in the image). The preset enables all of them. `scripts/test-duranium-boot` checks the wiring and fails when a condition or a mount's `WantedBy` is removed.
- `scripts/backup-server`: step 7 of `docs/DURANIUM.md`, a file-level backup of the 4.14 server before `userdata` is written. On the phone GNU tar archives `/` (one file system, without the swap file) and `/boot`, with the package list and the OpenRC runlevels, into a root-only folder; each file comes to `$HANOIP_BACKUP_DIR` at 1 MB/s, resuming a copy that dropped, is checked against the phone's hash, and one file is restored and compared before the phone's copy is removed. The archives hold the server's secrets and stay mode 600. `scripts/test-backup-server` runs it on a fake root with a dropped and a damaged copy; `DRY_RUN=1` prints the plan. Run on the phone on 2026-11-08: 1.7 GB, hashes equal on both sides, `/etc/apk/world` restored and equal.
- `linux-motorola-hanoip-mainline`: a pmaports package of our Linux 7.3, the first step of `docs/DURANIUM.md`. It builds kernel.org's `linux-7.3.tar.xz` plus the 195 patches with GCC, checks both source trees by hash as `scripts/build-mainline-kernel` does (`30fd2ef8`, `276fbce0`), and installs what Duranium's image build takes: the EFI kernel (`EFI_ZBOOT`) as `/boot/vmlinuz`, the hanoip DTB under `/boot/dtbs/qcom/` and the modules, `hanoip_mmi_unit_info` included, in `/usr/lib/modules`. Its patches and configs are copies of `kernel/mainline`, kept identical by `scripts/test-mainline-kernel-package`, which also checks the pinned trees and the kernel release. Not built yet.
- `device-motorola-hanoip-mainline`: the mainline root's own pieces as a pmaports subpackage (the modem and Wi-Fi service, the charge limit, the guard, slot marking, the boot marker, the dead man, the battery reboot, the USB network, the module blacklist, NetworkManager's configuration and chrony's dispatcher), so Duranium's image build takes them from a package instead of the overlay. They are the OpenRC scripts of `kernel/mainline/root-overlay` as copies, kept identical by `scripts/test-device-mainline-subpackage`, which also checks that git holds every source (they had been left out of the commit that added the package, so only this PC could build it) and that `amove` keeps them out of the 4.14 server's package. systemd units for Duranium are still open.
- `scripts/check-repo` refuses the names listed in `HANOIP_PRIVATE_NAMES` (`.env`, any case, whole words), people who asked not to be named, and reports only file and line; `scripts/test-check-repo` covers it.
- `scripts/check-repo` refuses an `APKBUILD` source that git does not track: a copy that sits only in the working tree builds on this PC and fails on a clean clone, which is how the mainline subpackage's thirteen files were lost; `scripts/test-check-repo` covers a tracked and an untracked source.
- `docs/DURANIUM.md`: the plan for Duranium as the server, step by step with what each needs and how it is checked, the user's decisions, the state it starts from, and the rules and lessons that apply; `AGENTS.md` points to it.
- `docs/MAINLINE.md`, section 7e: what Nura's Duranium needs on this phone (research): a pmaports device package with the mainline kernel, systemd, EFI (our U-Boot already has it, and `blkmap`), and 16 GB, flashed into `userdata` by design; its LUKS2 unlocks by itself with a blank passphrase; no image exists for SM7150.
- Slot a marks itself successful after a complete boot from it, so the ABL keeps it as a second working slot instead of using up its retries (approved by the user): `98-hanoip-ml-slot.start` reads the ABL's slot from `u-boot,abl-bootargs` in the DT (`hanoip-ml-abl-slot`, only `androidboot.slot_suffix`), and with sshd up runs `qbootctl -m a` while the guard lends it only the whole disks that hold slot a's partitions (LUN 4 and LUN 2). A boot from the PC marks nothing, and the 15-minute dead man no longer reboots a boot from slot a. On the phone the ABL then said `slot-successful:_a: yes`, and only A/B bits changed in those two GPTs.
- `docs/MAINLINE.md`, section 7d: U-Boot in `boot_a` boots the mainline root with no PC (started from RAM by the ABL), how the hangs on the way were found, and what is still open: the server's services on mainline, the cause of one root stall, a slow LUN 0.
- `scripts/mainline-make-root` installs `hanoip-reboot-bootloader` from the server into the mainline root, so `scripts/reboot-bootloader` also works from mainline (it had been copied there by hand). Used on the phone on 2026-11-08 to go from mainline to the ABL's fastboot.
- Stage 1 of the mainline root reboots a root that has not finished its boot (local.d's last step writes `/run/hanoip-ml-up`) 5 minutes after `switch_root`, and leaves the OpenRC services and the kernel log in `/var/log/hanoip-ml-deadline.log` for the server to read: a root stalled before `local.d` had sat 10 minutes with no network while the watchdog was still fed. A good boot is left alone (checked past 5 minutes on the phone); the reboot path ran in a namespace, not on the phone.
- The hardware watchdog of the persistent mainline boot runs from U-Boot into the kernel: nothing in U-Boot feeds it and the handoff no longer stops it (`kernel/mainline/uboot/0001-leave-the-watchdog-running-for-the-kernel.patch`), so a hang in U-Boot, or in the kernel before stage 1, resets the phone. U-Boot programs 30 s and it bit about 50 s after U-Boot started; the kernel took it over in every boot of 2026-11-08. The Volume Down menu stops it first (not tried on the phone).
- `scripts/build-mainline-uboot` and `scripts/mainline-boot-a-image`: the persistent mainline boot. Our U-Boot (sm7150-mainline/u-boot pinned, plus the board diffs in `kernel/mainline/uboot/base`, checked against the tree of the first validated build) with UFS and an environment that finds `boot_a` by name, reads the kernel image 16 MiB into it and boots it with U-Boot's DTB, and resets when that fails, so the ABL counts a failed boot of slot a; it still cannot flash. `bootdelay=-2`, since a key already pending at autoboot left `bootdelay=0` at the prompt for good, and `scsi dev` before `scsi read`, which reads the current device (LUN 0) and not boot_a's. Booted from RAM by the ABL on 2026-11-08, it read `boot_a` (CRC equal to the image) and booted the mainline root to SSH over USB in 84 s; booted as slot a itself, with no PC, SSH came at 113 s (slot b, the server, active again since).
- `docs/MAINLINE.md`, section 7c: the mainline root boots by itself to the modem, Wi-Fi, Tailscale (SSH over the tailnet in 133 s), nftables, chrony and the charge limit, with only super's region writable. Still missing: the server's own services and a boot without the PC (#6).
- `hanoip-ml-charge` (mainline root): holds the battery at 75-80 % through the kernel's opt-in charging (`/sys/kernel/debug/hanoip-charge`), never charges over 4.30 V or 40 °C and switches charging off when it stops; `scripts/test-mainline-charge` runs it against a fake gauge (#6).
- The mainline root brings up the modem and Wi-Fi and joins the tailnet: vendor firmware where the mainline DT asks for it, `hanoip-ml-modem` (EFS copied to RAM and served read-only by `rmtfs -r`, `tqftpserv`, SMEM item 134 with the generic values of the 4.14 command line, then the remoteprocs, IPA and ath10k), and from the server the Wi-Fi profiles and MAC, the Tailscale node and the nftables rules. udev does not load the modem, Wi-Fi, display, touch, video, camera or Bluetooth drivers on its own. The guards moved to `kernel/mainline/root-overlay`; `scripts/test-mainline-root` covers the root's rules (#6).
- `docs/MAINLINE.md`, section 7b: the mainline root in super's free region boots to OpenRC and SSH over USB (73 s), with only `super`, its disk and the root loop writable. No firmware in it yet, so no Wi-Fi or modem (#6).
- `scripts/mainline-make-root`: writes the mainline development root into super's approved region from the running 4.14 server (Alpine edge plus the pmOS repository, OpenRC, SSH with the server's user and host keys, our 7.3 modules, and guards that lock the other disks, reboot to the server after 15 minutes unless someone logs in and when the battery falls under 50 %). It hashes super outside the region before and after and fails if anything there changed; `DRY_RUN=1` prints the plan (#6).
- `kernel/mainline/super-root-init` (`INIT=super-root scripts/mainline-ram-image`) and `kernel/mainline/bounded-loop.c`: stage 1 of the mainline root in super's approved region. It locks every other disk read-only, feeds the hardware watchdog, opens the region only through a loop bounded in offset and size, checks the label and switches to OpenRC; on failure it falls back to a USB shell with a dead man (#6).
- `docs/MAINLINE.md`, section 7: our own 7.3 build boots the same way, its modules load (UFS read-only, battery), and an unfed hardware watchdog (`qcom_wdt`, 30 s) resets the phone back to the server by itself, which answered SSH 42 s after the reset. U-Boot takes images up to 112 MiB (#6).
- `scripts/mainline-ram-image` and `kernel/mainline/ram-test-init`: a RAM-only test image for the mainline kernel, booted from our U-Boot with `fastboot boot`. Its initramfs locks every disk read-only, mounts nothing from them, offers a shell on `172.16.42.1:2323` over USB and reboots back to the server after 10 minutes unless someone logs in. `scripts/test-mainline-ram-image` checks those rules and packs fake inputs (#6).
- `scripts/build-mainline-kernel`: Linux 7.3 for this phone from kernel.org plus the 195 patches in `kernel/mainline/patches`, with both source trees checked by hash, `kernel/mainline/config-7.3-hanoip` plus `kernel/mainline/server.config` (the hardware watchdog `QCOM_WDT`) and the `hanoip_mmi_unit_info` module (`kernel/mainline/extra`). Run end to end on 2026-11-07; the DTB comes out byte-identical to the first validated build's (#6).
- `docs/MAINLINE.md`, section 7: Linux 7.3 boots on this phone RAM-only through U-Boot, with our own test initramfs that locks every disk read-only: USB network and serial, cpufreq, battery read in hold on the cable, UFS reads matching the backup, and back to the server with a reboot (#6).
- `docs/PITFALLS.md`: NetworkManager flushes a hand-set address on the USB interface during a RAM test, and U-Boot passes only the boot image's command line to the kernel.

### Changed
- `docs/DURANIUM.md` ends with "Where it stands": the phone's state, what was seen working, the open work in order with what each item needs, and how an update is made and delivered. `README.md` no longer says `restore-server` was never run and lists `duranium-image`; `docs/HOMELAB.md` says at the top that it still describes the 4.14 server.
- The phone runs Duranium image `26111101` with device package `pkgrel 52`, delivered as an A/B update with `systemd-sysupdate` from files copied to the phone. Tried on it: the update, the automatic return from a boot entry broken on purpose (117 s), a kernel panic (197 s), ten reboots in a row. `docs/DURANIUM.md` has the steps and what is still open: the NAS disk, the USB host role after a reboot with the hub, the new U-Boot and slot b.
- `boot_b` holds the U-Boot that tries Duranium first from either slot (written from the running system on 2026-11-11 and read back, after a backup of both boot partitions, `vendor_boot` and `dtbo` to the PC). It has not booted yet: `qbootctl -s` cannot change the slot on this kernel, so `boot_a` keeps the previous U-Boot until slot b is tried with `fastboot set_active` (`docs/DURANIUM.md`, `docs/PITFALLS.md`).
- `docs/STATUS.md` and `docs/DURANIUM.md` record Duranium as the running system, checked on the phone on 2026-11-11: what runs, how access was proven (sudo, no root login, no port open to the LAN), and what is still to be checked before a v1.0.0.
- The persistent mainline U-Boot (`hanoip-server.env`) tries Duranium in `userdata` first from either slot and goes on to the Alpine root in `super` only when that fails, so both Android slots can be the server and the Alpine root is the last resort. The Volume Down menu gains "Boot the Alpine rescue root (super)" so it can still be started by hand. Not flashed yet: `boot_a` and `boot_b` still hold the previous U-Boot. `scripts/test-mainline-uboot` checks the environment.
- The mainline kernel's 195 patches, its config (`config-7.3-hanoip`) and the out-of-tree `hanoip_mmi_unit_info` module, and U-Boot's board diffs and base config, now live in `kernel/mainline` (`patches/`, `extra/`, `uboot/base/`). `scripts/build-mainline-kernel` and `scripts/build-mainline-uboot` fetch only kernel.org's tarball and the upstream U-Boot commit, and check the same source trees as before (`276fbce0`, `a38f1757`); rebuilt from them the DTB is byte-identical. `scripts/check-repo` accepts the upstream authors' e-mails in those patches.
- Plan (`docs/STATUS.md`, section 5): Nura's Duranium becomes the server, in all of `userdata` in place of the 4.14, decided by the user on 2026-11-08; the steps before `userdata` is written, and slot b as a rescue system with the Alpine root in super.
- The phone runs device package `0-r41`, built with `pmbootstrap` and installed with `apk add` together with its `-kernel-downstream` and `-modem` subpackages. That also installs the 0.2.1 LED fix, which had only been checked with the script in place. The update re-flashed `boot_b` and `vendor_boot_b` with images byte-identical to the previous ones (partition hashes equal to the 2026-11-07 backup), and the phone booted with no PSI hang (#31).
- Kernel direction: mainline is the goal again, starting from a U-Boot and a Linux 7.3 tree for this phone (RAM-only at first); the downstream 4.14 server stays on slot `b` meanwhile (`docs/STATUS.md`, section 5). The 2026-11-02 plan of a hardened 4.14 fork is on hold (#6).

### Fixed
- `hanoip-usb-recover` brings the NAS disk back when the USB hub under the Type-C port drops: on a new `HC died`, the hub gone while the partner stays on the cable, or a NAS mount gone read-only, it stops Samba and Syncthing, unmounts the disk, rebinds the xHCI and, while the hub is still missing, cycles the port's role and the port, then mounts the disk and starts the services again. It acts only in the host role with a partner on the cable (never with a PC) and at most three times an hour. `scripts/test-duranium-boot` ("USB recovery") checks it without the phone; the live test is pending (#28).
- A hub that is on the cable at boot comes up at 480 Mbit/s instead of 12: `hanoip-usb-role boot` reconnects the Type-C port (port type `source`, then `dual`), which works like a replug, instead of only switching the role; `hanoip-usb-recover` does the same after the xHCI rebind. `scripts/test-duranium-boot` fails without it (#3).
- `hanoip-usb-role boot` (pkgrel 57) leaves the port alone when it already has the host role. A hub that takes the host role by itself is up at 480 Mbit/s a few seconds into the boot, with the NAS disk mounted and Ethernet up, and the reconnection 20 s later pulled the disk from under btrfs (`emergency shutdown`): both NAS mounts, Samba and Syncthing stayed down after the boot. `scripts/test-duranium-boot` fails without it (#3).
- The USB-C port gets the host role at boot when a hub is on the cable and no PC enumerates the gadget (`hanoip-usb-role boot`, after `hanoip-usb-gadget`), so the hub's Ethernet and disk come up without a replug. The host role is given back to the device role when the hub is unplugged (`hanoip-usb-role-watch`), and the gadget steps aside while the port has the host role. `scripts/test-duranium-boot` ("USB role at boot") fails without them (#28).
- `hanoip-health` counts an IPv4 address on `eth0` as reachable, like `usb0` and `wlan0`. With Wi-Fi down and the hub in the host role, a phone reachable only over Ethernet was never marked good and rebooted ten minutes into every boot. `scripts/test-duranium-boot` ("Ethernet only") fails on the old script.
- Root no longer gets an `authorized_keys` at boot: `scripts/duranium-image` wrote a tmpfiles `C` line for `/root/.ssh`, so the server key came back after `harden`. The login user's lines are unchanged. `scripts/test-duranium-image` fails on the old script. A stale `/root/.ssh/authorized_keys` already on a phone must be removed once.
- `bootmac@bluetooth.service` no longer runs on Duranium: postmarketOS's unit that sets the Bluetooth MAC, started by udev when `hci0` appears, timed out after 5 s in one boot of ten in a row and left the system `degraded`. Bluetooth is not used on the server and its firmware is not in the image. An empty `udev/rules.d/90-bootmac-bluetooth.rules` hides pmOS's rule; a mask link was tried first and did not reach the image (mkosi's `preset-all` removed it). `scripts/test-duranium-boot` checks the file and refuses the link.
- `hanoip-health` marks the slot the ABL started (`hanoip-ml-abl-slot`, from the ABL's own arguments in the DT) instead of qbootctl's "current" slot. qbootctl reads that from the kernel command line, and the Duranium image's command line always says `androidboot.slot_suffix=_a`, so a Duranium started from slot b would have marked slot a and left b to run out of retries. Found before slot b was first booted as Duranium. `scripts/test-duranium-boot` fails on the old script.
- Duranium no longer floods the kernel log with `disallowed SPMI write` (about 40 lines a second, 75 000 in 37 minutes, 50 MB of journal every 40 minutes): with the clock in sync through `systemd-timesyncd` the kernel keeps trying to set the PMIC RTC, which Linux may not write on this phone. `tmpfiles.d/hanoip-rtc.conf` unbinds the `rtc-pm8xxx` driver at boot; the RTC read 1974 anyway and the clock comes from the network. On the phone: 602 lines in 15 s before, none after, none in the two boots that followed, clock still synchronized. The Alpine root had the same flood through chrony's `rtcsync`. `scripts/test-duranium-boot` checks the file and its install.
- The journal's 200 MB limit applies: the drop-in is now `journald.conf.d/90-hanoip.conf`. Drop-ins of `/etc` and `/usr/lib` are read as one list sorted by file name, so as `10-hanoip.conf` it lost to postmarketOS's `10-postmarketos.conf` (`SystemMaxUse=1G`) and the journal was at 501 MB two days after the image was written. After the rename and a reboot it is at about 200 MB. `scripts/test-duranium-boot` checks the name.
- The NAS mounts (`mnt-hd\x2da.mount`, `mnt-hd\x2db.mount`) are `nofail`. systemd orders every mount before `local-fs.target` unless it has that option, and sshd starts after that target, so with the disk away every boot waited the device's 90 s timeout before SSH: sshd started 101 s into the boot. With `nofail` it starts at 12.8 s and SSH over USB answers 41 s after `reboot` (132 s before), measured on the phone on 2026-11-11 without the disk; the mount with the disk plugged in is still to be checked (#27). `scripts/test-duranium-boot` fails on the old units.
- `hanoip-pd-mapper.service` retries without a limit: it starts before `hanoip-modem`, whose `ExecStartPre` loads the remoteproc modules it reads, so it failed five times in five seconds and stayed failed (`no pd maps available`, system `degraded`) even with the maps in the image. Once the modules are loaded the next retry succeeds (seen by restarting it on the phone). `scripts/test-duranium-boot` checks the unit.
- The preset enables `tailscaled.service`. The package ships it disabled and the first Duranium image only had the tailnet because it was enabled by hand; the image written on 2026-11-10 booted without it and the phone was reachable over the USB cable only. `scripts/test-duranium-boot` checks it.
- `adguardhome.service` runs with group `root`: Alpine ships `/usr/bin/adguardhome` as `rwxr-xr--` and the image has it owned by `root:root`, so the `adguardhome` user could not execute it (`status=203/EXEC`, seen on the phone) and the household DNS stayed down. The data directory stays the user's, mode 700. `scripts/test-duranium-boot` checks it.
- `scripts/restore-server` gives the restored files their owners by name: the 4.14 backup records owners as numbers only and the new system numbers its users differently (the 4.14's syncthing 105 is `adguardhome` in the image, 109 is `chrony`), so the first restore on the phone left Syncthing's, AdGuard's and Tailscale's files owned by the wrong users. It reads the names from the backup's own `passwd` and `group`. `scripts/test-restore-server` now uses an archive with numbers only and fails on the old script.
- `scripts/duranium-image` copies the vendor firmware's `*.jsn` protection-domain maps next to the remoteprocs' firmware. `hanoip-pd-mapper` read none of them (`no pd maps available`), failed on every boot and left the system `degraded`. `scripts/test-duranium-boot` checks the copy.
- `scripts/duranium-image` creates the login user as 1001, not 1000: `hdshare`, the user of the Samba share, is 1000 on the 4.14 server and owns the files on the NAS disk, so the two would have collided once the share's user was created. `scripts/test-duranium-boot` checks it.
- The Duranium image gets a PAM service for `sudo` (`/etc/pam.d/sudo`, from the mainline subpackage). sudo-rs asks PAM for that service; the running image had `base-auth` and friends in `/usr/lib/pam.d` and no `sudo` file, so sudo would fall back to the generic `other` service (not tried on the phone: the password step was refused). `scripts/hanoip-sudo` and the end of root login depend on `sudo` working. `scripts/test-duranium-boot` checks the file and its install.
- `hanoip-bot.service` stays off until `/etc/hanoip/telegram.env` exists (`ConditionPathExists`): the OpenRC script had that guard, the unit did not, and with `Restart=always` a fresh Duranium would have panicked every 5 s. `scripts/test-bot` checks the unit and its copy in the root overlay.
- `hanoip-status` (and the bot's `/status`) works on the mainline kernel: `qcom_qg` and the PM6150 charger replace `battery` and `usb`, the GPU is read from devfreq, the sensors are the `*-thermal` zones, and a missing figure prints `n/a` instead of breaking the line. `scripts/test-status` covers it.
- `hanoip-led` works on the mainline kernel: the LED is `white:status`, the cable shows on the PM6150 charger supply, and the kernel has no `timer` trigger, so the battery flash uses `oneshot`. `scripts/test-led` covers both kernels.
- `hanoip-thermal` reads the mainline gauge (`qcom_qg`) when the 4.14's `battery` supply is not there. Without it the heat protection of a Duranium boot (pause at 40 °C, CPU cap at 45 °C, power off at 55 °C) read nothing and never acted. `scripts/test-thermal` fails on the old script.
- The Duranium image enables `hanoip-usb-gadget`, `hanoip-health`, `hanoip-charge` and `hanoip-modem` with a systemd preset (`device-motorola-hanoip` `pkgrel=49`). Links in `/etc` were removed by mkosi's `systemctl preset-all`, so the first Duranium boot that reached userspace had no `usb0` and no SSH. `scripts/test-duranium-boot` checks the preset.
- The mainline kernel's framebuffer (patch 0121, simplefb) takes the linear mapping only where the kernel maps that RAM. The first Duranium boot through U-Boot's EFI oopsed in `fbcon` at 0.46 s and the ABL fell back to slot b. `linux-motorola-hanoip-mainline` is `pkgrel=1`; `scripts/test-mainline-kernel-package` fails on the old patch and passes on the new one.
- `scripts/duranium-write-userdata` no longer refuses to write because of the loop device the mainline rescue root runs from (a loop over `super`): only a loop over `userdata` stops it. `scripts/test-duranium-write` covers both cases.
- The Alpine mainline root's NetworkManager dispatcher restarts chronyd with `rc-service` again: a change meant for Duranium had made it call `systemctl`, which that OpenRC root does not have, so after the next `scripts/mainline-make-root` the clock would have stayed in 1974 and Tailscale logged out (it never reached the phone). `scripts/test-mainline-root` now runs the dispatcher with stand-ins and no other command on `PATH`, instead of accepting either command in the file.
- `device-motorola-hanoip-mainline` installs chrony's NetworkManager dispatcher executable (0644 became 0755): NetworkManager only runs a dispatcher script it may execute, so on the mainline root the clock was never set once the Wi-Fi came up. `scripts/test-device-mainline-subpackage` now checks the mode each destination needs, not only its path.
- `scripts/check-repo` skips a downloaded `.tar.xz` source as it does a `.tar.gz`, instead of reporting it missing (kernel.org ships `linux-7.3.tar.xz`); `scripts/test-check-repo` covers both and that a missing local file is still reported.
- The mainline root no longer floods the kernel log with "disallowed SPMI write" (about 30 a second, which pushed the whole boot out of `dmesg`): chrony's `rtcsync` made the kernel retry writing the PMIC RTC, which Linux may not write. `scripts/mainline-make-root` drops it; the next boot had none and kept its whole boot log.
- `scripts/mainline-make-root` runs `e2fsck -p` on the region before mounting it: after an unclean mainline shutdown the orphan file holds inodes, and the 4.14 kernel refused to mount the root read-write ("unsupported optional features (10000)"). Run on the phone: it replayed the journal and the root was written, super unchanged outside the region.
- The mainline root sets its clock: the PMIC RTC reads 1974, and chronyd, started before the Wi-Fi, had no source, which also kept Tailscale logged out (TLS). `swclock` replaces `hwclock` and a NetworkManager dispatcher script restarts chronyd when a connection comes up; `scripts/test-mainline-root` covers both (#6).
- `scripts/env.sh` no longer prints the values of `.env` when a script runs under `sh -x`: the trace of its `eval` showed every value, passwords included. `scripts/test-env-xtrace` covers it.
- elogind no longer hangs a CPU on the 4.14 kernel: its memory-pressure trigger corrupted a list in `psi_trigger_create` on three boots in a row, leaving the server with slow SSH logins and a `reboot` that hangs. The device package (`pkgrel` 41) overrides elogind's D-Bus service file to start it with `MEMORY_PRESSURE_WATCH=/dev/null`; `scripts/test-elogind` covers it (#31).

### Tested
- `scripts/check-repo` passes.
- On the phone, image `26111401` (kernel 7.3.0, device package `pkgrel 57`), 2026-11-14: ten reboots in a row with the USB hub on the cable, each one checked from the PC. Every boot came up on that image with the hub, the NAS disk and the Ethernet adapter at 480 Mbit/s, `eth0` with its address and the default route, the boot marked good and `systemctl is-system-running` at `running`. After the tenth both NAS mounts, Samba and Syncthing were up, with no btrfs error and no transmit error on `eth0`.
- The USB hub, the same day: plugged into the running system, after a Type-C reconnection and after a reboot, everything at 480 Mbit/s. 1500 pings of 1400 bytes through `eth0` with none lost while the disk was read at 30.7 MB/s over UAS; about 90 Mbit/s of internet in each direction through the hub's Ethernet.
- On image `26111303`: the loss of Wi-Fi, the watchdog (it restarts a hung phone after about 20 s) and a boot with sshd held off, each with its recovery (`docs/STATUS.md`).
- Earlier images: the A/B update and its automatic rollback from a broken boot entry, a kernel panic, `/status` from Telegram, the status dashboard on the tailnet (`docs/DURANIUM.md`).

### Known issues
- On 2026-11-14 the hub's Ethernet could not transmit at 480 Mbit/s after one reconnection (`NETDEV WATCHDOG`, no DHCP lease). It did not come back in any later test and its cause is not known (#3).
- The USB hub can re-enumerate and leave the mounted disk read-only until it is mounted again; `hanoip-usb-recover` knows one hub model only (#28).
- A hub plugged in after the boot gets its disk mounted only by hand: the NAS mounts are tried at boot.
- Reading the USB PHY registers through `/dev/mem` hangs the phone until the watchdog restarts it (`docs/PITFALLS.md`).
- The phone keeps sourcing VBUS to a USB hub that has no power of its own and drains the battery (#30).
- The share and Syncthing were not tested from real clients (#27); there is no backup of the NAS disk yet (#26).

## [0.2.2] - 2026-11-07

The downstream 4.14 server as it runs on the phone, tagged before the mainline work starts on `beta`.

### Changed
- `docs/HOMELAB.md` documents AdGuard Home, installed by hand as a secondary DNS: the config written by hand, the `bootstrap_dns` list that makes it refuse to start, and what is still open (#25). It listens on 127.0.0.1 only, so nothing new is reachable from the LAN or the tailnet.

### Tested
- `scripts/check-repo` passes. On the phone (kernel 4.14.357, device package `0-r39`): `nslookup example.com 127.0.0.1` resolves through AdGuard Home, and `netstat -ltnu` shows it on `127.0.0.1:53` (TCP and UDP) and `127.0.0.1:3000` only.

### Known issues
- AdGuard Home is not in the device package and does not serve the LAN yet (#25).
- `/proc/config.gz` on the phone does not describe the running kernel: it shows `BTRFS_FS` and `WATCHDOG` off and has no `MMI_INFO` line, while btrfs is in `/proc/filesystems`, `/dev/watchdog` exists and the Wi-Fi works, which needs `MMI_INFO`. Do not check kernel options with it.
- The docs describe only `/dev/watchdog` (a device with no parent in sysfs). The kernel also runs the downstream hardware watchdog driver `msm_watchdog` (`QCOM_WATCHDOG_V2`), bound to the APSS block `17c10000.qcom,wdt`, which the docs do not mention; what it does on a kernel hang has not been tested.
- The phone keeps sourcing VBUS to a USB hub and drains the battery (#30).
- Open from 0.2.1: the package was not rebuilt or installed from `pkgrel` 40 on the phone (it runs `0-r39`); the USB hub re-enumerates now and then and the mounted disk goes read-only until remounted (#28).

## [0.2.1] - 2026-11-04

### Changed
- The Samba share is confirmed working from Nautilus on the PC over the tailnet (`docs/STATUS.md`); large copies and a reboot with the disk are still open (#27).
- `docs/STATUS.md` and `NOTES.md` record that SSH access (USB cable and tailnet only) was checked again after a clean reboot (#23).

### Fixed
- `hanoip-led`: the front LED now stays lit while a cable is in. Solid was a 600000 ms timer, which left the LED dark with USB power present; it is now a neutral trigger plus a direct brightness write (`docs/PITFALLS.md`). `scripts/test-led` covers it and passes.
- `device-motorola-hanoip` `pkgrel` 40: the LED change shipped without a bump, so a package update would have kept the old script.

### Tested
- `scripts/check-repo` passes. On the phone: the LED is solid with the cable in, flashes when it is pulled and is solid again when it is put back (checked by eye); after a clean `reboot` the three `02_hanoip-ssh.nft` rules load ahead of pmOS's `accept SSH`, SSH answers over USB and the tailnet and port 22 is closed from the LAN.

### Known issues
- The package was not rebuilt or installed from `pkgrel` 40 on the phone; the LED fix was checked with the script in place.
- Before a saved Wi-Fi profile existed the phone stayed offline after a boot; with the profile it reconnects by itself.
- Open from 0.2.0: the USB hub re-enumerates now and then and the mounted disk goes read-only until remounted (`docs/PITFALLS.md`).

## [0.2.0] - 2026-11-04

### Added
- `03_hanoip-samba.nft`: Samba (139/445) is accepted on the tailnet only and dropped on every other interface, USB included.
- `docs/HOMELAB.md`: how the NAS disk is shared (Syncthing on `hd-a`, a Samba share on `hd-b`).
- `CHANGELOG.md`, condensed from the v0.1.x tag messages.

### Changed
- The NAS disk's two partitions were converted away from `block-group-tree` and mount read-write on the phone.
- `AGENTS.md` keeps only the phone-specific rules; the generic working rules moved to the global instructions.

### Known issues
- The USB hub re-enumerates now and then and the mounted disk goes read-only until remounted (`docs/PITFALLS.md`).
- Not tested yet: the share and the Syncthing folder from a real client, a reboot with the disk attached.

## [0.1.14] - 2026-11-02

### Added
- `hanoip-led`: the front LED is solid while the USB supply is present and flashes (0.5 s on, 3 s off) on the battery.

### Fixed
- The LED driver rejects `none` written to `trigger`, so only the timer trigger is used (`docs/PITFALLS.md`).

### Known issues
- Not tested: a real cable pull, a reboot with the service enabled, the package build that ships it.

## [0.1.13] - 2026-11-02

### Added
- `hanoip-watchdog` (#17): feeds `/dev/watchdog` and stops on purpose when the gateway is silent for 5 minutes with no USB link, so the phone resets.
- `scripts/test-throttle` fails when a script feeds data into `hanoip-ssh` without `pv -L` (#2).

### Changed
- The README works on a clean machine (#7): `pmbootstrap` comes from its 3.12.1 tag and needs Python 3.11, `check-host` pins that version.
- `hanoip-bot` stays off when `telegram.env` is missing.

### Fixed
- The `vendor_boot` hang (#21) was `console=tty0` first in the kernel command line. `deviceinfo` now starts with `console=ttyMSM0,115200n8`, and package updates flash `boot` and `vendor_boot` again.

### Known issues
- Not tested: a real router outage, off-mode charge, a power cut; flashing the clean-VM image on a phone.

## [0.1.12] - 2026-11-02

### Added
- `hanoip-status` shows a Warning line when `/etc/resolv.conf` uses Tailscale's DNS.
- A boot script turns the Tailscale DNS off when the saved preference has it on.

### Known issues
- The correcting case of the boot script was not run on the phone.

## [0.1.11] - 2026-11-02

### Added
- Telegram `/notes` lists every bot command.
- The device package ships Tailscale's firewall file (#11): UDP 41641 is accepted only on `eth*` and `wlan*`.

## [0.1.10] - 2026-11-01

### Added
- The modem and Wi-Fi userspace is a package, `device-motorola-hanoip-modem` (#10).
- `docs/PITFALLS.md`, `docs/HOMELAB.md`, `docs/MAINLINE.md`, `CONTRIBUTING.md` and issue forms (#15).

### Changed
- `hanoip-bot` is written in Rust (#22); the device package depends on `curl` instead of `python3`.

### Fixed
- Kernel modules load again (patch 0010, #24): the vendor `load_module()` forced flags that made every module fail with `-ENOKEY`, then `-ENOEXEC`.

### Known issues
- #1 was closed without the 24 h Wi-Fi hold, and #22 without the bot commands checked on Telegram.

## [0.1.9] - 2026-11-01

### Added
- btrfs is built into the kernel (patch 0009 fixes the build).
- Container support: user, PID and network namespaces, `pids` and `devices` cgroups, macvlan, `br_netfilter` (#4). Use `crun`; the `runc` of Alpine edge panics on 4.14.
- `/dev/watchdog` (`WATCHDOG` and `SOFT_WATCHDOG`).

### Known issues
- Not tested: btrfs on the NAS disk itself (#19).
- Not supported: WireGuard (not in 4.14), a hardware watchdog, `CFS_BANDWIDTH`, swarm networking.

## [0.1.8] - 2026-11-01

### Added
- `scripts/push-modules` copies the module tree to a phone that already runs the kernel.

### Fixed
- zram swap works (#8): `CRYPTO_ZSTD` on, the module tree installed in the kernel package, and patch 0008 raises the `vm.swappiness` limit to 200.

### Known issues
- Not checked: the swap under real memory pressure.

## [0.1.7] - 2026-11-01

### Changed
- One license, GPL-2.0-only, everywhere (#14). `LICENSE` is the standard text, the scope statement moved to `NOTICE`.

### Fixed
- `systemd-tmpfiles` and `systemd-sysusers` failures on 4.14 (`openat2`) checked on the phone and documented as harmless (#16).

## [0.1.6] - 2026-11-01

### Added
- `check-repo` flags a 15-digit number and the phone login user from `.env` (#13).
- `DRY_RUN=1` for `push-firmware`, `reboot-bootloader`, `mount-vendor` and `update-apkbuild-sums` (#12).

### Fixed
- `flash-boot-ssh` runs its root commands through `hanoip-sudo` and limits transfers to 1 MB/s with `pv` (#9).

## [0.1.5] - 2026-11-01

### Added
- Kernel patch 0007 makes `bms/cycle_counts` writable; `scripts/restore-cycle-counts` writes the saved buckets once (#5).

### Changed
- `/status` shows the kernel's cycle count as it is; the temporary offset is gone.

### Known issues
- Not checked: a charge session ending after the restore.

## [0.1.4] - 2026-11-01

### Added
- `02_hanoip-ssh.nft`: SSH is accepted only over USB and Tailscale.
- `/status` shows the gateway ping and the 1.1.1.1 ping.

### Known issues
- Not checked: the USB path and a reboot with the file in place (#23).

## [0.1.3] - 2026-11-01

### Added
- `/status -h` and `hanoip-status -h` explain each line. The GPU line is new.

### Changed
- `hanoip-qgd` (the battery gauge daemon) is written in Rust, using 1.0 MB of RAM against 7.7 MB.
- `/status` and `hanoip-status` print one labelled line per item.

### Fixed
- `python3` was missing from the device package's dependencies, `sha512sums` was out of `source=` order, and the package builds under qemu, not crossdirect.

## [0.1.2] - 2026-10-31

### Added
- Wi-Fi (WCN3990): 2.4 and 5 GHz, WPA3, back after a reboot. The modem needed `CONFIG_MMI_INFO`.
- Server use over Ethernet (USB adapter) or Wi-Fi.

### Changed
- The charge limit holds 81-82 % in bypass after charging between 60 and 80 %.
- CPU governor `schedutil` instead of `performance`.

## [0.1.1] - 2026-10-26

### Added
- Charge limit: the battery stays between 60 and 80 %; every ten cycles the next charge goes to 100 % once.
- `hanoip-status`: latency, network rate, battery, RAM, disk, CPU and temperatures in one command.

## [0.1.0] - 2026-10-26

### Added
- First release: a working phone with boot, screen, kernel and device package only.

[Unreleased]: https://github.com/klockmt/hanoip-mainline-server/compare/v4.0.0...HEAD
[4.0.0]: https://github.com/klockmt/hanoip-mainline-server/compare/v3.0.1...v4.0.0
[3.0.1]: https://github.com/klockmt/hanoip-mainline-server/compare/v3.0.0...v3.0.1
[3.0.0]: https://github.com/klockmt/hanoip-mainline-server/compare/v2.0.0...v3.0.0
[2.0.0]: https://github.com/klockmt/hanoip-mainline-server/compare/v1.1.0...v2.0.0
[1.1.0]: https://github.com/klockmt/hanoip-mainline-server/compare/v1.0.1...v1.1.0
[1.0.1]: https://github.com/klockmt/hanoip-mainline-server/compare/v1.0.0...v1.0.1
[1.0.0]: https://github.com/klockmt/hanoip-mainline-server/compare/v0.2.2...v1.0.0
[0.2.2]: https://github.com/klockmt/hanoip-mainline-server/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/klockmt/hanoip-mainline-server/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/klockmt/hanoip-mainline-server/compare/v0.1.14...v0.2.0
[0.1.14]: https://github.com/klockmt/hanoip-mainline-server/compare/v0.1.13...v0.1.14
[0.1.13]: https://github.com/klockmt/hanoip-mainline-server/compare/v0.1.12...v0.1.13
[0.1.12]: https://github.com/klockmt/hanoip-mainline-server/compare/v0.1.11...v0.1.12
[0.1.11]: https://github.com/klockmt/hanoip-mainline-server/compare/v0.1.10...v0.1.11
[0.1.10]: https://github.com/klockmt/hanoip-mainline-server/compare/v0.1.9...v0.1.10
[0.1.9]: https://github.com/klockmt/hanoip-mainline-server/compare/v0.1.8...v0.1.9
[0.1.8]: https://github.com/klockmt/hanoip-mainline-server/compare/v0.1.7...v0.1.8
[0.1.7]: https://github.com/klockmt/hanoip-mainline-server/compare/v0.1.6...v0.1.7
[0.1.6]: https://github.com/klockmt/hanoip-mainline-server/compare/v0.1.5...v0.1.6
[0.1.5]: https://github.com/klockmt/hanoip-mainline-server/compare/v0.1.4...v0.1.5
[0.1.4]: https://github.com/klockmt/hanoip-mainline-server/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/klockmt/hanoip-mainline-server/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/klockmt/hanoip-mainline-server/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/klockmt/hanoip-mainline-server/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/klockmt/hanoip-mainline-server/releases/tag/v0.1.0
