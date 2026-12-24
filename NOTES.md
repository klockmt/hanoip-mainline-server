# hanoip-mainline-server: working notes

Log of the Moto G60 (hanoip, XT2135-1) and its investigations. The server runs Linux 7.3 from kernel.org with Duranium (see `docs/DURANIUM.md`). The entries below are dated and kept as they were written; the older ones are about the downstream 4.14 pmOS server, frozen as v0.2.2.

The rules (commits, personal data, flashing, SSH and security, tests for bugs) are in `AGENTS.md`. This file is the log of the device and its investigations; what works is in `docs/STATUS.md`.

## Device

- SoC SM7150 (`qcom,sdmmagpie`, soc_id 365). `ro.board.platform=sm6150` is Motorola's platform name, not the SoC.
- 4 GB RAM, 128 GB UFS, A/B, unlocked bootloader, boot image header v3, LineageOS 22.1 before pmOS replaced it.
- Verified facts: `docs/device-info/SUMMARY.md`. Read it before touching device info.
- Partition backups (boot, vendor_boot, dtbo, vbmeta, persist, modemst, fsg, misc, abl + SHA256SUMS): `$HANOIP_BACKUP_DIR/`. They stay out of the repo on purpose.
- Collection of 2026-10-23 (`scripts/collect-device`, already fixed for A/B): `$HANOIP_COLLECTION_DIR/` with identity, kernel (config, dmesg, iomem), slot `b` partitions, `/vendor` firmware (102 MB, proprietary) and the device tree. It contains serial/MAC/IMEI and firmware: **never copy it into the repo**. `.gitignore` covers `*.img` and the collection folders.
- `docs/device-info/android-runtime.txt`, `running.dts` and `running.dtb` are **sanitized** (MACs became `00:00:00:00:00:00`, the serial became `X`); sanitize again before committing if you regenerate them.

## Files

- `kernel/dts/sm7150-motorola-hanoip.dts`: our own DTS (mainline).
- `docs/STATUS.md`: what works, in a table; `docs/MAINLINE.md`: the mainline attempt, its test matrix and commands; `docs/PITFALLS.md`; `docs/HOMELAB.md`.
- `docs/device-info/`: device outputs (getvar, running DTB, Android kernel config).
- `kernel/downstream-patches/`: patches for the cool585 4.14 kernel (loop, `clk.c` for `DEBUG_FS`, `icnss` with BDF/REGDB/`host_cap`).
- `pmaports/`: versioned copy of the `device-motorola-hanoip` and `linux-motorola-hanoip` packages (the live copy is in `$PMAPORTS_DIR`).
- `userspace/modem/`: the notes on the modem/Wi-Fi userspace for 4.14. Its files (`qrtr-ns`, `pd-mapper`, `tqftpserv`, the openrc and udev files) are the `device-motorola-hanoip-modem` subpackage.
- `scripts/`: the replication steps documented in `README.md` (`check-host`, `backup-partitions`, `build-kernel`, `setup-pmaports`, `pmb`, `configure-pmbootstrap`, `build-image`, `flash-rootfs`, `flash-boot`, `setup-usb-net`, `hanoip-ssh`, `reboot-bootloader`, `mkbootimg-kernel`), `check-repo` (**run it before every commit and push**), `flash-boot-ssh` (writes boot over the LAN when the phone is on the Ethernet hub and has no USB link to the PC; root commands through `hanoip-sudo`, transfers limited with `pv -L 1m`, covered by `scripts/test-flash-boot-ssh`; its first real use after the fix was a `DRY_RUN=1` against the phone, not a flash), `setup-console`, `update-apkbuild-sums` (recompute the APKBUILD checksums), the `test-*` regression tests (`check-repo` runs them all; none needs the phone), `mklogo` (rebuilds the `logo` partition, see "Boot logo"), the Wi-Fi investigation helpers (`push-firmware`, `mount-vendor`) and `collect-device` (runs in Termux on Android). They read `.env`; the ones that change something accept `DRY_RUN=1`. `README.md` says exactly which were run end to end and which only in dry-run, so keep it honest when you change them.

## pmOS tools (outside the repo)

- `pmbootstrap` 3.12.1 lives in a venv and is **not on PATH**: `$PMBOOTSTRAP`. Already initialized (`pmbootstrap init`).
- pmaports: `$PMAPORTS_DIR` (local git repo, `origin/main` = official pmaports of 2026-10-13). Device package: `device/testing/device-motorola-hanoip/` (versioned copy in `pmaports/` of this repo).
- Kernel: `$KERNEL_MAINLINE_DIR` (tag `v7.1_rc3` of `sm7150-mainline/linux`, the one pmOS packages). Build in `.output/`. `.../src/linux-6.13.4` and the fuyuki 6.6-rc1 fork in `$HANOIP_SRC_DIR/fuyuki/` also exist.
- U-Boot: `$UBOOT_DIR`.
- `pmbootstrap` asks for the `sudo` password and needs interactive input (not even `!` works). **The user runs it**; hand over ready-made commands and wait for the output.

## pmOS downstream working (2026-10-24)

