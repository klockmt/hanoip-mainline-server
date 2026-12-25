# hanoip-mainline-server

Mainline Linux and **Duranium** on the **Motorola Moto G60** (`hanoip`, XT2135-1, Snapdragon 732G / SM7150), run as a headless server reached over SSH. Duranium is [Nura's](https://gitlab.nura.eco/nura/duranium-build) postmarketOS-based image with systemd, an immutable `/usr` (erofs, dm-verity) and A/B updates with automatic rollback. The kernel is Linux 7.3 from kernel.org with this project's patches, started by the phone's own bootloader (ABL) with no U-Boot in between since v3.0.0. That system is the server since release v1.0.0 (2026-11-14); the latest release is **v3.0.0** (2026-12-21); the earlier downstream 4.14 postmarketOS server is frozen as v0.2.2 and kept at the end of this file.

> **Warning:** installing this writes `userdata` (and the two boot partitions) of a phone with an unlocked bootloader, and **erases it**. Back it up first. Nothing here is risk-free, and a clean-machine install of Duranium from a fresh phone has not been run end to end (see "What was verified").

## Status

| Area | State |
| --- | --- |
| Mainline kernel | **Runs the server.** Linux 7.3 (kernel.org tarball checked against `sha256sums.asc`, plus 195 patches in [`kernel/mainline`](kernel/mainline)), started by the ABL itself from either slot, 8 CPUs with cpufreq, hardware watchdog, UFS, USB host and gadget |
| Duranium | **Runs the server.** Image `26122105` (device package `pkgrel 82`) in `userdata` and the boot partitions, updated with `systemd-sysupdate` and `scripts/slot-update`, automatic fallback to the other slot tried in both directions, ten reboots in a row on `26111401`, the boot marked good each time. SSH over the USB cable and the tailnet only, keys only, no root login, no port open to the LAN ([`docs/DURANIUM.md`](docs/DURANIUM.md), [`docs/STATUS.md`](docs/STATUS.md)) |
| Network | Wi-Fi (WCN3990, through the modem), Tailscale, nftables; Ethernet through a USB hub, with Wi-Fi switched off while it carries the server. The hub is plugged in at boot and works at 480 Mbit/s (ten reboots in a row) |
| Server services | Charge limit (75-80 %), heat protection, Telegram bot, status dashboard (tailnet only), AdGuard Home, power LED, slot health mark: [`docs/HOMELAB.md`](docs/HOMELAB.md). |
| Stability | The owner reports more than 24 h in service with the dashboard working (2026-11-12 to 13); `scripts/check-uptime` checks a run on the phone |
| Downstream 4.14 (pmOS, OpenRC) | Frozen as v0.2.2. Still described in the legacy section below; it no longer runs the server |

The phone is reachable over Wi-Fi, the tailnet, the USB cable (network gadget) or a USB Ethernet adapter. With a hub the phone is USB host: the PC on the hub cannot reach it over USB, so use Wi-Fi or the tailnet then.

## How the system is put together

1. **Kernel**: `scripts/build-mainline-kernel` (kernel.org 7.3 + `kernel/mainline/patches`, both trees checked by hash), or the pmaports package `linux-motorola-hanoip-mainline` that Duranium's image takes.
2. **Boot images**: `scripts/abl-direct-images` turns the image's UKI into the `boot`, `vendor_boot` and `dtbo` the ABL starts ([`docs/MAINLINE.md`](docs/MAINLINE.md), section 7i). **U-Boot** (`scripts/build-mainline-uboot`) is no longer in the boot partitions: it gives the device tree and is the rescue from the PC with `fastboot boot`. It is upstream U-Boot `v2026.10` plus the patch series in `kernel/mainline/uboot/base` (issue #36), finds `userdata` through `blkmap`, boots Duranium through EFI and falls back to an Alpine rescue root in `super` only if that fails.
3. **Device package**: `device-motorola-hanoip` and its `-mainline` subpackage (units, preset, firewall, dashboard, bot). Built with `scripts/pmb build --force device-motorola-hanoip` (the user runs it: it asks for `sudo`).
4. **Image**: `scripts/duranium-image --image-version=YYMMDDNN` builds it with `duranium-build` in a container, without touching the phone.
5. **Delivery**: first install writes `userdata` (`scripts/duranium-write-userdata`, after `scripts/backup-server`, then `scripts/restore-server`); every later update goes over the network as an A/B update (`systemd-sysupdate`, then `scripts/slot-update` for the slot that is not running) with the old image kept in the other slot as the fallback.

The decisions, the order of the work, each step's evidence and how to make and deliver an update are in [`docs/DURANIUM.md`](docs/DURANIUM.md). The kernel and U-Boot work is in [`docs/MAINLINE.md`](docs/MAINLINE.md). Scripts that change something accept `DRY_RUN=1`; `ASSUME_YES=1` skips their questions. `scripts/check-repo` runs every `test-*` without the phone and must pass before a commit.

On the phone, `hanoip-status` (and Telegram `/status`) prints the health of the phone in ten lines, and `hanoip-status -h` says what each is. The dashboard answers only on the phone's Tailscale address, port 8080 (see [`docs/HOMELAB.md`](docs/HOMELAB.md#status-dashboard)); `scripts/test-dashboard` and `scripts/test-dashboard-page` check both halves without the phone. What was measured about the battery is in [`docs/BATTERY.md`](docs/BATTERY.md).

![fastfetch on the Moto G60 running Duranium: Linux 7.3.0-sm7150, aarch64, 3.47 GiB of RAM](docs/images/fastfetch-duranium.png)

## Legacy: reproduce the 4.14 postmarketOS image (v0.2.2)

This is the first server this repository built, on the downstream 4.14 kernel and OpenRC. It is kept because its scripts and the verification below were run on the real phone, but it **flashes `boot`, `vendor_boot` and `userdata` and erases the phone**, only slot `b` was tested, and the running server is Duranium above. Use the `v0.2.2` tag for it.

Everything is scripted. Steps marked **[manual]** need your hands on the phone or an interactive prompt. The scripts that change something (`setup-pmaports`, `configure-pmbootstrap`, `build-image`, `setup-usb-net`, `flash-rootfs`, `flash-boot`, `flash-boot-ssh`, `setup-console`, `push-firmware`, `reboot-bootloader`, `mount-vendor`, `update-apkbuild-sums`, `restore-cycle-counts`, `backup-server`, `restore-server`) accept `DRY_RUN=1` (print the commands, change nothing), and `ASSUME_YES=1` skips their questions.

### What you need

| | |
| --- | --- |
| Phone | Moto G60 `hanoip` (XT2135-1) with an **unlocked bootloader** (Motorola's unlock procedure erases it) |
| On the phone | Root `adb` for the backup (KernelSU or Magisk), and a **recovery with adb that can write `userdata`**. The author's phone ran **LineageOS 22.1** and used its recovery, so install that first. Motorola's fastboot refuses to flash `userdata`, which is why a recovery is needed |
| Host | x86-64 Linux, internet, a USB cable, about 11 GB of free disk (4.5 GB kernel tree + 6 GB pmbootstrap), `sudo`. 16 threads recommended |
| Host tools | adb, fastboot, mkbootimg (android-tools), clang, lld, llvm, make, bc, bison, flex, dtc, openssl headers, pv, kpartx, losetup (util-linux), openssl, ps, chroot (what pmbootstrap needs; on Debian and Ubuntu kpartx is in `multipath-tools`), python3 (host scripts and the fake Telegram of `scripts/test-bot`), rustc (for `scripts/test-qgd` and `scripts/test-bot`), curl, NetworkManager (optional). `scripts/check-host` lists what is missing |
| pmbootstrap | 3.12.1 (Python 3.11 or newer: on 3.10 it fails on a missing `tomli`), from its git tag, because PyPI stops at 2.1.0: `git clone --depth 1 --branch 3.12.1 https://gitlab.postmarketos.org/postmarketOS/pmbootstrap.git ~/.local/src/pmbootstrap && python3 -m venv ~/.local/share/pmbs-venv && ~/.local/share/pmbs-venv/bin/pip install ~/.local/src/pmbootstrap`. `scripts/check-host` checks the version against `pmaports/PMBOOTSTRAP_VERSION` |

### 1. Get the repo and configure

```sh
git clone https://github.com/klockmt/hanoip-mainline-server.git && cd hanoip-mainline-server
install -m 600 .env.example .env      # [manual] set HANOIP_USER (the login name you will use) and adjust paths if you like
scripts/check-host
```

`.env` holds your user name and local paths. It is not in git. Scripts read it; variables already set in your shell win over it.

### 2. Back up the phone

Phone booted in Android, USB debugging on, root granted to adb:

```sh
scripts/backup-partitions
```

Saves `boot`, `vendor_boot`, `dtbo`, `vbmeta`, `persist`, `modemst`, `fsg`, `misc` and `abl` of both slots, plus `SHA256SUMS`, into `$HANOIP_BACKUP_DIR`. It only reads, refuses to run on anything but a hanoip and never overwrites an existing backup. **Keep these files and never publish them** (they hold your serial, MACs and IMEI). You will need `vendor_boot_b` to get back into the recovery.

### 3. Build the kernel

```sh
scripts/build-kernel
```

Downloads cool585's kernel at the pinned commit, applies the patches in [`kernel/downstream-patches/`](kernel/downstream-patches), uses the config from [`pmaports/`](pmaports/device/downstream/linux-motorola-hanoip) and builds `Image.gz` with clang. About 5 minutes on 16 threads, including the 200 MB download.

### 4. Prepare pmbootstrap

```sh
scripts/setup-pmaports            # official pmaports at the pinned commit + our two packages
scripts/pmb init                  # [manual, once] pmbootstrap with the paths from .env; answers below
scripts/configure-pmbootstrap     # device, downstream kernel, openrc, SSH key, user
```

In `init`, pick device `motorola-hanoip`, the same user name as `HANOIP_USER`, and a console-only setup (no graphical UI). The other questions are yours. `configure-pmbootstrap` then forces the settings this port depends on (the downstream kernel, openrc because 4.14 cannot run systemd, and the SSH key) and creates a dedicated passwordless SSH key at `$HANOIP_SSH_KEY` if you have none.

### 5. Build the image

```sh
scripts/build-image
```

Packages the kernel from step 3, builds the device package and runs `pmbootstrap install`. It asks for your `sudo` password and for the password of the phone user **[manual]**. Result in `$PMB_WORK`: the rootfs (~2 GB; pmOS grows it to fill `userdata` on first boot), `boot.img` (only the kernel) and `vendor_boot.img` (initramfs, cmdline and DTB).

### 6. Flash

**6a. The rootfs, through the recovery.**

1. **[manual]** Boot the LineageOS recovery. From Android: `adb reboot recovery`. If you already flashed pmOS before, restore the recovery first: `fastboot flash vendor_boot_b "$HANOIP_BACKUP_DIR/vendor_boot_b.img"` and `fastboot reboot recovery`. Do not zero or replace `dtbo`: that recovery needs it.
2. **[manual]** In the recovery menu: *Advanced → Enable ADB*. `adb devices` must list the phone.
3. Run:

```sh
scripts/flash-rootfs
```

It checks the phone is a hanoip, asks before erasing, writes the image to `userdata`, then reads it back and compares SHA-256.

**6b. vendor_boot and boot, with a test first.**

```sh
adb reboot bootloader            # or hold Volume Down while powering on
scripts/flash-boot
```

It flashes `vendor_boot_b`, then does a **temporary** `fastboot boot` of the new `boot.img` and waits for SSH (it sets up the PC's USB network by itself once the interface appears). Only if SSH answers does it reboot to the bootloader (the phone's `sudo` asks for the user password **[manual]**), flash `boot_b` and reboot. If SSH never comes up, `boot_b` is left untouched.

### 7. Use it

```sh
scripts/hanoip-ssh                # log in as HANOIP_USER at 172.16.42.1
scripts/hanoip-ssh 'uname -r'
```

The PC address is `172.16.42.2/24` on the phone's USB interface (`scripts/setup-usb-net` recreates it; it is a NetworkManager connection named `hanoip-usb`).

On the phone, `hanoip-status` (and Telegram `/status`) prints the health of the phone in ten lines, and `hanoip-status -h` says what each is and where it is read. `hanoip-charge-limit` holds the battery near 80 % with the cable feeding the phone (bypass), `hanoip-thermal` pauses charging and caps the CPU when the battery heats up, and both are on by default. The services, what each does and how to check it are in [`docs/HOMELAB.md`](docs/HOMELAB.md); what was measured about the battery is in [`docs/BATTERY.md`](docs/BATTERY.md). Check the decisions without hardware with `scripts/test-charge-limit` and `scripts/test-thermal`.

The phone also serves a status dashboard, next to the Telegram bot: `hanoip-dashboard` (`hanoip-dashboard.service` in the device package, no root) answers only on the phone's Tailscale address, port 8080. `/` is a one-file page (`pmaports/device/testing/device-motorola-hanoip/dashboard/index.html`, no external resource) that reads `/api/status` every second while the tab is visible and draws rings, progress bars and charts from what it has seen (the live figures are fresh each second; ping, services, disk and the `/status` text at most every 10 s): everything `/status` prints, plus uptime, reboots, OOM kills, RAM, zram, the active slot and its success mark, Wi-Fi, Tailscale, the services, the watchdog, the kernel and the package revision. A value that cannot be read shows as `n/a`. Open `http://<tailnet-address>:8080/` from a device on the tailnet; see [`docs/HOMELAB.md`](docs/HOMELAB.md#status-dashboard). `scripts/test-dashboard` and `scripts/test-dashboard-page` check both halves without the phone.

### 8. Update only the kernel later

```sh
scripts/build-kernel
scripts/mkbootimg-kernel                 # boot.img with only the kernel
scripts/reboot-bootloader
fastboot boot boot.img                   # temporary test, nothing flashed
fastboot flash boot_b boot.img           # if it came up fine
```

`vendor_boot` only changes when you change the initramfs, the cmdline or the DTB (then re-run `scripts/build-image` and `scripts/flash-boot`).

### Going back

Restore from your backups: `fastboot flash boot_b "$HANOIP_BACKUP_DIR/boot_b.img"`, same for `vendor_boot_b`, then reflash or restore Android as usual. Do not write the `misc` backup back as it is (it can send the phone to the bootloader once); zeroing it is safer.

## What was verified, and how

I want to be clear about what has and has not been run end to end.

| Step | How it was checked |
| --- | --- |
| `check-host` | Ran on the author's machine |
| `build-kernel` | **Ran from scratch** in an empty directory from the official download: the 3 patches that existed then applied (there are 10 now), the kernel built (4 min 19 s) and the result **booted pmOS to SSH** with `fastboot boot` |
| `setup-pmaports` | **Ran for real**; the checkout it builds is byte-identical to the author's pmaports that produced the working image |
| `mkbootimg-kernel`, `reboot-bootloader`, `hanoip-ssh` | Used on the real phone in that boot test |
| `build-image`, `configure-pmbootstrap` | Dry-run only (they need `sudo` and an interactive `init`). The commands are the ones the author ran to produce the images that boot. The package build **without** `--envkernel` (letting pmbootstrap compile the kernel itself) was never tried |
| `backup-partitions`, `flash-rootfs`, `flash-boot` | Tested against a simulated phone, including the refusals (wrong device, not in recovery, corrupted write, no SSH). The underlying `dd`, `adb` and `fastboot` commands are the ones used on the real phone |
| `setup-usb-net` | Interface detection and the `nmcli` command checked; same command the author used |
| `build-mainline-kernel`, `mainline-ram-image`, `mainline-make-root`, `build-mainline-uboot`, `mainline-boot-a-image` | Run on the author's machine and phone (2026-11-07 and 08): what they build booted on the phone, and `mainline-make-root` left super unchanged outside its region (`docs/MAINLINE.md`, sections 7 to 7d). The U-Boot built from upstream `v2026.10` was started from RAM, then written to `boot_b` and booted from there on 2026-12-21; not run with the hub plugged at boot (`docs/MAINLINE.md`, section 7h). Not run on a clean machine |
| `abl-direct-images`, `abl-wrap-image`, `abl-read-handover` | Run on the author's machine and phone (2026-12-21): the images booted Duranium from slot a with no U-Boot, 6 times (`docs/MAINLINE.md`, section 7i). Both slots boot this way since |
| `slot-update`, and `hanoip-slot`, `hanoip-slot-install` on the phone | Run on the author's phone on 2026-12-21, over the USB cable and over the tailnet: wrote each slot from the other one, which then booted; a slot broken on purpose fell back by itself in both directions (`docs/MAINLINE.md`, section 7i). Not tried: a power cut while a partition table is written |
| `backup-server` | Run on the author's phone on 2026-11-08 (1.7 GB over the tailnet at 1 MB/s): hashes equal on both sides, one file restored and compared, the phone's copy removed. Resuming a dropped copy and refusing a damaged one were tested only against a simulated phone (`scripts/test-backup-server`) |
| `restore-server` | Run on the author's phone on 2026-11-10, in a session that left no record of its output: on 2026-11-11 the restored data, the sudo password and `harden` (root login refused) were all found in place. Its step that sets the owner of Syncthing's folder ran while the NAS disk was away and had to be repeated by hand. It puts the 4.14 server's data (Wi-Fi profiles, Tailscale state, AdGuard Home, the bot's secrets; its Samba and Syncthing steps were removed on 2026-12-18) back on a fresh Duranium, sets the login user's sudo password and, last, turns root login off. Tested only against a simulated phone (`scripts/test-restore-server`: what is sent and what is not, owners and modes kept, no secret in any output, `harden` refusing without sudo) |
| `hanoip-dashboard` (on the phone) | Run on the author's phone on 2026-11-12. Image `26111103` (`pkgrel 53`): the page and `/api/status` answer from the tailnet, the USB address refuses the connection, the LAN address does not answer; slot `b`, marked successful. Image `26111201` (`pkgrel 54`, the redesigned page and the live figures): answers in 0.25 to 0.4 s through a relayed tailnet link, with the CPU, power and network figures changing each second. The page itself was looked at in a headless browser at 1440, 390 and 360 px, light and dark, against a simulated server. Not seen: the page on a real phone screen or in another browser, and a NAS disk or a scrub result (the disk was not mounted) |
| `duranium-image` | Run on the author's machine on 2026-11-11 (three times, device package r50 to r52): the image it built was checked with `dump.erofs`, delivered to the phone as an A/B update and is the running system (`docs/DURANIUM.md`). Pass `--image-version=YYMMDDNN` for an update, or the image keeps the old version. Not run on a clean machine |
| Duranium on the phone (image `26111401`, 2026-11-14) | Built with `scripts/duranium-image`, delivered with `systemd-sysupdate`; ten reboots in a row with the hub on the cable, each checked from the PC (image, every USB device at 480 Mbit/s, `eth0` with a default route, boot marked good, system `running`); both NAS mounts active afterwards with no btrfs error. Not run: a clean machine, or a second person following [`docs/DURANIUM.md`](docs/DURANIUM.md), and Samba or Syncthing from a real client (#27) |
| `edgegauge-source`, `compare-edgegauge` (2026-12-25) | `edgegauge-source` ran on the author's PC: two builds from two folders gave the same bytes. The image `26122501` was built with it and runs on the author's phone. `compare-edgegauge` runs against the phone since 2026-12-25 |
| A completely fresh machine, start to finish | **Run to the image (2026-11-02), in a clean KVM virtual machine** (Ubuntu 24.04 cloud image, only apt packages and the README steps, from the `beta` branch): `check-host`, `setup-pmaports`, `build-kernel`, `pmb init`, `configure-pmbootstrap` and `build-image` all ran and produced `boot.img` (header v3), `vendor_boot.img` (command line starting with `console=ttyMSM0,115200n8`) and the 2 GB rootfs. It needed five changes to the README and scripts, all fixed above. **Not run:** the flashing and booting that image on a phone, which erases `userdata`, and a second person following the README. The first attempt in a rootless container stopped at `pmbootstrap init` (no `origin/main`), the second in a privileged one at the partitions (no udev), which is why a VM was used |

## Layout

| Path | What it is |
| --- | --- |
| `pmaports/` | `device-motorola-hanoip` and `linux-motorola-hanoip` packages, and `PMAPORTS_COMMIT`, the official pmaports commit they were built on; `linux-motorola-hanoip-mainline`, the Linux 7.3 package built from kernel.org and copies of `kernel/mainline`, which Duranium's image takes |
| `kernel/mainline/` | This project's base for the mainline kernel and U-Boot: `patches/` (195, on top of kernel.org 7.3), `dts/` (the server's device tree), `config-7.3-hanoip`, `server.config`, `extra/` (the `hanoip_mmi_unit_info` module), `debug/` (register-dump patches for the USB 3 work, not applied), `uboot/` and `uboot/base/` (the U-Boot patches, the base series on top of upstream `v2026.10` and the config), the root overlay of the Alpine rescue root |
| `kernel/downstream-patches/` | Patches for the 4.14 kernel (loop partition rescan, `clk.c` for `DEBUG_FS`, `icnss` BDF/REGDB/`host_cap`, console on the screen, splash framebuffer, serial kept out of the `mmi_info` log) |
| `kernel/dts/` | Mainline DTS for the hanoip |
| `userspace/modem/` | Notes on the modem/Wi-Fi userspace for 4.14 (diagnosis history). The files themselves are the `device-motorola-hanoip-modem` subpackage |
| `scripts/` | All the steps above, `check-repo` (self-check to run before every commit: checksums, patch copies, private-data scan, and every `test-*` regression test; none needs the phone), `push-firmware` and `mount-vendor` for the Wi-Fi investigation, and `collect-device` (runs in Termux on the phone) |
| `CONTRIBUTING.md`, `.github/ISSUE_TEMPLATE/` | How to report and how to change (what never goes in an issue, the commit and test rules) and the issue forms |
| `docs/` | What works (`STATUS.md`), the Duranium plan and its log ([`DURANIUM.md`](docs/DURANIUM.md)), the mainline kernel and U-Boot work ([`MAINLINE.md`](docs/MAINLINE.md)), what broke and where it is kept from breaking again ([`PITFALLS.md`](docs/PITFALLS.md)), how the phone is run (`HOMELAB.md`), the battery study (`BATTERY.md`), verified device facts and sanitized dumps (`device-info/`) |
| `NOTES.md` | Detailed working notes: pitfalls already solved, boot test results |

## Pitfalls already solved (details in `NOTES.md`; the ones about 4.14, patches 0001-0010 and `qbootctl` apply to the legacy kernel)

- The bootloader only runs **Android boot header v3**; the DTB, initramfs and cmdline live in `vendor_boot`, not in `boot`.
- The ramdisk must be **LZ4 legacy**; gzip or zstd leave the phone stuck on the Motorola logo.
- The UFS has **4096-byte sectors**: the rootfs GPT must match, and the 4.14 loop driver needs patch `0001` to see its partitions.
- On the 4.14 server, large continuous transfers over the USB network gadget bring it down; `scripts/push-firmware` limits itself to 1 MB/s. Duranium held full speed (issue #2).
- **The A/B slot must be marked successful at every boot** (`qbootctl`, installed by the device package), or after ~7 reboots the bootloader invalidates the slot and switches to the other one. Recover with `fastboot getvar slot-unbootable:b` (check first), `fastboot set_active b`, `fastboot reboot`.
- The bootloader rewrites every `console=` to `console=null`; patch `0004` turns that into the screen console, and `0005` draws it on the bootloader's framebuffer (the MSM fbdev emulation cannot work with this driver).
- The modem firmware needs SMEM item 134 (`mmi_unit_info`), created by `CONFIG_MMI_INFO` (+ `CONFIG_MMI_ANNOTATE`); without it Wi-Fi crashes ~0.7 s after WLFW connects. `scripts/test-kernel-config` checks the options.
- With the charge limiter holding on a cable or PD hub, `usb/online` reads 0 even though the input feeds the phone; check `usb/input_current_now` instead.
- The kernel must not use `CONFIG_EFI_ZBOOT`, and `FW_LOADER_USER_HELPER_FALLBACK` must be off (otherwise every missing firmware file costs 60 s of boot).

## What is not in this repo

Partition backups, the device collection (serial, MAC and IMEI), and the proprietary firmware from `/vendor`. Take them from your own phone with `scripts/backup-partitions` and `scripts/collect-device`. Only root on the phone can read the collection; copy it to the PC with `. ./.env; adb exec-out su -c 'tar -C /data/local/tmp/hanoip-kernel -cf - .' | tar -xf - -C "$HANOIP_COLLECTION_DIR"` (in `sh`, from this folder; this command was not run yet).

## License

GPL-2.0-only, see [`LICENSE`](LICENSE) for the text and [`NOTICE`](NOTICE) for the scope. The kernel patches and the device-tree sources are derived from the Linux kernel; the packaging, scripts and documentation use the same license. Proprietary firmware and device identifiers are not part of the repository.