- **postmarketOS edge boots on its own with SSH** on the downstream kernel (cool585 Cybertron v18, 4.14) with openrc. Root is expanded to 104 GB on `userdata`. Access: `scripts/hanoip-ssh` (uses `HANOIP_USER`, `HANOIP_HOST` and `HANOIP_SSH_KEY` from `.env`; dedicated key without a passphrase, since the user's own key has one and cannot be used non-interactively). `sudo` asks for a password.
- Packages in the local pmaports: `device/downstream/linux-motorola-hanoip` (cool585 source at commit `b92cb6cd`, config from `/proc/config.gz` + `DEVTMPFS`, `DEVTMPFS_MOUNT`, `USB_CONFIGFS_ECM/RNDIS`, `SYSVIPC`, `FHANDLE`; installs `Image.gz` and the base DTB `qcom/sdmmagpie-hanoi-base.dtb`) and `device/testing/device-motorola-hanoip` (`kernel-downstream` subpackage). `pmbootstrap config kernel downstream`, `service_manager openrc`, `ssh_keys True`.
- `deviceinfo`: `header_version 3`, `initfs_compression lz4`, `dtb qcom/sdmmagpie-hanoi-base` (goes in `vendor_boot`; the stock `dtbo` applies the board overlay), `bootimg_custom_args` with base `0`, offsets `0x8000`/`0x1000000`/`0x100`, `dtb_offset 0x1f00000`, `os_version 15.0.0`, `os_patch_level 2025-04`; cmdline with the non-Android options of the stock `vendor_boot`; `rootfs_image_sector_size 4096`.
- With v3, pmOS puts the **initramfs, cmdline and DTB in `vendor_boot`** and only the kernel in `boot.img`. Flash both.
- **Mandatory patch for the 4.14 kernel:** `0001-loop-rescan-partitions-after-block-size-change.patch` (re-read the partition table on `LOOP_SET_BLOCK_SIZE`). Without it, `losetup -P --sector-size 4096` does not create `loopNpX`. With a 512-byte GPT the initramfs `fdisk` cannot find the table (UFS has 4096-byte sectors). Together these two problems prevented mounting the subvolumes.
- Kernel build: tree `$KERNEL_DOWNSTREAM_DIR`, `make O=.output ... DTC=/usr/bin/dtc` (the tree's own `dtc` built with clang 23 segfaults), then `pmbootstrap build --envkernel linux-motorola-hanoip` (without activating envkernel).
- **Motorola's fastboot refuses to flash `userdata`** (`flash permission denied`). Flash the rootfs through the Lineage recovery: restore the stock `vendor_boot_b`, `fastboot reboot recovery`, Enable ADB, `adb exec-in "dd of=/dev/block/by-name/userdata bs=4M" < motorola-hanoip.img`, and verify the hash by reading it back. Writing over the initramfs USB network (`nc`) froze the network midway; do not use it.
- **Firewall solved (24/10):** nftables built into the kernel (`NF_TABLES`, `NF_TABLES_INET/IPV4/IPV6`, `NFT_CT`, `NFT_COUNTER`, `NFT_NAT`, `NFT_MASQ`, `NFT_REJECT*`, `NFT_LIMIT`, `NFT_LOG`, `NFT_CHAIN_NAT_IPV4`) and **the set backends** `NFT_SET_HASH`, `NFT_SET_RBTREE`, `NFT_SET_BITMAP` (without them rules with `{ ... }` fail with "Not supported"). No modules: the kernel package does not install modules, so everything is `=y`. Config in `linux-motorola-hanoip/config-motorola-hanoip.aarch64` (`pkgrel=2`). The `51_usb_inet.nft` rule allows everything coming in over USB.
- Updating only the kernel: `scripts/mkbootimg-kernel` (the pmOS v3 `boot.img` is just the kernel), test with `fastboot boot`, then `fastboot flash boot_b`.
- Pending: none from the 2026-10-30 list; zram works since 2026-11-01 (see "Zram swap" below) and `systemd-tmpfiles`/`sysusers` are harmless on 4.14.
- **Large transfers over the USB (NCM) network bring the device network down** (ARP `INCOMPLETE`, only a reboot recovers it). Limit with `pv -L 1m` (69 MB went through that way); `scripts/push-firmware` does this.
- Rebooting to the bootloader without buttons: `scripts/reboot-bootloader` (the `reboot(RESTART2, "bootloader")` syscall).
- Without `FW_LOADER_USER_HELPER_FALLBACK`, boot-to-SSH drops from ~3 min to seconds (every missing firmware file cost 60 s).

## Modem and Wi-Fi (works since 2026-10-30)

Details, files and build in `userspace/modem/README.md`. **Solved on 2026-10-30:** the modem firmware reads SMEM item 134 (`mmi_unit_info`), written by Motorola's `mmi_info` driver, which our config had off (`CONFIG_MMI_INFO`, which also needs `CONFIG_MMI_ANNOTATE`; the stock `hanoip_defconfig` has both). With them `icnss` reaches `FW_READY` and `wlan0` associates through NetworkManager, WPA3 included. `hanoip-modem` is now in the `default` runlevel. Summary of the investigation before that:
- Kernel with `QCA_CLD_WLAN=y` and `FW_LOADER_USER_HELPER_FALLBACK` off: the package `linux-motorola-hanoip` then was `pkgrel=3` (it is at 12 now) with exactly the config and patches `0001`-`0003` of test kernel #10 and correct `sha512sums` (the old checksum was stale), but it was never built by pmbootstrap itself, only through `scripts/build-kernel` + `--envkernel`; tested only with `fastboot boot` (`$HANOIP_TEST_DIR/pmos-wlan/boot-wlan.img`). `boot_b` still holds build #4, without WLAN.
- On the device (before 2026-11-01 by hand, now from the `device-motorola-hanoip-modem` subpackage): Alpine's `rmtfs` (read-only, `-r`); `qrtr-ns` v1.0, `pd-mapper` and `tqftpserv` with patches; the udev and openrc files. Still from the phone itself: firmware in `/lib/firmware` and `/var/lib/tqftpserv` copied from `persist` (ro,noload).
- Requirements found: a userspace QRTR name server; remoteproc fallback to `/lib/firmware`; `fsg` → `fsg_b` link (without it, `rmts_get_buffer api failed`); IPA up (`echo 1 > /dev/ipa`) and ready (`rmnet_ipa0`) **before** the modem; `restart_level` set to `RELATED`.
- Result: modem `ONLINE`, `wlan_pd` comes up and WLFW connects, but the Wi-Fi firmware crashes 0.7 s later (`early crash indication`, `EX:kernel:0x0:tmr_slave1:0x1d1`), in a loop, before `FW_READY` and without ever asking for `bdwlan`. DT, IPA order and `/readwrite` are already ruled out. (That crash was the missing SMEM item; see above.) Every test needs a clean boot (the modem does not restart well within the same session).
- Test kernel #6 (`$HANOIP_TEST_DIR/pmos-wlan/boot-wlan-debugfs.img`) enables `DEBUG_FS` (needs patch `kernel/downstream-patches/0002-...`; previous config in `.output/.config.pre-debugfs`). It showed that the `icnss` QMI handshake finishes without errors (`board_id 0xff`, fw `WLAN.HL.3.2.2-00947`) and the firmware crashes by itself about 650 ms later. Details in the modem README.
- 2026-10-24 (afternoon): `icnss` now sends `host_cap`, REGDB and BDF like `cnss-daemon` (patch `0003`, test kernel #10 `$HANOIP_TEST_DIR/pmos-wlan/boot-wlan-regdb.img`). The firmware accepts everything and **still crashes**. Details and discarded hypotheses in the modem README. Patches `0002` and `0003` are in `kernel/downstream-patches/` and in the pmaports kernel package (the copies in `pmaports/device/downstream/linux-motorola-hanoip/` must stay identical to the ones in `kernel/downstream-patches/`; if you change one, change both and recompute `sha512sums`).
- Never use `pkill -f <text>` inside `ssh ... 'sudo sh -c "..."'`: it matches the command line itself and kills the session (it happened twice). Keep the PID with `$!`.

## Screen console and boot log (2026-10-24)

The screen used to stay on the Motorola logo for the whole boot. What was found and done:
- The **ABL rewrites every `console=` on the command line to `console=null`** (checked with `console=ttyMSM0` in vendor_boot and `console=tty0` in the boot.img header: both arrive as `console=null`). `ignore_loglevel` and `fbcon=` pass through. The DTB only contributes `quiet rcupdate.rcu_expedited=1 rcu_nocbs=0-7 noirqdebug kpti=off mitigations=off`. So the kernel got no console at all. Patch `0004` makes `console=null` mean `tty0`.
- **The MSM fbdev emulation cannot work** with this downstream SDE driver: `msm_fbdev.c` asks for an iova with `priv->kms->aspace`, which SDE never fills (it keeps `sde_kms->aspace[domain]`), hence `failed to get buffer obj iova: -22`. Not worth fixing: the first fbdev modeset would also have to pass the SDE pipeline.
- Patch `0005` adds `hanoip-splashfb`: a plain fbdev on the `cont_splash_region` (`0x9c000000`, 1080x2460, 32 bpp, stride 4320, **a8r8g8b8 / BGRA bytes**, found by reading the buffer) that the bootloader leaves scanning out. It maps the pages write-combined with `vmap` because that region is RAM without `no-map`, which arm64 refuses to `ioremap` (so `simplefb` cannot be used). It does not touch the display pipeline, and only registers if the reserved-memory node exists. fbcon takes it over at 0.35 s: 90x111 characters with the 12x22 Sun font (the largest in this tree; no Terminus 16x32 in 4.14 here). The raw buffer is in debugfs (`/sys/kernel/debug/hanoip_splashfb`): render it with PIL (`Image.frombuffer('RGBA',(1080,2460),data,'raw','BGRA',4320,1)`) to see exactly what is on the screen without a camera.
- Config: `FRAMEBUFFER_CONSOLE`, `FONTS`, `FONT_SUN12x22`, `FONT_10x18`, `FB_HANOIP_SPLASH`; `DRM_FBDEV_EMULATION` off (it only logs the iova error). `scripts/config -e FONT_SUN12x22` does not work (lowercase x): edit `.config` and run `olddefconfig`.
- Command line (in `scripts/mkbootimg-kernel` and `deviceinfo`): `ignore_loglevel fbcon=font:SUN12x22`. `ignore_loglevel` shows the whole boot log but also every `[signal] ... send death sig` line the Motorola kernel prints for each signal, which scribbles over the login prompt, so `hanoip-console.start` (installed in `/etc/local.d` by the device package, or by `scripts/setup-console`) switches it off and sets `dmesg -n 4` at the end of boot. Checked by rendering the buffer before and after.
- State after the framebuffer works: OpenRC boot output (coloured `[ ok ]`), then `Welcome to Nura! ... motorola-hanoip login:` on tty1. Still noisy in that log: `systemd-sysusers`/`tmpfiles` fail on 4.14 ("Failed to chase and open directory").
- **A/B retry counter (found 2026-10-24, important for a server):** each boot of a slot that was never marked successful costs one retry; after ~7 the ABL sets `unbootable=yes` on it and switches the active slot (here to `a`, which holds the old Lineage `boot_a`/`vendor_boot_a`, so nothing useful boots and the phone drops to the bootloader). Android marks the slot successful; pmOS does not. Seen as `fastboot getvar slot-retry-count:b` = 0, `slot-unbootable:b` = yes, `slot-successful:b` = no, `current-slot` = a, after a day of reboots. The fix is the `qbootctl` OpenRC service, which runs `qbootctl -m` at every boot: the device package now depends on `soc-qcom-qbootctl` (as `device-qcom-sm7150` does). A phone installed before that needs it installed by hand: `apk add soc-qcom-qbootctl` (packages `qbootctl`, `qbootctl-openrc` from Alpine edge community; `soc-qcom-qbootctl`, `-openrc` from the pmOS repo, which can be installed offline with `apk add --no-network`), then `qbootctl -m`. On the phone flashed before the dependency existed, `soc-qcom-qbootctl` (signed by the pmOS repo) is rejected as UNTRUSTED because its key is not installed, so install only the two Alpine packages (`qbootctl`, `qbootctl-openrc`) and run `rc-update add qbootctl default`; that is what was done on 2026-10-24. Verified end to end: after `fastboot set_active b` (flags `successful=no`, `retry=7`) a plain reboot left slot b `successful=yes` with no manual step. OpenRC lists the service as `crashed` (it runs one command and exits instead of daemonizing); that is cosmetic, and the boot log shows `SLOT _b: Marked boot successful`. Since commit `38c9a70` the device package runs `qbootctl -m` from `/etc/local.d/` instead (its post-install takes the `qbootctl` service out of `default`), so the `local` service must stay in `default`.
- Recovery when it happens: `fastboot set_active b` (restores retries and clears `unbootable`; the user allowed it, see the working rules), then `fastboot reboot`. With slot `a` active `fastboot boot` of pmOS images does not work either, because vendor_boot comes from the active slot.
- **Open: not yet seen by eye** (only through the scanout buffer).

## Boot test results (`fastboot boot`, nothing flashed)

- **First boot with signs of life (2026-10-24), downstream path:** header **v3** + stock `vendor_boot` and `dtbo` (slot `b`) + Cybertron kernel (stock or rebuilt) + own ramdisk. The device brought up the **NCM** USB gadget and answered ping at `172.16.42.1`.
- **pmOS initramfs runs (2026-10-24):** rebuilt downstream kernel + pmOS initramfs recompressed as LZ4 legacy + `pmos.debug-shell`, in v3 with stock `vendor_boot`/`dtbo`: ping in 20 s and a shell on `telnet 172.16.42.1 23`. UFS ok (104 partitions), `a600000.dwc3` ok, 3.6 GB RAM free, no `wlan0` yet. Image: `$HANOIP_TEST_DIR/downstream/boot-downstream-pmos-lz4.img`. The ABL cmdline includes the serial and MACs: do not copy its output into the repo.
- **The ramdisk must be LZ4 legacy** (`lz4 -l`, magic `02214c18`), like the stock ones. With gzip or zstd the device stalls on the Motorola logo, with no USB and no reboot. pmOS mkinitfs produces zstd by default: use `deviceinfo_initfs_compression="lz4"` (check that it produces legacy).
- Own test initramfs: `$HANOIP_TEST_DIR/downstream/root/` (**static** busybox, Alpine's `busybox.static`; the dynamic musl busybox makes init die). `init-reboot` (static C) reboots into recovery with `reboot(RESTART2, "recovery")` and proves that init ran.
- On the PC: NetworkManager connection `hanoip-usb` with `172.16.42.2/24` on the USB interface (created with `nmcli`, no sudo). The interface showed up as `enp5s0f3u1` (depends on the USB port).
- Rebuilt downstream kernel: `$KERNEL_DOWNSTREAM_DIR/out/` with the `/proc/config.gz` config + `DEVTMPFS`, `DEVTMPFS_MOUNT`, `USB_CONFIGFS_ECM`, `USB_CONFIGFS_RNDIS`, `SYSVIPC`, `FHANDLE`. With the host's clang 23 you need `HOSTCC="clang -Wno-error=incompatible-pointer-types ..."` and `KCFLAGS="-Wno-error ..."` (clang 16+ turns those warnings into errors). The stock kernel has **no** `DEVTMPFS` (pmOS requires it).

- **Finding of 2026-10-24: the ABL only runs images with header v3.** Test H3 (a kernel whose first instruction is `PSCI SYSTEM_OFF`): with **v0** the device reboots in ~2 s (the kernel never runs); with **v3** it powers off (charging screen). All the v0 tests in the matrix were invalid because of this, and the "reset in ~2 s" symptoms came from the ABL, not from the kernel.
- With v3 the DTB comes from `vendor_boot` (the stock one has 1 DTB, a 1.6 KB vendor ramdisk and the cmdline; the Lineage recovery lives in the `boot` ramdisk). For mainline: generate a v3 `vendor_boot` with our DTB using the same parameters as the stock one (`unpack_bootimg --format mkbootimg` on `vendor_boot_b.img`: pagesize 4096, base 0, kernel `0x8000`, ramdisk `0x1000000`, tags `0x100`, dtb `0x1f00000`).
- **Slot `a` is no good for tests:** even with stock `vendor_boot_a` and `dtbo_a`, H3 in v3 does not run on it (the device falls back to the slot `b` Lineage). The custom `vendor_boot` tests done on slot `a` on 24/10 (our DTB, empty or stock ramdisk, `dtbo` with an empty overlay) are **invalid**; repeat them on slot `b`.
- Android confirmed through `getprop` (24/10): **LineageOS 22.1, Android 15** (`lineage_hanoip-userdebug 15`), slot `b`.
- In the ABL, the base DTB of the stock `vendor_boot` has `board-id <0 0>` and `qcom,msm-name`; the board's `board-id` (`<0x4c 0xb200>`) comes from one of the 3 overlays in `dtbo` (the others are `0xb100` and `0xa100`). `$HANOIP_TEST_DIR/v3/dtbo-hanoip-empty.img` is a valid `dtbo` with an empty overlay for `<0x4c 0xb200>`.
- Test images: `$HANOIP_TEST_DIR/v3/` (`vendor_boot-hanoip.img`, `boot-debug-v3.img`). Diagnostic tests (loop at the entry point, loop in `start_kernel`, `SYSTEM_OFF`) in `$HANOIP_TEST_DIR/clkignore/`.

- Kernel 6.6.0-rc1-sm7150 + our DTS + test initramfs: the device resets and no USB gadget appears.
- U-Boot (sm7150-mainline/u-boot, sdm845-based branch) + our DTB: resets, no fastboot gadget.
- Control with the stock `boot_b.img`: Android boots (USB 22b8:2e82), then slows down and reboots by itself. The reset is **not specific to our images**.
- Full matrix (12 tests) in `docs/MAINLINE.md`. **All** variations through the official pmOS flow failed the same way: kernels 6.6, 6.13.4 and 7.1_rc3 (pmOS config, `EFI_ZBOOT=y`), header v0 + appended DTB and v3, original and zeroed `dtbo`, `pmbootstrap flasher boot`, U-Boot. `172.16.42.x` and the USB gadget never showed up. Image format and `dtbo` alone do not explain it.
- With header v3, the ABL uses the DTB/cmdline/ramdisk of the stock `vendor_boot` (which DTB the kernel receives is unverified); with v0 the stock `dtbo` corrupts the appended DTB unless it is zeroed. Both combinations were tested.
- Unconfirmed hypotheses: a hang before pstore/USB/framebuffer (watchdog, reserved memory, DTB handed over by the ABL); the ABL choosing the DTB by `qcom,board-id`/`msm-id` and rejecting ours.

## pstore

- Access: `adb shell su -mm -c ...` (KernelSU; plain `su` gets permission denied on `/sys/fs/pstore`).
- `dmesg-ramoops-0.enc.z` is encrypted by Motorola and unreadable. `pmsg-ramoops-0` only has Android logcat.
- No marker from our kernel ever appeared. Do not rely on pstore: use a visible console (UART) or a logger on an unencrypted partition.
- The stock Android **consumes** the records when it boots. Raw RAM does not work either: the stock kernel has no `/dev/mem`, `/dev/kmem` or `/proc/kcore`, and `/proc/iomem` is denied.
- There is no dedicated `recovery` partition (only `boot_*` and `vendor_boot_*`; the recovery lives in the ramdisk). On 2026-10-18 `fastboot reboot recovery` caused a bootloop (cause unproven) and a TWRP image for Android 11 (a valid Android boot image) **did not boot** with `fastboot boot`.
- The recovery is **LineageOS 22.1**'s (`lineage_hanoip-userdebug 15`), and `vendor_boot_b` equals the old backup: the installed Android is probably LineageOS 22.1 (Android 15) with the Cybertron kernel, not the stock Android 12 (the "Android 12" in `fastboot getvar` is stale bootloader information). Confirm with `getprop` on Android.
- That recovery uses the slot's `dtbo`: with `dtbo_b` zeroed it does not come up (this was the cause of the 18/10 bootloop). Restore `dtbo_b` before `fastboot reboot recovery`.
- Reading pstore in the recovery works: adb stays `unauthorized` until you enable **Advanced > Enable ADB** in the menu and restart the adb server on the PC; after that it is root. The recovery kernel has `CONFIG_PSTORE{,_CONSOLE,_PMSG,_RAM}=y`, ramoops at `0xaf000000`, size `0xbf800`, 256 KB console and pmsg, `ecc=0`: the console zone matches the one in our DTS.
- Test of 23/10 (kernel 7.1 zboot): `console-ramoops-0` in the recovery was still from the previous 4.14 kernel (retained RAM, with a few corrupted bits). Our kernel never initialized ramoops, consistent with the ABL being unable to load the zboot.
- **Since 2026-10-23, `adb reboot recovery` enters a LineageOS recovery** (reported by the user). Unverified: how it was installed, its adb access and whether it has `CONFIG_PSTORE_*`. It is the guide's way to read the log: after a failed mainline `fastboot boot`, reboot straight into that recovery (not into Android, which consumes pstore) and read `/sys/fs/pstore/dmesg-ramoops-0`.

## Findings of the previous session (2026-10-18)

- Tapping bootloader > Start dropped the device into the **stock recovery** (USB `18d1:d001`, adb `unauthorized`, fastboot unresponsive). *Reboot system now* in the recovery took it back to Android (slot `_b`, `boot_completed=1`, bootreason `reboot,userrequested,recovery`).
- `dtbo` does **not** contain the recovery (it is only a DT overlay; the recovery lives in the boot/vendor_boot ramdisk). `dtbo_a` and `dtbo_b` match the backups (equal hashes), so they were not the cause.
- Current `misc`: first 16 KB all zeros, no pending command. The `misc` backup starts with `bootonce-bootloader`. The hash differs only because of that. **Do not write the `misc` backup back as it is** (it would drop the device into the bootloader once); zeroing those bytes is safer.
- The cause of the drop into the recovery is **unproven**. Hypothesis: a BCB with a pending recovery command after the tests and the spontaneous reboot. The recovery reboot cleared `misc`, so it cannot be confirmed.
- If the in-use slot's `dtbo` is zeroed, that slot's Android does not boot: restore it before `fastboot continue`.

## pmOS flow: pitfalls already solved (2026-10-18)

Moved to [`docs/PITFALLS.md`](docs/PITFALLS.md), section "The pmOS flow".

## UART

- Stock serial console (`ttyMSM0`, 115200 8N1): GPIO44 (TX) and GPIO45 (RX), function `qup12`, **1.8 V**.
- The user has **no physical access** to the board, so UART is ruled out for now.
- Our DTS uses `serial0 = &uart8` (inherited from sweet). It is **not confirmed** that this matches GPIO44/45; check before counting on UART on mainline.

## Current state

Active slot `b`. **Lineage was replaced by pmOS** (the user's choice on 24/10): `userdata` = pmOS rootfs (hash verified), `vendor_boot_b` = pmOS `vendor_boot`. `boot_b` = pmOS `boot.img` (flashed on 24/10): **pmOS boots on its own** (SSH a few seconds after the bootloader hands over). `dtbo_a/b` and `vendor_boot_a` match the backups. Factory backups remain in `$HANOIP_BACKUP_DIR/`.

## Next steps

1. Update the kernel on the device: new `boot.img` → `fastboot flash boot_b ...`; initramfs/cmdline/DTB changes → also `fastboot flash vendor_boot_b ...`.
2. (done 24/10) `boot_b` flashed with the firewall kernel (build #4): autonomous boot with `nftables` active.
3. (done 30/10 and 01/11) Wi-Fi works; its userspace ships in the device package (`device-motorola-hanoip-modem`, issue #10).
4. Server tuning: whatever services the user wants to run (zram is done). `sudo` asks for a password; `scripts/hanoip-sudo` supplies it from `.env`.
5. Repository: public on GitHub; open problems live in its issues (roadmap: issue #20).
6. Mainline (long term): v3 `vendor_boot` with our own DTB on slot `b` (the slot `a` tests do not count). Mainline Wi-Fi uses `ath10k`, which works on sweet/sunfish with this same chip.
7. Battery cycle count: done on 2026-11-01 (patch `0007`, `scripts/restore-cycle-counts`, see "Battery cycle count" below). Issue #5.

## Tela apagada (modo servidor)

Moved, translated, to [`docs/HOMELAB.md`](docs/HOMELAB.md), section "The screen".

## Boot logo (2026-10-31)

ABL draws its screens from the `logo_a`/`logo_b` partitions (32 MiB, `MotoLogo` container of
RLE `MotoRun` images, format in `scripts/mklogo`). `logo_boot` is the Motorola logo (1080x2460);
`logo_unlocked` (1080x1080) and `orange1`/`orange2` (1080x2340) are the unlocked-bootloader warnings.
`scripts/mklogo` swaps those four for one picture, centred, and keeps every other image (fastboot,
charging, recovery screens) byte for byte. The original is `logo_a.img` in `$HANOIP_BACKUP_DIR`
(both slots were identical). Written over SSH with `dd` to both slots on 2026-10-31 (Tux on black).
ABL may still print its own text (`OS Fingerprint`) over the orange screens and wait on them.
To restore: `dd` the backup back to both partitions, or `fastboot flash logo_b logo_a.img`.

## Battery percentage: the QG fuel gauge needs a userspace daemon (2026-10-28)

The PM6150 fuel gauge driver (`qpnp-qg`) does not compute the state of charge after boot. At boot it sets it once, from the value saved in the PMIC (SDAM) when that is recent, or from the power-on OCV looked up in the battery profile. After that it only hands voltage and current samples to userspace through `/dev/qg`, about once a minute, and waits for userspace to write the state of charge back. On Android a proprietary daemon does it. Without one, `capacity` never moves.

What that caused (2026-10-26 to 2026-10-28): `capacity` read 100 % for days while the battery drained (3.69 V under load). The charge limit waited for 60 % that never came, the phone ran on battery until it died, the PMIC lost SDAM (learned capacity and the cycle counter went back to design values and 0), and after the next boot `capacity` stayed at 1 % while charging at 3 A.

`hanoip-qgd` (device package, OpenRC, on by default) is the replacement. It is one Rust file, `hanoip-qgd.rs`, built with `rustc` alone (std only, no cargo or crates); it was Python until 2026-11-01, with the same logic:
- It reads `struct qg_kernel_data` from `/dev/qg` and counts the charge in the samples (µA × count × interval ms / 3.6e9 = mAh), over the profile's FCC (6174 mAh at 25 °C, from `BPIOCXFCC` on `/dev/qg_battery`), scaled by the learned `charge_full`.
- Below 0.5 A it pulls the count toward the profile's SOC-OCV table (`BPIOCXSOC`, OCV ≈ V + I × ESR), 2 % of the gap per batch; a PMIC rest measurement (`QG_GOOD_OCV_UV`) pulls 50 %. A `Full` charger status sets 100 %.
- It writes `QG_SYS_SOC`, `QG_CC_SOC` and `QG_BATT_SOC` (0-10000) back. The kernel ramps `capacity` toward it 1 % at a time and saves it to SDAM, so the next boot starts from it.
- Where it starts: the value in `/run/hanoip-qgd.soc` after a restart, the kernel's boot value if it starts within 5 minutes of boot, otherwise an OCV estimate (rough while charging: it read 51 % when the charge since boot gave 29 %).
- `scripts/test-qgd` runs the tests in `hanoip-qgd.rs` (`rustc --test`): the arithmetic and the struct layout (412 and 144 bytes), without the phone.
- On the phone since 2026-11-01 (release `v0.1.3`; built with `scripts/pmb build --force device-motorola-hanoip` after `scripts/setup-pmaports`, copied over and installed with `apk add --allow-untrusted --no-network`): about 1 MB RSS against 7.7 MB for the Python one, and it resumed from `/run/hanoip-qgd.soc` and kept writing batches. The Python version is kept on the phone as `/var/lib/hanoip/hanoip-qgd.py`; to go back, copy it over `/usr/bin/hanoip-qgd` and `rc-service hanoip-qgd restart`.

**`hanoip-status` and the Telegram bot.** `hanoip-status` prints one line per item, in this order: `Server` (gateway ping, then `1.1.1.1` and its ping), the default link's rate, `CPU` (busy, clock range of the two clusters, hottest core), `GPU` (busy, clock, temperature, on/off from the kgsl `runtime_status`), `RAM` and `ROM` (used %, used/total GB, and the `ddr-usr` and `nvm-therm-adc` temperatures), `Battery` (%, V, cycles, °C), the battery's own power with charging and `bypass`, `Energy drain` (what the phone takes, from the cable or the battery) and `Body` (`quiet_therm`). `hanoip-status -h` says what each line is and where it is read. The bot (`hanoip-bot`, Rust since 2026-11-01, issue #22) answers `/up`, `/status`, `/status -h`, `/status -t=MIN -g=MIN`, `/stop` and `/notes` (which lists them, in Portuguese, with what each does); `-h` is a fixed argument, nothing from a message reaches a shell. `scripts/test-status` runs the script on a fake `/sys`; `HANOIP_SYS_DIR` and `HANOIP_PING_HOST` exist for that. The GPU temperature uses the `gpuss-*` zones because the kgsl `temp` file reads 0.

**SSH only over USB and the tailnet (2026-11-01).** pmOS's `50_sshd.nft` (package `postmarketos-config-nftables`) accepts port 22 from every interface, so the phone also answered SSH on Ethernet and Wi-Fi. The device package installs `/etc/nftables.d/02_hanoip-ssh.nft`, which loads first, accepts port 22 from `usb*` and `tailscale0` and drops it from anywhere else. Open sessions keep working (`ct state established` comes first). On the live phone the rule was inserted with `nft insert rule` / `replace rule` instead of reloading `/etc/nftables.nft`, because `flush ruleset` would also wipe Tailscale's own tables; the next boot loads the file. Checked: from the PC, port 22 answers on the tailnet address and no longer on the LAN one. Not checked: the USB path (no cable at the time). `scripts/test-firewall` covers the syntax and the order. Any new device (a phone with Termux, say) must reach the phone over Tailscale and have its public key in `~/.ssh/authorized_keys`; keys only, password login stays off.

**Kernel batch: btrfs, containers, watchdog (2026-11-01, issues #19 and #4).** `scripts/test-kernel-config` covers every option below.
- **btrfs** (`BTRFS_FS`, its ACLs, with the `RAID6_PQ` and `XOR_BLOCKS` they select) did not compile: this tree keeps the inode times in `struct timespec64` and `fs/btrfs` still declared `struct timespec` in two places. Patch `0009` is the change upstream made. Tested on the phone with a 600 MB image on a loop device and `btrfs-progs` 6.17 (newer than the kernel): the default `mkfs` features (`incompat_flags 0x361`) mount, `compress=zstd`, `zlib` and `lzo` all work, `space_cache=v2` is used, a scrub finishes and `btrfs device stats` is all zeros. Not done: the NAS disk was not attached, so the mount at boot with `nofail` and a scrub of the real disk are still open in #19.
- **Containers**: `USER_NS`, `PID_NS`, `CGROUP_PIDS`, `CGROUP_DEVICE`, `POSIX_MQUEUE`, `NETFILTER_XT_MATCH_ADDRTYPE`, `IP6_NF_TARGET_MASQUERADE`, `BLK_DEV_THROTTLING`, `MACVLAN` and `BRIDGE_NETFILTER` are on. The Moby `check-config.sh` was read as text (its lists were not executed) and compared with the final config: required options 27 of 33 before, 32 of 33 now; the one left, `NETFILTER_XT_MATCH_IPVS`, needs `IP_VS` and is for swarm. `CFS_BANDWIDTH` cannot be on with `SCHED_WALT`. Tested on the phone: a container with `crun` and a busybox rootfs ran with its own PID namespace (`pid=1`), and its `pids` cgroup stopped the shell at the limit of 12 ("can't fork: Resource temporarily unavailable"). The `runc` in Alpine edge panics here (`at least one candidate /proc/thread-self path should work`, from its libpathrs, the same family as the `openat2` problem), so use `crun`; Docker or Podman bring their own runc and were not tried. `USER_NS` also lets unprivileged users create namespaces; the phone is behind the firewall, so it was accepted.
- **br_netfilter is built in, not a module**, so nothing has to order its loading before Docker. When it was a module, `modprobe br_netfilter` failed with `Required key not available`; that was not specific to it, see the next item.
- **Kernel modules did not load at all; fixed (patch `0010`, issue #24).** `load_module()` ORed `MODULE_INIT_IGNORE_MODVERSIONS` and `MODULE_INIT_IGNORE_VERMAGIC` into the caller's flags (a `//FIXME` of the vendor tree, there for prebuilt modules from another build) before anything else. With `MODULE_SIG_FORCE=y` and `MODULE_FORCE_LOAD` off that refused every module in two steps: `module_sig_check()` verifies a signature only when `flags == 0`, so it never verified and its initial `-ENOKEY` stood (`Required key not available`, silent, for a signature that was valid and made by the kernel's own key), and, once that was out of the way, `check_modinfo()` turns the vermagic check into `try_to_force_load()` when `IGNORE_VERMAGIC` is set, which returns `-ENOEXEC` without `MODULE_FORCE_LOAD` (`Exec format error`). Patch 0010 removes the two forced flags; every module of this kernel is built with it, so the stock checks pass. Checked on the phone: `finit_module` of `lcd.ko` returned 0, `modprobe rdbg` loaded, `rmmod` unloaded both, `tainted` unchanged. Finding it took a throwaway build that returned a different errno at each failure point, because this kernel's log buffer does not keep what the kernel prints after boot: writing to `/dev/kmsg` returns success and the line never shows in `dmesg`, whatever the console loglevel. So an empty `dmesg` after a failure proves nothing here. The module tree must come from the same build as the running kernel (`scripts/push-modules` checks the release, not the build).
- **Watchdog**: `WATCHDOG` and `SOFT_WATCHDOG` give `/dev/watchdog`. `busybox watchdog -T 10 -t 60 /dev/watchdog` (timeout 10 s, never fed in time) restarted the phone: it stopped answering after about 15 s and was back about 45 s after the start, uptime reset, services up, slot b successful, the PMIC logged a hard reset. A software watchdog only catches a hang of userspace (or of a kernel that still runs timers); nothing here feeds it yet, which is the next step of #17. A flash of `boot_b` also needs `scripts/push-modules` only for the module tree; with `br_netfilter` built in, nothing that matters for containers is a module.

**Zram swap (2026-11-01, issue #8).** `postmarketos-zram-swap` never started on this kernel, for three reasons, all found by running its `zramstart` by hand: (1) it asks for zstd and zram offers only what the crypto API has, while `CONFIG_CRYPTO_ZSTD` was off even though the tree has `crypto/zstd.c` and `zcomp.c` lists it: now on (`ZSTD_COMPRESS`, `ZSTD_DECOMPRESS` and `XXHASH` come with it); (2) it runs `modprobe zram` under `set -e`, and the kernel package installed no `/lib/modules`, so `modprobe` failed with zram built in: the package now installs the module tree (10 modules, `modules.builtin`, `modules.dep`, run through `depmod`; kbuild's `modules_install` could not be used because pmbootstrap `--envkernel` hands the source tree to the build user read-only); (3) it sets `vm.swappiness=180` and the kernel rejected anything over 100: patch `0008` raises the limit to 200 without turning on `CONFIG_OPLUS_MM_HACKS`, which also changes direct reclaim (`file_prio` is `200 - swappiness`, so both priorities stay non-negative). `scripts/test-kernel-config` fails while any of the three is missing. The default of `zramstart` is already zstd, so `deviceinfo` is untouched; to change it set `deviceinfo_zram_swap_algo` (and `deviceinfo_zram_swap_pct` for the size, 150 % of RAM by default, 5.3 GB here).

Result on the phone: `/dev/zram0` zstd, 5.3 GB, priority 300 (above the 1 GB swapfile), `swappiness=180`, `page-cluster=0`, `min_free_kbytes=100000`, service `started`, and the same after an unattended reboot. `scripts/push-modules` copies the module tree to a phone that runs the matching kernel (a flash of `boot_b` does not carry it; a fresh image gets it from the kernel package). Measured with one 200 MiB sample of real files (binaries, libraries, text) written and read through `dd` on temporary zram devices, one stream, so it says nothing about contention: lzo 1.66x, 185 MiB/s write, 571 MiB/s read; lz4 1.65x, 175-189 and 625-690; zstd 2.24x, 34 and 222. zstd packs about 35 % more into the same RAM and costs about 5x the compression time and 3x the decompression time of lz4. The kernel's zstd runs at a fixed level 3, and lz4's acceleration is not exposed in 4.14, so a faster lz4 would need a kernel change; not done, because zstd was available. Not checked: the swap under real memory pressure (nothing was pushed into it), and what zstd costs the CPU there.

**`systemd-tmpfiles` and `systemd-sysusers` on 4.14 (checked 2026-11-01, issue #16).** Both use `openat2` (Linux 5.6+), so they cannot open their `.d` directories; run by hand they print "Failed to chase and open directory ... ignoring" and do nothing. The device package's post-install already takes their services out of every runlevel, and the boot log has no error from them. The question was whether anything they would create is missing, so every entry of the installed `sysusers.d` (2 files: users and groups) and `tmpfiles.d` (9 files: directories, files, links, without the `%` specifiers) was looked up on the phone: all exist except `/tmp/.font-unix`, the X11 font-socket directory, which a headless server does not use. Package triggers that call them (`apk add` prints no error) have the same effect, none. If a package that needs a user or directory created this way is installed later, create it by hand or have the device package do it. Not checked: entries with specifiers, and the `z`/`Z`/`e`/`x` lines (they set permissions or clean up, they create nothing).

**Tailscale goes through a relay when the PC is on another network (found 2026-11-01).** On the same LAN `tailscale ping` is direct (`via 192.168.10.244:41641 in 2ms`) and the SSH-only-over-USB-and-tailnet rule is not involved: it blocks TCP 22 on other interfaces, and UDP 41641 (what Tailscale needs for the direct path) is accepted on every interface. When the PC sat on the Wi-Fi of another network it fell back to the DERP relay (`DERP(sao)`, 40-150 ms) and long transfers dropped (`flash-boot-ssh` needed three tries; it wrote nothing on the failed ones). The cause on the PC side is Cloudflare WARP: `ip route get <phone public IP>` goes out `dev CloudflareWARP` (table 65743), because WARP's policy rule (priority 5209) comes before Tailscale's own (5210, fwmark `0x80000` to the main table), and `tailscale netcheck` on the PC said `UDP: false`. The phone's side is fine (`UDP: true`, public IPv4, `MappingVariesByDestIP: false`). Decision: WARP is on only for the university Wi-Fi, so it is paused by hand when working with the phone off the LAN (`warp-cli disconnect`, then `warp-cli connect`); no routing rule was added, because a rule that lets Tailscale bypass WARP could stop Tailscale from reaching the relay on a network that filters it. Over a relay keep transfers short: `hanoip-ssh` gives up after about 30 s of silence (`ServerAliveInterval=10`, three tries), and nothing resumes a copy. Put the phone's Tailscale address in `HANOIP_HOST` in `.env` while the USB cable is out.

**The Telegram bot in Rust, and no python3 on the phone (2026-11-01, issue #22).** `hanoip-bot.rs` is one std-only file, built with `rustc` like the gauge daemon. Rust's standard library has no TLS, so every request goes through `curl`: the URL (which holds the token) and the form fields are written to curl's standard input as a config file (`curl -K -`), so the token is never in an argument list or in `ps` (checked on the phone while it ran: the process was `curl -K -`). The text of a message is quoted for that config (`\\`, `\"`, newline, tab; other control characters become spaces), and a test tries a text that would start a new config line. A small JSON reader (depth-limited, with `\u` escapes and surrogate pairs) replaces `json`. Same commands, owner check and messages as the Python bot; the messages stay in Portuguese. The error name after "erro ao rodar hanoip-status:" is now Rust's (`NotFound`, `TimedOut`) instead of Python's (`FileNotFoundError`). `HANOIP_API` (the API base, default `https://api.telegram.org`), `HANOIP_CURL`, `HANOIP_BOT_ENV` and `HANOIP_STATUS_CMD` exist for `scripts/test-bot`, which runs the unit tests inside the file and then the real binary and the real `curl` against a fake Telegram on localhost: the text arrives byte for byte, a stranger's `/up` is ignored, the owner's is answered, the offset moves past an update without a message, and a network error does not print the token. The device package no longer depends on `python3` but on `curl`; the last other use of Python on the phone, `scripts/reboot-bootloader`, now calls `hanoip-reboot-bootloader`, a Rust helper for `reboot(2)` with `"bootloader"` (it refuses to build on anything but aarch64, because the syscall number is arm64's). `scripts/test-apkbuild-depends` fails if `python3` is in `depends` with no Python script shipped. On the phone `python3` is still installed (other packages may use it); only the package stopped needing it. Checked on the phone: `hanoip-bot --alert` returned 0 and the service ran a minute with no `getUpdates failed`. Not checked by me: that the commands answer on Telegram itself, which needs the owner's account (`/up`, `/status`, `/status -h`).

**Building the device package (found 2026-11-01).** `rust` in `makedepends` made pmbootstrap use crossdirect and stop before abuild, so the APKBUILD has `options=!pmb:crossdirect`; the build runs under qemu in about 20 s because the only compiled piece is the one-file daemon. `sha512sums` must follow the order of `source=`. Both are checked by `scripts/check-repo`.

The charge limit `need`s `hanoip-qgd`. 

**Battery cycle count (2026-11-01).** A fully drained battery clears the PMIC SDAM and the 8 cycle buckets with it. Patch `0007` makes `/sys/class/power_supply/bms/cycle_counts` writable (root): it takes exactly 8 counts of 0-65535 in the format it is read in, writes them to SDAM and to the driver's RAM copy together (so the next stored cycle adds one to the restored value, with no need to reboot before a charge ends), and refuses anything else without changing anything. The generic power supply sysfs only parsed one integer, so `power_supply_sysfs.c` hands the text of this one property to the driver. `scripts/test-cycle-counts` builds the function out of the patch against stand-ins for the kernel helpers (valid, malformed, out-of-range and store-error inputs, under the address sanitizer). `scripts/restore-cycle-counts` adds the saved buckets (`HANOIP_CYCLE_BUCKETS` in `.env`) to what the phone had counted since the loss (`1 1 1 2 3 3 1 1`), writes the sum once, reads it back and leaves `/var/lib/hanoip/cycle-restored` so a second run cannot add them twice; the result was `26 61 115 150 181 170 138 86`, average 115, which is what `cycle_count` and `hanoip-status` show. The temporary offset (`/var/lib/hanoip/cycle-offset`, 114) and its code in `hanoip-status` are gone. The kernel went to `boot_b` as `linux-motorola-hanoip` pkgrel 9 (flashed from the PC with a backup of the old `boot_b`; the phone was back 50 s after the reboot, slot b successful). After a second reboot (package r27, which carries the status without the offset) the 8 values were still there, so SDAM keeps them. Not covered: a charge session ending after the restore (the next stored cycle should add one to the restored bucket; it needs a real charge from the bucket's range to see).

Found on 2026-10-29, before turning the charge limit back on:
- With the cable suspended (`input_suspend=1`) the charger keeps reporting `Full` while the battery discharges, and at `Full` on the cable the kernel sends batches with no samples. `Full` therefore sets 100 % only when the batch shows no discharge (under 100 mA) or has no samples; otherwise the percentage froze at 100 % again. A 5-minute suspended test then fell 0.62 %, and a 3-minute one 0.25 %.
- The profile table is the cell's own scale (98.5 % at the 4.42 V rest voltage of a full battery). The kernel's boot code maps the cutoff (3.4 V, the driver default, as `qcom,vbatt-cutoff-mv` is not in the DT) to 0 % and the float voltage (`bms/voltage_max`, 4.45 V) to 100 %, capped at 99 % raw. The OCV pull uses the same normalization.
- `hanoip-qgd` writes about every 62 s, but one gap of 288 s showed up right after the cable came back.
- The charge limit no longer trusts the percentage alone: if `/run/hanoip-qgd.soc` is older than 15 minutes (except while holding on the cable, where the kernel sends no samples), or the battery is under 3.75 V (about 20 %), it resumes charging and makes no cut. Its old state `0 1 0` (a cut from before the battery died) was reset to `0 0 0`.

## Tailscale DNS loop and a full conntrack table (2026-10-29)

Moved to [`docs/HOMELAB.md`](docs/HOMELAB.md), section "Tailscale and the DNS loop"; the row is in [`docs/PITFALLS.md`](docs/PITFALLS.md).

## Found on 2026-10-30

- **Wi-Fi works** with `CONFIG_MMI_INFO` (see "Modem and Wi-Fi"). Tested first with `fastboot boot`, then flashed to `boot_b`.
- **Stale deviceinfo on the phone.** `device-motorola-hanoip` was at r19 but its subpackage `device-motorola-hanoip-kernel-downstream`, which owns `/usr/share/deviceinfo/deviceinfo`, was still r0 (cmdline `console=ttyMSM0,115200n8`, no `screen_off`). Only the main apk had been copied over. Install both when updating the device package, or a kernel upgrade regenerates the boot images from the old file.
- **A vendor_boot regenerated from the current deviceinfo did not boot.** Installing the pkgrel 8 kernel package with the r19 subpackage made `boot-deploy` build a `vendor_boot` whose only boot-relevant change is the cmdline: `console=tty0` instead of `console=ttyMSM0,115200n8`, plus `ignore_loglevel fbcon=font:SUN12x22 hanoip_splashfb.screen_off=1` moved from `boot.img` into it (the kernel was byte-identical to the working one, the DTB identical, the initramfs differed only in deviceinfo files). The phone hung with USB failing to enumerate on the PC (`device descriptor read/64, error -110/-71`) and needed Volume Down + Power to reach fastboot; the backups brought it back. Suspected cause: `console=tty0`, which the ABL may leave alone (it rewrites `console=ttyMSM0` to `console=null`). Not confirmed. **Tried (2026-11-02): it boots.** The repo's `deviceinfo` now starts with `console=ttyMSM0,115200n8` (`scripts/test-deviceinfo`). A candidate `vendor_boot` was built on the PC from the one `boot-deploy` regenerated on the phone (the failing one), changing only that word: same size, ramdisk and DTB byte-identical. Flashed over SSH to `vendor_boot_b` only (backup of the old one on the PC first, throttled transfer, hash read back), `boot_b` untouched, then a clean `reboot`: the phone was back on the network after about 55 s on slot b, `/proc/cmdline` showed the new vendor arguments (the ABL still turned `console=ttyMSM0` into `console=null`), and every service was up. So `console=tty0` was the difference that hung it. **Then both images as `boot-deploy` makes them (same day):** the kernel package was rebuilt from the tree that runs on the phone (`pmbootstrap build --envkernel`), and the device packages r37 (including `-kernel-downstream`, whose r19 still had `console=tty0`) were installed with `/etc/deviceinfo` still saying `flash_kernel_on_update="false"`, so `boot-deploy` only generated `/boot/boot.img` and `/boot/vendor_boot.img`. The generated `boot.img` has the same kernel as the running one byte for byte, header v3 and an empty command line; the generated `vendor_boot` starts with `console=ttyMSM0,115200n8`, carries `ignore_loglevel fbcon=... hanoip_splashfb.screen_off=1` and the phone's own `pmos_*` arguments. Both were written to `boot_b` and `vendor_boot_b` over SSH (old ones saved on the PC, hashes read back) and a clean `reboot` brought the phone back in about 50 s on slot b, every service up. So an image set made by `boot-deploy` from the repo's deviceinfo boots. The `vendor_boot` built in the clean VM has the VM's own `pmos_root_uuid`, so it is for a fresh install only and was not flashed here. `/etc/deviceinfo` on the phone set `deviceinfo_flash_kernel_on_update="false"`, so package updates did not flash a vendor_boot like that. That override was removed on 2026-11-02, after the whole set had booted, and the package now says "true".
- **`/etc/deviceinfo` ends up inside the initramfs** (mkinitfs copies it), so a temporary override is baked into the next generated `vendor_boot`.
- **Backups before flashing** go to `$HANOIP_BACKUP_DIR` on the PC, not only to the phone: a phone that does not boot cannot hand its own backup back.
- **Rebooting with the raw `reboot()` syscall loses the boot's log.** logbookd writes `/var/log/logbookd.db` only on a clean shutdown, so `scripts/reboot-bootloader` (and any hard reset) drops everything logged since boot. Use `reboot` when the log matters.
- **`usb/online` reads 0 while the charge limiter holds** on a cable or a PD hub, even though the input feeds the phone (`usb/input_current_now` ~264 mA, `usb/real_type` `USB_PD`, battery 0 mA). `typec_mode` "Source attached" means a source is attached to the phone.
- **USB host through a hub works**: GenesysLogic USB 2.1 hub, RTL8153 Ethernet and a SATA disk on a JMicron bridge enumerated; the disk uses UAS, 24.6 MB/s raw sequential read at 480M. The disk is btrfs, which the kernel does not build (issue #19). With a hub the phone is host, so a PC on the hub cannot reach it over USB.
- **`pmbootstrap` without a terminal**: `PMB_SUDO` can point at a wrapper running `sudo -A` with an askpass helper; delete both afterwards.

## Clean-machine run of the README (2026-11-02, issue #7)

Three attempts, each typing the README steps as written from the `beta` branch with only apt packages installed: a rootless podman container (`ubuntu:22.04`), a privileged one (`ubuntu:24.04`) and a KVM virtual machine (the Ubuntu 24.04 cloud image, 12 cores, 7 GB, a throwaway user with `sudo`). What each found, all fixed and covered by tests: (1) `pip install pmbootstrap==3.12.1` found nothing, because PyPI stops at 2.1.0; the README clones the 3.12.1 tag from gitlab.postmarketos.org (`scripts/test-check-host-version`); (2) on Python 3.10 that release stops on a missing `tomli`, so the README asks for 3.11 (same test); (3) `kpartx` (Debian and Ubuntu: `multipath-tools`) was in neither `check-host` nor the README and `pmb init` stopped (same test); (4) `setup-pmaports` left no `origin/main`, which `pmb init` reads `channels.cfg` from (`scripts/test-setup-pmaports`). The VM then ran `check-host`, `setup-pmaports`, `build-kernel`, `pmb init`, `configure-pmbootstrap` and `build-image` with no further change: `boot.img` (header v3, empty command line), `vendor_boot.img` (command line starting with `console=ttyMSM0,115200n8`, the deviceinfo of issue #21) and the rootfs came out. The privileged container reached the partitioning and stopped because it has no udev (no `/dev/loopNpM` nodes) and no way to `modprobe loop`: a limit of the container, not of the README. Not run: flashing and booting the result (`userdata` would be erased, and the phone is in use as a server) and a second person following the README, which is what the issue still needs.

## SSH firewall after a boot, USB and tailnet (2026-11-04, issue #23)

Checked on the phone after a clean `reboot` (slot `_b` before and after):
- `nft list ruleset` shows the three `02_hanoip-ssh.nft` rules (USB accept, tailnet accept, drop for any other interface) ahead of pmOS's `accept SSH`, and Tailscale's own tables still there.
- SSH answers over the USB cable and over the tailnet, with the key only. The tailnet answered about 20 s after the SSH on USB came back, with no manual step.
- Port 22 is closed from the LAN: a TCP connect from the PC on the same network times out.
- The Wi-Fi reconnected by itself to the saved profile; before that profile existed it stayed down after a boot, and `tailscaled` sat in `NoState` until the Wi-Fi was up.

## The overnight Duranium run (2026-11-08 to 2026-11-09): decisions and what happened

The user left the phone on USB and asked for Duranium to be made to boot by 05:00, with a restart timer in every boot, no
questions asked (the recommended option each time, written down here with the others), and sudo on the PC allowed.

Decisions, with the options that were left:
- **Image build:** Nura's rootless podman container through `scripts/duranium-image` (the documented route). Left: install mkosi on
  the host (a bigger change to the PC), or hand-roll a rootfs (loses what Nura maintains).
- **aarch64 emulation for mkosi:** `pacman -S qemu-user-static qemu-user-static-binfmt` on the PC. pmbootstrap's own binfmt entry
  points at a `qemu-aarch64-static` that exists only inside its chroots, so every aarch64 script of the image failed with
  `execve: No such file`. Left: build a static qemu by hand; re-register by hand each session. `erofs-utils` was installed to read the image.
  Both are reversible with `pacman -R`.
- **Way in:** the user's key for the login user and for root (`PermitRootLogin prohibit-password`), no password. Left: a hashed password
  in a systemd credential (it would sit in the world-readable `/usr` image), or passwordless sudo (the project says never). Root by key
  is the weaker answer for a server and is to be replaced by a login user with sudo once the image can carry a secret.
- **Where Duranium and the rescue live:** Duranium on slot a (U-Boot tries the ESP in `userdata` first), the Alpine root in super on
  slot b as the rescue, one U-Boot for both slots (it reads the ABL's slot as `$ml_slot`). This is what `DURANIUM.md` step 6 says; an
  earlier session had built that U-Boot without committing it, and it is in the repository now (patches 0002, 0003 and the environment).
- **The restart timer:** `watchdog.open_timeout=300` on the command line (a hang before systemd opens the watchdog resets the phone),
  `RuntimeWatchdogSec=20` once systemd runs, and `hanoip-health` (marks the slot good only when sshd runs and the phone has an address,
  reboots after ten minutes otherwise). pmOS's `qbootctl.service` marks the slot good as soon as multi-user.target is reached, which would
  stop the ABL from ever falling back, so it is masked. Left: keep it and rely on the watchdog alone.
- **Writing userdata:** from the Alpine rescue root with `dd` (`scripts/duranium-write-userdata`, gzip over the USB network at 1 MB/s,
  read back and hashed). Left: the Lineage recovery (needs `vendor_boot_b` swapped and restored, a longer and riskier dance). The 4.14
  server was backed up again first (`server-4.14-20261109-final`).
- **Bugs found on the way** (each has a test, see `docs/PITFALLS.md`): the device package did not build with two kernel subpackages
  (`deviceinfo` variables must all carry a suffix); the image needs `systemd-boot` pulled in by the mainline kernel subpackage; and
  `/etc` files of the image go in `/etc`, not under `usr/lib/confexts`, which mkosi.finalize would have nested one level too deep.
- **What stopped the run:** writing `userdata` was refused by the tool's safety check ("irreversible"), and the project rule says to ask
  the user again before it. The phone was put back as found (boot_b restored from its backup, slot b active, the 4.14 server up) so the
  household's DNS and the shares are not down while waiting. Everything else is ready: see the state section of `docs/DURANIUM.md`.

## The Bridgesil hub, the caches and USB 3 (2026-11-24, issues #41, #42, #43)

- **The hub on the phone.** A USB-C hub (Bridgesil, a USB 2.1 hub `35d6:2510` and a USB 3 hub `35d6:3510`) with a WCH `1a86:e398` Ethernet
  adapter, a PD charger on its own port. It does the data role swap itself, so a hub plugged into the running phone gets the host role.
  The adapter comes up in NCM with `carrier=1` and `speed=1000`; the PC's trouble with NCM (no carrier, ECM needed) did not happen here.
  The phone sinks PD at 5 V and charges at about 1 A into the battery with Ethernet in use (below the 75-80 % limiter; above it the status is
  "Not charging" with the input feeding the phone, which is the limiter and not a fault).
- **Two bugs kept eth0 from working** (both in `docs/PITFALLS.md`, test in `scripts/test-ethernet-wifi`): NetworkManager gave `eth0` a random
  MAC and the chip drops frames for any other (DHCP never got an offer); and `wlan0` answered the ARP probe for `eth0`'s address on the shared
  subnet, so NetworkManager saw a conflict and gave `eth0` no route (Wi-Fi was then never switched off). Found by reading the NetworkManager
  journal: `conflict detected for IP address ... with host <the phone's own wlan0 MAC>`. Tried by hand first (a connection property in
  memory with `nmcli connection modify --temporary`, then `sysctl net.ipv4.conf.all.arp_ignore=1`), then packaged in `pkgrel 59`.
- **A third bug on the way:** after a hub, a PC on the cable got no `usb0`: `hanoip-usb-gadget` could not be restarted (`ln -sf` onto a link
  that already points at a directory). `ln -sfn`, `pkgrel 60`.
- **What "480" is:** the raw speed of the USB 2.0 link between the phone and the hub, not the internet plan. The `iperf3` runs never left the home network. Both ends of the cable negotiated 1000 Mbit/s full duplex (the notebook, and the adapter's Ethernet side); only its USB side runs at 480. A gigabit LAN end to end was not measured, because the other wired machine was always the phone: it needs `iperf3` between two fast wired hosts.
- **Speed, measured with `iperf3` to a wired 1 Gbit/s notebook:** about 260 Mbit/s phone to notebook and 335 Mbit/s the other way, one or four
  streams. That is the practical ceiling of USB 2.0 (480 Mbit/s raw): the hub and the adapter enumerate at 480 and the bus 2 (5000) of the
  xHCI is empty, because the device tree limits the controller to `high-speed` and has no SuperSpeed PHY. Internet downloads from the phone
  were not a usable measure: Cloudflare's test host answers 403 to `curl` and the OVH file throttles repeated pulls from one address (an
  early "732 Mbit/s" was a miscount, above what USB 2.0 can carry, and was withdrawn). Not done: 10 and 100 Mbit/s (they need the far end
  forced, and the notebook could not be put on the hub), and a repeated replug.
- **The device tree the phone really runs.** Not the 7.3 kernel's `sm7150-motorola-hanoip.dtb`: U-Boot embeds `sm7150-motorola-hanoip-cam-tres`,
  a chain of about 28 files in `hanoip-dts-cam-tres-delta.diff`, each layer including the one below (diagnostics, battery, `pmos-audio*`,
  `pmos-perif*`, `clusteridle-*`, `audio-etapa*`, `cam-*`). Audio is added at `pmos-audio2` and `pmos-audio3`, the battery curve at
  `battery-diagnostic` and `pmos-perif-batt`, the LEDs at `pmos-perif`, the cameras only above `clusteridle-venus`. The running DT differs from
  the built `cam-tres` by 17 lines, all things U-Boot adds at boot: serial number, the MACs, `kaslr-seed`, the UEFI memory-map pointers,
  the command line and `/chosen/u-boot,abl-bootargs`. That last one is where the slot scripts read the A/B slot, which is why a DTB must not go
  into the UKI. `cpp -nostdinc -undef -x assembler-with-cpp -D__DTS__` plus `dtc` (no `-@`) rebuilds `cam-tres` byte for byte, which
  `scripts/build-server-dtb` relies on.
- **Caches.** On arm64 the kernel takes `size`, `coherency_line_size` and `number_of_sets` from the device tree, not from `CCSIDR_EL1`, so
  `lstopo` and `lscpu` showed only levels. Values read with `kernel/mainline/tools/ccsidr_dump.c` (a module that returns an error from init
  so nothing stays loaded) and cross-checked with `kernel/mainline/tools/cache_latency.c` (the steps of the curve land on the same sizes):
  Silver (Kryo 470, Cortex-A55, cpu0-5) L1 32 KiB 4-way I and D, L2 128 KiB 4-way; Gold (Cortex-A76, cpu6-7) L1 64 KiB 4-way, L2 256 KiB
  8-way; L3 1 MiB 16-way shared by all eight; lines of 64 bytes; `CCIDX` is 0. The vendor `atoll` tree has no cache sizes either.
- **RAM boot of a U-Boot with another DT.** `HANOIP_UBOOT_DT=sm7150-motorola-hanoip-server scripts/build-mainline-uboot` then
  `scripts/reboot-bootloader` and `fastboot boot out/u-boot-hanoip-dt-server.img`: back on SSH in about 35 s, nothing written. The fastboot cable
  and the hub cannot share the single Type-C port, and `hanoip-usb-gadget` must have a bound UDC for the PC to see the phone (see above).
  A reboot afterwards returns to the installed U-Boot. In the 7.3 log the QMP PHY (`phy-88e8000`) probes with no message at all.
- **USB 3 does not link yet.** With the QMP PHY on and `maximum-speed = "super-speed"` the xHCI SuperSpeed port stays in `Link=RxDetect`
  (`/sys/kernel/debug/usb/xhci/xhci-hcd.1.auto/ports/port02/portsc`) in both cable orientations, with the PHY runtime-active and its `usb3_pipe`
  and `ref` clocks on. The patch `0075` reuses SDM845's init tables for the SM7150, which nobody has checked: that is the first suspect
  (issue #42). U-Boot 2026.01 has no QMP USB 3 PHY driver, so a tree that turns the PHY on costs U-Boot its own gadget (issue #43).
- **Mistakes worth keeping:** a variant U-Boot build named after its DT (`...-server`) overwrote the production `u-boot-hanoip-server.img`
  in `out/`; every build embeds its date, so the old hash cannot be rebuilt (the phone's `boot_a`/`boot_b` and `$HANOIP_BACKUP_DIR` are the
  reference), and variants are now `u-boot-hanoip-dt-<name>.img`. And `pkill -f 'iperf3 -s'` matches its own command line.
- **The journal keeps the boots, so the Linux side is readable over ssh (2026-11-28).** The phone has `Storage=persistent` and keeps six boots in `/var/log/journal`. `scripts/hanoip-boot-log [0|-N]` prints the warnings and errors of one boot through the root helper. The U-Boot phase before the kernel is not in the journal.
- **The USB console at boot: what works (2026-11-28).** Probe 11 showed `ACM-OK`, took a key sent from the PC (`GOT-KEY`), and then booted Duranium `26112801` (kernel 7.3.0-sm7150). The PC saw `/dev/ttyACM0` (18d1:4ee0). Probe 10 kept usbacm in stdin, dropped it from stdout and stderr before `ml_boot`, and reached Linux. With usbacm in all three lists, the boot hung at the handoff. The text stops at the handoff: the USB console does not carry the kernel phase.
- **Not done.** `usb stop` before `ml_boot` was never tested (probe 9 hung before it). The root watcher wrote a plain file at `/dev/ttyACM0` when the port vanished; it was removed. The next watcher must check `[ -c /dev/ttyACM0 ]` before writing.
- **Boot problems seen in the journal (2026-11-28, not investigated yet).** The NetworkManager dispatcher `50-hanoip-ml-chrony` fails with "exec failed" on each network change. The NAS partitions `hd-a` and `hd-b` time out, so Syncthing and Samba do not start. `serial-getty@ttyMSM0` hits its start limit. The user journal was corrupt after an unclean shutdown and was renamed.
- **The chrony dispatcher failed on every network change because of its place (2026-11-28).** NetworkManager 1.58 logged `failed to execute script: ... (Permission denied)` for `50-hanoip-ml-chrony`. The file was `root:root 755`, so the cause was the mount: on Duranium `/etc` is a systemd confext with `noexec`. NetworkManager reads `/usr/lib/NetworkManager/dispatcher.d` too, and the image already ships a dispatcher there (`90-nm-cloud-setup.sh`). The script was also OpenRC-only (`rc-service chronyd restart`): Duranium has no `rc-service`, and its `chronyd` is not a unit (`systemd-timesyncd` keeps the clock). The fix moves the file to `/usr/lib` in the package, the root overlay and `mainline-make-root`, and makes the script exit when `rc-service` is absent. Tests: `scripts/test-device-mainline-subpackage` and `scripts/test-mainline-root` failed on the old path, then passed. Not tested: the Alpine root's NetworkManager reading `/usr/lib` (that root is not running now); the phone still has the old file in `/etc` until the next Duranium image.
- **The serial getty on ttyMSM0 failed at every boot (2026-11-28).** The journal said `Unable to locate executable '/usr/bin/agetty'`. Systemd starts a getty on the kernel console (`console=ttyMSM0`), and Duranium has no agetty. The UART is not in use, so the fix masks the unit in the device package and leaves the kernel console. The fix goes in the next image: the image `26112803` still has it. Test: `scripts/test-duranium-boot`.

## USB 3 on the server, the next checks (2026-11-27, issue #42)

- **The PHY tables are not the first suspect.** Against the SDM845 tables that patch `0075` reuses, 101 of the 109 writes of the vendor
  `usb_qmp_dp_phy` sequence (`atoll-usb.dtsi`, the SM7150 downstream tree) match in register and value, once the names are normalised
  (`QSERDES_V3_*`, `TXA`/`TXB`). Left: `PCS_RX_SIGDET_LVL` 0xcc (vendor) against 0xba (SDM845), and seven writes missing from the SDM845
  tables (`PCS_LFPS_DET_HIGH_COUNT_VAL`, `PCS_REFGEN_REQ_CONFIG1/2`, `QSERDES_RX_RX_MODE_00`, `QSERDES_RX_VGA_CAL_CNTRL2`). Not applied yet.
- **The board routes SuperSpeed.** The stock DT (`docs/device-info/running.dts`) has the dwc3 at `maximum-speed = "super-speed"`, both PHYs
  in `usb-phy`, an enabled `ssphy@88e8000` and no mux, redriver or orientation node. Nothing in the hardware description blocks USB 3.
- **The server DT gave the PHY no rails.** The stock PHY takes `vdd` (pm6150 L4, 0.88 V) and `core` (pm6150l L3, 1.23 V); the mainline
  driver calls them `vdda-phy` and `vdda-pll`. `sm7150-motorola-hanoip-server.dts` set neither, so the PHY ran on whatever the bootloader
  left on. Now it uses `&vdda_ufs_core` (`vreg_l4a_0p88`) and `&vdda_ufs_1p2` (`vreg_l3c_1p23`), the rails the UFS node uses for the same
  pair. `scripts/test-server-dtb` checks them in the source (it failed before the change) and in the DTB (passes after it).
- **The phone, read only (2026-11-27):** the Bridgesil USB 2.1 hub `35d6:2510` and the WCH Ethernet are on bus 1 at 480 Mbit/s; bus 2 (the
  SuperSpeed root hub) has no device, so the USB 3 hub `35d6:3510` is not seen.
- **RAM boot with the server tree (2026-11-27, `120b0ae`).** `build-mainline-uboot` with `HANOIP_UBOOT_DT=sm7150-motorola-hanoip-server`,
  `scripts/reboot-bootloader`, `fastboot boot` of that image: nothing written, back on SSH in about 15 s. The running tree has
  `vdda-phy-supply` and `vdda-pll-supply` on `phy@88e8000`, and `regulator_summary` lists the PHY as a consumer of `vreg_l4a_0p88` (21 mA)
  and `vreg_l3c_1p23` (36 mA). Before, only the UFS PHY was on those rails: the supplies are right, but they are not the RxDetect cause.
- **RxDetect remains with the hub on the phone's Type-C port (same day).** The hub was enumerated once at 217 s after the boot (the
  WCH Ethernet became `eth0`), then the xHCI was torn down at 225 s and the port went back to the device role. With the USB role forced
  to `host` (`/sys/class/usb_role/a600000.usb-role-switch/role`), the USB 2.1 hub `35d6:2510` and the Ethernet came up at 480 Mbit/s, the
  USB 3 hub `35d6:3510` did not appear, and `xhci-hcd.1.auto/ports/port02/portsc` stayed at `Speed=0 Link=RxDetect` for more than 10 s.
  The PD contract was fine (`SNK_READY` at 5 V). The hub itself links at SuperSpeed on a notebook (5000M), so the problem is on the
  phone side: the cable polarity or the QMP lane mapping are the next suspects. The TCPM debugfs `log` is read-once, so the attach
  message with the polarity is lost after one read: read it right after the next attach.
- **Flip test: RxDetect in both orientations (same day).** The plug was turned 180 degrees and re-attached: the hub came back at 539 s
  (dmesg), the USB 2.1 hub and the Ethernet at 480 Mbit/s, and `port02` stayed at `Link=RxDetect`. With the PHY `88e8000.phy` runtime-active
  and `gcc_usb3_prim_phy_pipe_clk` and `gcc_usb3_prim_clkref_clk` enabled, the PHY is powered and clocked, so it is not a PHY that is off.
  Polarity is not the cause (both orientations failed). The TCPM `log` was read once by `wc -l` before the `grep`, which emptied it:
  the polarity of the attach is lost. The next software suspects are the seven PHY writes the SDM845 tables do not have and the
  `PCS_RX_SIGDET_LVL` value (0xcc vendor against 0xba).
- **Patch 0196 (2026-11-27).** The SM7150 gets its own copies of the two USB 3 tables, with the seven writes and SIGDET 0xcc, and its own
  config; only the `qcom,sm7150-qmp-usb3-dp-phy` compatible uses it. `scripts/build-mainline-kernel` compiles it (tree `78962c15…`, 196
  patches) and `scripts/test-mainline-kernel-package` checks the values. Not booted. Most of the writes act on the receive side, after
  receiver detection, so this may not move RxDetect.
- **The PIPE gate is not the cause, by the tree.** `gcc_usb3_prim_phy_pipe_clk` has no parent in `gcc-sm7150.c`, and the SDM845, SC7180 and
  SM8150 drivers declare it the same way, so rate 0 is how that gate is declared here. The gate is enabled (`usb3_pipe` of the PHY), and the
  PHY's own `88e8000.phy::pipe_clk` (125 MHz) is registered with enable 0, which nothing requested. Nothing in the tree shows a wrong clock.

- **Correction (2026-11-28): the SM7150 is sdmmagpie, not atoll.** `atoll` is the SM6150. The values I took as the SM7150 vendor reference (SIGDET 0xcc) came from the atoll tree. The phone's own device tree (`docs/device-info/running.dts`) writes RX_SIGDET_LVL 0xba, as the SDM845 table does. Patch 0197 puts that back; the seven writes of 0196 stay, because the magpie init sequence matches the atoll one apart from SIGDET.
- **The Type-C mux drops the PHY out of the combo mode.** With no DP alternate mode active, `qmp_combo_typec_mux_set` switches the PHY to USB3-only (PHY_MODE_CTRL 0x1). The stock tree keeps the combo mode (0x3) while a USB 3 host link is up, and this hub advertises DP (`svid=ff01`, `active=no`). Patch 0198 keeps the combo mode for SM7150 in that case. It is the one register the stock tree writes with the link up that the mainline driver changes. Not tested on hardware.
- **Two investigations of the stock tree (2026-11-28).** The vendor 4.14 path (`sdmmagpie-usb.dtsi`, `phy-msm-ssusb-qmp.c`, `dwc3-msm.c`) brings the link up with the same init writes, the same PHYSTATUS poll and no SS-specific quirk; the one difference found is the combo mode above. The mainline path has the orientation wired through the Type-C graph (`typec_set_orientation` into `qmp_combo_typec_switch_set`), which re-runs the COM init when the PHY is already on.
- **Ftrace on the phone gave no events.** The function tracer was set (filters accepted, 304 wildcard matches, cpumask ff, buffer 1410 kB) and a role switch from device to host re-enumerated the hub, but the trace buffer stayed empty. Not explained yet; do not rely on it.
- **Not done:** `/dev/mem` reads of the PHY (the pitfalls forbid them); the flip with the kernel from 0196-0198 on the phone (needs a write to the boot or the Duranium image, with the user's word).
- **The journal keeps the boots, so the Linux side is readable over ssh (2026-11-28).** The phone has `Storage=persistent` and keeps six boots in `/var/log/journal`. `scripts/hanoip-boot-log [0|-N]` prints the warnings and errors of one boot through the root helper. The U-Boot phase before the kernel is not in the journal.
- **The USB console at boot: what works (2026-11-28).** Probe 11 showed `ACM-OK`, took a key sent from the PC (`GOT-KEY`), and then booted Duranium `26112801` (kernel 7.3.0-sm7150). The PC saw `/dev/ttyACM0` (18d1:4ee0). Probe 10 kept usbacm in stdin, dropped it from stdout and stderr before `ml_boot`, and reached Linux. With usbacm in all three lists, the boot hung at the handoff. The text stops at the handoff: the USB console does not carry the kernel phase.
- **Not done.** `usb stop` before `ml_boot` was never tested (probe 9 hung before it). The root watcher wrote a plain file at `/dev/ttyACM0` when the port vanished; it was removed. The next watcher must check `[ -c /dev/ttyACM0 ]` before writing.
- **Boot problems seen in the journal (2026-11-28, not investigated yet).** The NetworkManager dispatcher `50-hanoip-ml-chrony` fails with "exec failed" on each network change. The NAS partitions `hd-a` and `hd-b` time out, so Syncthing and Samba do not start. `serial-getty@ttyMSM0` hits its start limit. The user journal was corrupt after an unclean shutdown and was renamed.
- **The serial getty on ttyMSM0 failed at every boot (2026-11-28).** The journal said `Unable to locate executable '/usr/bin/agetty'`. Systemd starts a getty on the kernel console (`console=ttyMSM0`), and Duranium has no agetty. The UART is not in use, so the fix masks the unit in the device package and leaves the kernel console. The fix goes in the next image: the image `26112803` still has it. Test: `scripts/test-duranium-boot`.

## USB 3 on the phone: state on 2026-11-29 (issues #41, #42)

Continues "USB 3 on the server, the next checks (2026-11-27, issue #42)". The facts below are the state on this date.

- **State.** SuperSpeed does not work on the phone so far. With the USB 3 PHY on, the xHCI SuperSpeed port (`port02`) stays in
  `Link=RxDetect` in both cable orientations. The cause is open: the cable, the state of the PHY when a SuperSpeed link is tried, and
  the reset order are all still possible. No hardware limit has been shown.
- **Direct cable to a notebook.** The phone on a direct cable negotiates 480 Mbit/s (high-speed) at both ends, on the notebook's previous
  port and on its new port. The controller of each port has a sibling SuperSpeed root bus (10000M), and a USB 3 pendrive had already
  negotiated 5000M on that notebook. So the SuperSpeed link fails on the phone side or in the cable; which one is not proven.
- **Hubs on a notebook.** Hub 2 is a USB 3 hub: the notebook sees its SuperSpeed half (`05e3:0626`) and its USB 2 half (`05e3:0610`).
  With the phone behind hub 2, the notebook never enumerated the phone. Hub 1 was tested earlier too; no separate result for it is
  recorded here. A USB 2 device on the same hub port was not tested.
- **Debug dump of the PHY (read only).** It is in `phy-qcom-qmp-combo`, reads registers, and runs only while the QMP PHY is on. The
  production U-Boot device tree leaves that PHY disabled (`status` disabled), so a normal boot never shows it. It ran only in a RAM boot
  (`fastboot boot`) of U-Boot built with the server device tree; nothing was written. The dump is not one of the patches in
  `kernel/mainline/patches`.
- **Dump results.** 66 reads per marker. `power_on` and `com_init` (force=0) ran once; `switch_set` ran five times. When the plug was
  turned, the orientation became reverse (orient=2), and the forced Type-C cycle (`com_init` force=1) ran once. No reset, regulator or
  pipe_clk error line appeared.
- **Registers.** TXMGN_V2 (0x014) read 0xb7b7b7b7 in every read. pcs_status (0x174) read 0xb7b7b7b7 in most reads and 0xa6a6a6a6 in
  one read, in the middle of the sequence, with no Type-C event nearby. So 0x174 is not an echo of 0x014, and that single 0xa6a6a6a6
  read is not explained. Bit 6 (PHYSTATUS) was zero in every read, so the PHY reports ready. `typec_ctrl` is 0x2020202 in normal and
  0x3030303 in reverse; `phy_mode` reads 0x3030303.
- **Patches in the series.** The build tree, outside the repository, dropped a WIP commit from another upstream author (2025), with a
  backup. The series keeps patch 0075, which has the same WIP content and creates the PHY node and the Type-C mux link
  (orientation-switch). It was not removed.
- **Patches 0197 to 0199.** Own SM7150 copies of the two USB 3 tables (0197), SIGDET 0xba (0198), and the combo mode kept for SM7150
  (0199). They are in the series, but no link has been measured with them, so their effect on `RxDetect` is unknown.
- **Patch 0200 (NCM, not USB 3).** Fix for the f_ncm TX timer: it was not rescheduled when `ndo_start_xmit` returned
  `NETDEV_TX_BUSY`. It is upstream commit 78585f90, which is not in v7.3 (it is 17740 commits ahead of that tag). It builds without
  warnings. It has not been booted on the phone, and no transfer was measured with it.
- **Open causes, and the test that would separate each.**
  - Cable: run a cable known to carry SuperSpeed pins, or a USB 3 pendrive through the same cable to the notebook. If the pendrive
    reaches 5000M, the cable carries SuperSpeed and the phone side is the suspect. If it does not, the cable is.
  - PHY state at link time: read `pcs_status`, PHYSTATUS and the port state at the moment of the attach, not before it. If those
    registers do not change at attach, the PHY state at that point is not the cause.
  - Reset order: the order of PHY power-on, COM init, the Type-C role and orientation switch, and the xHCI port power. Run the same
    steps in different orders and read the port after each. Only one forced Type-C cycle has run, and its effect on the link was not
    measured by an independent reading.
  - Board routing: the older notes say the board routes SuperSpeed, based on the stock device tree (`super-speed`, `ssphy` enabled).
    That was not checked on the phone's own Type-C connector. The test is a continuity check of the SuperSpeed pairs (physical, not done).
  - Patches 0197 to 0199: build and boot them (a RAM boot where possible; a flash only with the user's word), then read the port state.
- **Not measured.** Any SuperSpeed transfer; the NCM fix on the phone; the effect of the forced Type-C cycle on the link; the single
  0xa6a6a6a6 read.
- **Not done.** A behavioural test for patch 0200. The pitfalls row for the NCM symptom (row 30) names patch 0200 and the 
  kernel-package check; that check verifies the patch text and does not reproduce the stall. The tests above are still open.

## DNS latency, the 250 Hz tick and fq_codel (2026-12-17 to 2026-12-18, issues #51, #54, #55)

How it was measured: an open-loop load of cached names (50 names, round robin) from a LAN PC to AdGuard, 20 s a run,
medians of 3 runs, the phone cooled below 47 °C between runs, a run left out when `eth0` dropped. CPU load is
`stress-ng --cpu 8`. Numbers are milliseconds. The PC compiled nothing during a run.

| Settings | 50 q/s idle p50 / p99 | 1000 q/s idle p99 | 1000 q/s, 8 CPUs busy p50 / p99 / p99.9 |
|---|---|---|---|
| Before: HZ 1000, full preemption, log batch 1000, pfifo_fast | 3.19 / 4.76 | 14.4 | 3.01 / 37.2 / 61.5 |
| PM QoS 100 us on every CPU | 2.66 / 4.09 | 15.0 | 2.99 / 36.3 / 57.8 |
| xHCI interrupt on CPU 6 alone | 3.89 / 5.62 | 14.1 | 2.39 / 7.8 / 19.3 |
| xHCI interrupt on CPU 6 and PM QoS on CPUs 6, 7 | 2.72 / 4.07 | 13.6 | 2.26 / 9.9 / 58.1 |
| Log batch (`size_memory`) 100, interrupt on CPU 6 | 4.16 / 5.78 | 4.71 | 2.17 / 6.81 / 21.0 |
| Same, plus PM QoS on CPUs 6, 7 (HZ 1000) | 3.10 / 4.10 | 4.03 | 2.15 / 6.55 / 16.8 |
| Image `26121801` (HZ 250, `preempt=lazy`) | 3.12 / 4.08 | 3.95 | 2.62 / 9.13 / 21.1 |
| Image `26121801`, `preempt=full` (run-time switch) | 3.14 / 4.25 | 3.85 | 2.58 / 8.33 / 20.4 |

- The query log is written in one go every `size_memory` entries and the other queries wait for it. At 1000 q/s idle the
  p99 was 29, 14.9, 7.0, 4.8 ms at 3000, 1000, 300, 100 entries and 4.2 with the log off. The bytes to the flash did not
  change (5.9 MB for 20000 queries at 100 and at 1000).
- The 14 to 24 ms spikes were not the CPUs sleeping: PM QoS on every CPU left the 1000 q/s p99 at 15.0.
- With every CPU busy, the interrupt on a little core waited behind the busy tasks (p99 37 ms); on CPU 6 it was 7.8 ms.
  Alone it made the idle median worse (3.2 to 4.2 ms at 50 q/s): the pinned interrupt waits for a sleeping core. The
  100 us wake-up limit on CPUs 6 and 7 brings it back to 3.1.
- Under full load the p99 of settings that only differ in the log batch or the wake-up limit moved by up to 3 ms
  (6.55 to 9.9): treat differences under about 2 ms there as noise. The 9.1 ms of the 250 Hz image is inside that
  band, so the cost of HZ 250 under saturation is small and not firmly measured.
- **HZ 250 against 1000** (issue #51), same phone: `stress-ng --cpu 8` 1300, 1305, 1304 bogo ops/s against 1304, 1298,
  1297 (no change, noise 0.5 %); `stress-ng --switch 8` 696 k and 695 k against 660 k (about 5 % more, noise 1 %); idle
  arch_timer 6 to 48 per second per CPU against 37 to 86. Cost: only with all 8 CPUs saturated the DNS p99 rose from
  6.6 to 9.1 ms and the p50 from 2.15 to 2.62 ms; idle and light load did not change. `preempt=lazy` and `preempt=full`
  were equal within noise, so the preemption model does not matter here and the default (lazy) stays. HZ 100 was not
  measured.
- **fq_codel** (issue #55), 200 q/s while the phone uploads 4 GB to the PC, 3 runs each, switched at run time with
  `tc qdisc replace`: pfifo_fast p50 / p90 / p99 / p99.9 = 5.0 / 7.9 / 11.5 / 13.0, fq_codel 3.3 / 4.1 / 5.2 / 7.5.
  No packet was lost in these six runs (2819 of 4000 were lost once in the first, unsteady runs on 2026-12-17, with
  the hub dropping at the same time; that loss was not reproduced, so it is not shown to come from the queue).
- The hub dropped twice on 2026-12-17 during a heavy upload from the phone (issue #54) and not in the six runs of
  2026-12-18. What makes it drop is not known.
- **Power and throughput on image `26121801`** (issue #51, 2026-12-18, one run each, so no spread). Power is what the cable
  gives the phone (`hanoip-pm6150-monitor-charger` voltage x current, a sample a second); the battery is in bypass at the
  75-80 % limit, so that is the whole phone. Idle 1.30 W (peak 2.28); 8 CPUs busy 4.63 W (peak 5.59); AdGuard at 1000 q/s
  1.55 W. `iperf3` over Tailscale (the PC and the phone are on the same LAN, so the path is direct): phone to PC 236
  Mbit/s with 113 retransmits and 1.83 W; PC to phone 303 Mbit/s with 46 retransmits and 3.03 W. There is no HZ 1000
  figure for any of these, so nothing here says what the 250 Hz tick saved or cost. The phone's USB runs at 480 Mbit/s at most (USB 2,
  told by the owner), and USB 2 gives about 280 to 320 Mbit/s of payload: 303 is the link's ceiling, not Tailscale's.
  Tailscale was not shown to be a limit here; a raw `iperf3` over the LAN was not run (the PC's firewall rejects port
  5201 from the LAN and it was not opened).
  The first power numbers of that run were printed 1000 times too large (the script summed microwatts and called them
  watts); the ones above are corrected. `/sys/class/power_supply/qcom_qg/current_now` reads 0: the battery does not
  move current in bypass, which is expected, not a missing file.
- Not done: DoH instead of DoT (median 25 against 31 ms on cache misses, 8 queries each, no case above 100 ms in either),
  CPU priority and uclamp for AdGuard, `notrack` for UDP 53 (it touches the firewall), HZ 100. Samba and Syncthing were
  dropped from this work (the user stopped using them; another session handles them).

## ext4 against f2fs on the UFS, and ext4's `lazytime` and `discard` (2026-12-18, issue #33)
Run on the phone (Duranium, image `26121802`, kernel 7.3, I/O scheduler `mq-deadline`) with `scripts/bench-fs-ufs`: each
arm is a fresh filesystem on a loop device (direct I/O) over a 3 GiB file in the root's `/var/tmp`, so no partition and
not `userdata` was written. fio 3.43 (`psync`, one thread, 4K blocks, 256 MiB per job, 20 s per timed job), then 2000
files of 4 KiB each with `fsync`, and 3000 SQLite commits. 5 rounds per arm, the order rotated each round, results as
median (min-max). Utilization was 8 to 13 %, the f2fs garbage collector never ran (`GC calls: 0`), and the root's own ext4
carried everything, so the loop layer is the same for every arm. The first run (ext4, and f2fs with its default mount
options) and the second (five arms, interleaved) are separate: the ext4 baseline moved by 6.2 % at most between them (randwrite 4K direct: 1885 then 1768 IOPS).

Run 1: ext4 `rw,noatime`; f2fs `rw,noatime` plus what the kernel adds (`lazytime`, `discard`, `background_gc=on`, ...).

| Test | ext4 | f2fs |
|---|---|---|
| randwrite 4K direct (IOPS) | 1885 (1522-2087) | 2372 (2106-2471) x1.26 |
| randwrite 4K, `fsync` after each (IOPS) | 128 (124-141) | 247 (225-288) x1.92 |
| seqwrite 1M direct (MB/s) | 99.6 (97.3-104.4) | 121.3 (115.9-126.0) x1.22 |
| randread 4K direct (IOPS) | 2283 (2167-2300) | 2170 (2151-2502) x0.95 |
| create 2000 files + `fsync` (s) | 19.4 (18.0-20.4) | 10.7 (9.9-11.1) x0.55 |
| SQLite 3000 commits (s) | 65.9 (52.2-68.5) | 49.2 (45.7-50.1) x0.75 |

Run 2: the ext4 variants and f2fs with `nodiscard,nolazytime`.

| Test | ext4 | ext4 `lazytime` | ext4 `discard` | ext4 `lazytime,discard` | f2fs `nodiscard,nolazytime` |
|---|---|---|---|---|---|
| randwrite 4K direct (IOPS) | 1768 | 1705 x0.96 | 1820 x1.03 | 1748 x0.99 | 2243 x1.27 |
| randwrite 4K, `fsync` after each (IOPS) | 127 | 125 x0.98 | 127 x1.00 | 128 x1.01 | 265 x2.09 |
| seqwrite 1M direct (MB/s) | 98.9 | 99.8 x1.01 | 98.9 x1.00 | 98.4 x1.00 | 115.6 x1.17 |
| randread 4K direct (IOPS) | 2323 | 2219 x0.96 | 2245 x0.97 | 2369 x1.02 | 2237 x0.96 |
| create 2000 files + `fsync` (s) | 19.5 | 19.5 x1.00 | 19.5 x1.00 | 18.5 x0.95 | 10.3 x0.53 |
| SQLite 3000 commits (s) | 68.4 | 64.8 x0.95 | 65.2 x0.95 | 61.6 x0.90 | 49.4 x0.72 |

What the numbers say:
- f2fs is ahead of ext4 on every write test: 1.2 to 1.3x on random and sequential writes, 1.9 to 2.1x with an `fsync`
  after each write, half the time for small files with `fsync`, 0.72 to 0.75x the time for SQLite commits. The ranges of
  the two do not overlap in those tests. Reads are even (0.95 to 0.96x, ranges overlapping).
- The advantage does not come from the options f2fs mounts with by default: with `nodiscard,nolazytime` it is the same
  (x1.27, x2.09, x1.17, x0.53, x0.72).
- `lazytime` and `discard` change nothing measurable on ext4 here: every ratio is within 0.90 to 1.07 and the ranges
  overlap. SQLite moves the most (0.90 to 0.95x) but its own range is 54 to 71 s; do not read that as a gain.

Not checked, and it matters:
- **Aging.** f2fs's weak point (garbage collection at 50 to 90 % full) was not reached. Utilization stayed at 8 to 13 %.
- **Unclean power-off** (issue #17). Not run: each round reboots the server, which needs the user's word.
- **`discard` on the real UFS.** Here a discard only punches a hole in the backing file of the loop device, so this run does
  not measure the UFS unmap cost; `discard` against the real device needs a spare region or `userdata`, which needs the
  user's approval. The same holds for f2fs's own `discard`.
- One thread, `psync`, 4 KiB: no queue depth, no parallel writers, no mixed workload. The `fsync` figures are the latency of
  the filesystem's commit path, not the UFS's.
- Switching the server root would mean changing the `systemd-repart` definition and the initramfs of the Duranium image, not
  `super-root-init`: the writable root is made by `systemd-repart`, and `scripts/mainline-make-root` only builds the
  development root in `super`.
- Both runs happened on the server with the UFS clock scaling off and the #52 observation under way; the sentinel reported
  nothing during either run.

fio is not in the image. `scripts/bench-fs-ufs push` sends a static aarch64 build (recipe in the script's header) to
`/var/tmp/fsbench` (`/var/lib/hanoip-fsbench` since 2026-12-24), which is deleted by hand when the work ends.

## ext4 against f2fs, filled and churned disks, and power loss (2026-12-19, issue #33)
Same setup as the section above, with smaller jobs (64 MiB, 10 s per timed job) and 3 rounds. `BENCH_AGE="50 80 90"`
fills each filesystem to the level, deletes 40 % of all its files, refills it with files of other sizes and overwrites
25 % of its blocks before measuring; each level builds on the previous one. No run hit `ENOSPC`. The "fresh" column is a
new filesystem measured with the same job sizes. Values are f2fs divided by ext4 (medians).

| Test | fresh | 50 % | 80 % | 90 % |
|---|---|---|---|---|
| randwrite 4K direct (IOPS) | 1.06 | 1.48 | 1.11 | 1.03 |
| randwrite 4K, `fsync` after each (IOPS) | 1.87 | 2.23 | 2.12 | 1.52 |
| seqwrite 1M direct (MB/s) | 0.74 | 0.73 | 0.73 | 0.68 |
| randread 4K direct (IOPS) | 1.08 | 0.96 | 1.01 | 0.97 |
| create 2000 files + `fsync` (time, lower is better) | 0.52 | 0.55 | 0.58 | 0.54 |
| SQLite 3000 commits (time, lower is better) | 0.69 | 0.89 | 0.75 | 0.72 |

- Filling the disk does not take f2fs's lead on `fsync`-bound work away.
- Sequential writes: f2fs is behind (0.68 to 0.74) already on a fresh filesystem with 64 MiB jobs, and was ahead (1.17 to
  1.22) with 256 MiB jobs in the runs above. It depends on the job size, not on the fill level; why is not known.
- Random direct writes move between 1.03 and 1.48 with no clear trend (3 rounds).
- The f2fs garbage collector ran once at 80 % and once at 90 % (`GC calls: 1`, no background thread), so its cost was
  barely exercised. This is not evidence about an old, fragmented disk in use for months.

Power loss: `scripts/bench-fs-ufs crash` writes 4 KiB records (file and directory `fsync`), tells the PC each number
only after it is durable, resets the phone with `sysrq b` after a random 6 to 14 s, then mounts, checks every promised
record and runs `fsck`. 10 trials per filesystem:

| Filesystem | Trials | Mounted | `fsck` clean | Records lost or damaged / promised | Mount time s (median, max) |
|---|---|---|---|---|---|
| ext4 | 10 | 10 | 10 (`e2fsck -f -n`) | 0 / 8994 | 0.43, 0.75 |
| f2fs | 10 | 10 | 10 (`fsck.f2fs -f --dry-run`) | 0 / 12349 | 0.06, 0.07 |

- No difference in safety between the two in this test: nothing promised was lost by either.
- Both checkers do report damage: on images damaged on purpose `e2fsck` exited 12 and `fsck.f2fs` 255.
- The number of records per trial follows the random sleep, so it is not a speed comparison.
- The phone came back from all 20 resets; afterwards it was `running`, no unit failed, the slot was marked successful and
  the kernel logged no ext4 error on the root.
- The results of 19 trials were read from the PC's copy of the run log: the phone's copy was not synced and the next
  reset dropped it (fixed, `docs/PITFALLS.md`; the fix is tested without the phone, no reset run was made after it).
  The first ext4 trial's line comes from the screen of its own run.
- `sysrq b` cuts the kernel, not the power to the UFS chip, so the chip's own write cache is not tested by it.

## Tuning ext4 and f2fs, and the I/O scheduler (2026-12-20, issues #33 and #34)
Same phone and method (`scripts/bench-fs-ufs`, loop device over a file in the root), 256 MiB jobs, 5 rounds per arm, no
reset. Two changes to the test, so these numbers do not compare with the tables above: the sequential write now goes to
its own 1 GiB file (the old job lasted a second or two), and the random read therefore reads a file last written at
random. The loop device used `none`; `@none` and `@mq-deadline` set the scheduler of the real disk (`sdb`, one hardware
queue), put back after each arm.

Scheduler, medians:

| Test | ext4 `mq-deadline` | ext4 `none` | f2fs `mq-deadline` | f2fs `none` |
|---|---|---|---|---|
| randwrite 4K direct (IOPS) | 1792 | 1990 | 2142 | 2513 |
| randwrite 4K, `fsync` after each (IOPS) | 128 | 127 | 235 | 261 |
| seqwrite 1M direct (MB/s) | 152 | 162 | 132 | 142 |
| randread 4K direct (IOPS) | 3924 | 4221 | 3487 | 3539 |
| create 2000 files + `fsync` (s) | 18.1 | 19.1 | 10.0 | 10.2 |
| SQLite 3000 commits (s) | 62.7 | 56.6 | 51.8 | 50.1 |

`none` ties or is slightly ahead. Clear (ranges apart): f2fs randwrite +17 % and seqwrite +8 %, ext4 SQLite 10 % less
time. One job at a time gives a scheduler nothing to arbitrate, so this does not say what `none` does to a server under
mixed load; the server keeps `mq-deadline`.

Filesystem settings, all with `none`, medians:

| Test | ext4 | ext4 `fast_commit` | f2fs | f2fs `fsync_mode=strict` | f2fs `mode=lfs` | f2fs `active_logs=2` |
|---|---|---|---|---|---|---|
| randwrite 4K direct (IOPS) | 2173 | 2050 | 2383 | 2554 | 2438 | 2352 |
| randwrite 4K, `fsync` after each (IOPS) | 126 | 205 | 292 | 289 | 235 | 162 |
| seqwrite 1M direct (MB/s) | 158 | 160 | 151 | 147 | 150 | 146 |
| randread 4K direct (IOPS) | 3985 | 3866 | 3456 | 2586 | 2618 | 3456 |
| create 2000 files + `fsync` (s) | 19.6 | 13.4 | 9.8 | 9.7 | 9.5 | 15.2 |
| SQLite 3000 commits (s) | 61.0 | 70.7 | 45.4 | 48.7 | 46.9 | 51.8 |

- **`fsync_mode=strict` costs nothing here** (289 against 292 IOPS). f2fs's lead on `fsync` does not come from its
  lighter default `posix` mode, in these workloads.
- **ext4 `fast_commit` works and narrows the gap, but does not close it**: 1.6x ext4 on the `fsync` writes and 0.68x the
  time on small files (about 15000 fast commits per round, `fc_info`), but **SQLite takes 1.16x longer** (ranges apart);
  why is not known.
- **No f2fs setting beat its default.** `mode=lfs` is slower on `fsync` writes, `active_logs=2` much slower.
- Random reads vary widely between rounds (f2fs default 2208 to 4243 IOPS); no conclusion from them.
- Sequential write: f2fs 4 to 12 % behind ext4 in these two runs.

Not tested: a partition instead of a loop file (every `fsync` here also goes through the root's ext4), parallel writers,
a disk aged by months of use, power loss with `fast_commit`, and whether the Duranium initramfs and `systemd-repart` can
boot an f2fs root.

## DNS latency by filesystem and I/O scheduler (2026-12-20, issues #33 and #34)
`BENCH_DNS=1 scripts/bench-fs-ufs`: a second AdGuard Home (localhost only, no filter list, names answered by a local
rewrite, the server's query log settings) with its work directory on the filesystem under test, asked 200 queries a second
from the phone itself, 20 s with the disk idle and then 40 s while fio wrote to the same filesystem (one buffered 1 MiB
sequential writer and one 4 KiB writer with `fsync` after each). 5 rounds per arm, order rotated. Every run wrote about
2.9 MB of query log. Medians:

| Test | ext4 `mq-deadline` | ext4 `none` | ext4 `fast_commit` `mq-deadline` | ext4 `fast_commit` `none` | f2fs `mq-deadline` | f2fs `none` |
|---|---|---|---|---|---|---|
| idle p50 / p99 (ms) | 0.8 / 1.5 | 0.8 / 1.4 | 0.8 / 1.5 | 0.9 / 1.6 | 0.8 / 1.6 | 0.8 / 1.5 |
| loaded p50 (ms) | 1.0 | 1.0 | 1.0 | 1.0 | 1.1 | 1.0 |
| loaded p99 (ms) | 8.1 | 8.1 | 8.1 | 8.6 | 9.8 | 10.3 |
| loaded p99.9 (ms) | 18.1 | 16.2 | 15.4 | 16.2 | 55.0 | 51.3 |
| loaded max (ms) | 26.7 | 25.2 | 26.8 | 24.4 | 83.7 | 89.4 |
| queries lost | 0 | 0 | 0 | 0 | 0 | 0 |
| load: sequential MB/s / `fsync` IOPS | 201 / 1.9 | 202 / 1.2 | 202 / 1.9 | 203 / 1.1 | 204 / 1.4 | 202 / 1.4 |

- **f2fs has the worse DNS tail under heavy writes**: p99.9 about 3x ext4 (ranges apart with `mq-deadline`, 43 to 65 ms
  against 16 to 20; very wide with `none`, 14 to 97), maximum about 3x, p99 1.2 to 1.3x. Why was not investigated.
- **The scheduler makes no measurable difference** to DNS latency here, nor does `fast_commit`.
- Idle, all arms are the same.

Limits: the load is far above what the server does; its sequential writer starved the `fsync` writer (1 to 2 IOPS), so
this is mostly a test of buffered writeback; queries did not cross the network; no upstream and no blocklist; the
filesystem is a loop file on the root (LUKS and ext4 under every arm). The server's own AdGuard was not queried.

## zram algorithms, `-mtune` and the boot time (2026-12-20, issues #32, #38, #47)

Image `26122001`, Linux 7.3.0. Nothing was flashed. Medians of 3 runs, `cpu0` is a Cortex-A55, `cpu6` a Cortex-A76.

**zram** (#32). A spare zram device (the one in use was not touched), 256 MiB taken from a tar of `/usr/bin`, `lib`
and `share`, `dd` with `oflag=direct` / `iflag=direct`, 1 MiB blocks, one stream:

| algorithm | A55 write / read (MiB/s) | A76 write / read (MiB/s) | ratio |
|---|---|---|---|
| zstd 1 | 44 / 138 | 132 / 384 | 2.24x |
| zstd 2 | 43 / 131 | 128 / 374 | 2.28x |
| zstd 3 (in use) | 34 / 133 | 106 / 371 | 2.29x |
| lz4 | 131 / 537 | 326 / 1141 | 1.81x |
| lzo-rle | 139 / 519 | 329 / 954 | 1.81x |

zstd 1 writes about 25 % faster than zstd 3 for 2 % less ratio; lz4 is 3 to 4 times faster and holds about 21 % less.
The swap in use held 0 B with 2.4 GB free, so the default was not changed. Limits: files, not process memory; no
memory-pressure run.

**`-mtune=cortex-a76.cortex-a55`** (#38), userspace only: zstd 1.5.7 built twice with GCC 16.2, `-O2`, static, and
`zstd -b<level> -i3` on 32 MiB of the same kind of sample. Compression changed by 0 to 0.8 %, decompression by 0.4 to
2.8 % (the larger values on the A55). Level 3 on the A76 is not counted (cut output). The kernel was not measured:
that needs a flash of each build.

**Boot** (#47), one boot: 14.5 s firmware, 0.3 s loader, 1.2 s kernel, 6.3 s initrd, 28.6 s userspace, 50.9 s in
all (about 2 min on 2026-11-28). `graphical.target` is reached 4.9 s into userspace; the rest of the 28.6 s is
`hanoip-usb-role` (26 s), which does not hold the target. What fixed the old 92 s was not identified.
`hanoip-dns-warm` (3 min) runs after boot. `hanoip-dashboard` fails and restarts 4 times until Tailscale has an
address.

The owner chose lz4 for zram and to adopt `-mtune` (2026-12-20); both are on the phone since image `26122003` (the same day).

**What held the boot for 92 s** (#47): the mount units of the NAS disk (`nofail`, the default 90 s device timeout) with
Syncthing and Samba requiring them; the 2026-11-28 boot logged `hd-a` and `hd-b` timing out. They were removed with the
NAS (commit `ec77012`). Inferred from the units and that log, not reproduced. What is left of the 27 s to
`graphical.target`: firmware 14.5 s, initrd 6.3 s (2.4 s until the UFS partitions appear, 2.1 s unlocking LUKS),
userspace 4.9 s. With a hub on the cable `hanoip-usb-role` waits 20 s for a PC before taking the host role, so the
cable network comes later, at about 36 s of the kernel's clock.

**`-mcpu` against `-mtune`** (#38, 2026-12-20). Same zstd 1.5.7 test, three builds (`-O2`, plus `-mtune` or `-mcpu`
with `cortex-a76.cortex-a55`), 3 rounds in rotating order, levels 1, 3 and 9. Change against plain `-O2`:

| core | compress `-mtune` / `-mcpu` | decompress `-mtune` / `-mcpu` |
|---|---|---|
| A55 | -0.3 to +0.2 % / -0.8 to 0 % | +1.9 to +2.4 % / +1.7 to +2.9 % |
| A76 | 0 % / -0.3 to +0.6 % | +0.4 to +0.8 % / +0.5 to +0.7 % |

`-mcpu` gave nothing over `-mtune` here, so `-mtune` stays everywhere.
