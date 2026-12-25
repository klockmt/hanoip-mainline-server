# Duranium on the hanoip: the plan

Hand-off for the work that follows the persistent mainline boot (2026-11-08). Read `AGENTS.md`, `docs/STATUS.md` and
`docs/MAINLINE.md` (sections 7 to 7e) first; `docs/PITFALLS.md` before touching U-Boot, the mainline root, the slots
or a flashing script. Steps are in order. Each one ends with a test (`scripts/test-*`), a commit on `beta` and, when
it touches the phone, evidence written into `docs/MAINLINE.md`.

## Current state (2026-11-14, release v1.0.0)

**Since v3.0.0 (2026-12-21) the ABL starts Duranium itself:** U-Boot, `blkmap`, systemd-boot and its entries are out of the boot path, and the
fallback is the other slot. [`MAINLINE.md`](MAINLINE.md) 7i has how, [`HOMELAB.md`](HOMELAB.md) how to update. What follows was written before that.

Duranium is the running server: image `26111401` (device package `pkgrel 57`, kernel 7.3.0) in `userdata`, `26111304` as
the fallback, delivered with `systemd-sysupdate`. Everything below is the plan and the dated log of how it got there;
where an older section says "not built" or "still open", the later sections and [`STATUS.md`](STATUS.md) hold. The most
recent are "Where it stands (2026-11-12)", "Update 26111103", "Update 26111201", "USB host at 480 Mbit/s with two hubs"
and "Image `26111401`". Removed on 2026-12-18: Samba, Syncthing and the NAS disk (see the last section). Still to do: the new U-Boot in `boot_a`, and the
tests that break a boot on purpose beyond the ones already run.

## What the user decided

- **2026-11-07:** mainline is the goal. Its base (the kernel patches, configs and U-Boot board diffs) is this
  project's own and lives in `kernel/mainline`; never name anyone as its author.
- **2026-11-08:** Nura's Duranium becomes the server, **in all of `userdata`, in place of the 4.14 server**, after a
  verified backup of the 4.14 root. Duranium comes before moving the services to the Alpine mainline root.
- **2026-11-08:** slot a must stay a working second slot: after a complete boot from slot a, `qbootctl -m a` may write
  the GPTs of LUN 4 and LUN 2 (`98-hanoip-ml-slot.start`, the exception in `AGENTS.md`).
- **Before `userdata` is written, ask the user again**, with the backup verified and the image tested as far as it
  can be without `userdata`. Until then the 4.14 on slot b is the server, and every mainline boot keeps `userdata`
  read-only.

## Where things stand (2026-11-08, `beta`)

| Piece | State |
|---|---|
| Slot b | Active and successful: the 4.14 server (`boot_b` = LUN 5, `sdf22`), every service up |
| Slot a | Successful: `boot_a` (LUN 4, `sde22`) holds our U-Boot at 0 and the kernel image (`INIT=super-root`) at 16 MiB; the ABL boots it with no PC, SSH in about 113 s |
| Mainline root | Alpine edge + pmOS repo, OpenRC, in super's approved region (`sdb23`, offset 1174405120, size 2516582400); written by `scripts/mainline-make-root` from the 4.14 |
| `userdata` | `sdb24` (LUN 1), 116 GB: a GPT image with 4096-byte sectors holding the 4.14's boot (503 MB) and root (115 GB, 4.2 GB used) |
| U-Boot | `scripts/build-mainline-uboot` (built then from sm7150-mainline/u-boot `tauchgang` at `f8c04469` plus the board diffs, tree `a38f1757`; since issue #36 from upstream U-Boot plus the series in `kernel/mainline/uboot/base`, `MAINLINE.md` sections 7f and 7g), already with the EFI loader, `bootefi`, the EFI boot manager, `blkmap` and FAT |
| Kernel | `scripts/build-mainline-kernel`: kernel.org 7.3 + the 195 patches in `kernel/mainline/patches`, trees `30fd2ef8` (v7.3) and `0cf5808c` (patched), `kernel/mainline/config-7.3-hanoip` plus `kernel/mainline/server.config`; it already has `EFI_STUB`, `EFI_ZBOOT`, dm-verity, EROFS, dm-crypt, overlayfs and efivarfs |

## What Duranium is (`docs/MAINLINE.md`, section 7e)

- Built with mkosi by [`duranium-build`](https://gitlab.nura.eco/nura/duranium-build) (`scripts/build-image.py
  device-<name> ui-<ui> --release=edge`). It clones Nura's pmaports and resolves the device package, its first
  `device-<name>-kernel-*` subpackage and its `deviceinfo` (architecture, sector size, `deviceinfo_dtb`) from there.
  `git clone` works; the web pages sit behind a bot check (Anubis), so read them in a browser.
- systemd throughout, the initramfs too. Boot: U-Boot's EFI, systemd-boot on the ESP, a UKI (kernel, initramfs,
  command line, DTBs as `.dtbauto`; systemd-stub picks the one whose `compatible` matches what U-Boot passes). A new
  image that fails twice falls back to the previous one.
- Disk (`mkosi.repart`): ESP 1 GB, `/usr` verity 400 MB, `/usr` 5 GB (EROFS) in the image; on first boot
  systemd-repart adds slot B (5.4 GB) and the root on LUKS2 over the rest. 16 GB minimum. On phones the raw image goes
  into `userdata` and U-Boot's `blkmap` presents `userdata` as the disk.
- LUKS2 is created with a blank passphrase and unlocks by itself. The first-boot wizard (f0rmz) creates the user and
  offers a passphrase **on the screen**: a headless image must do that step another way.
- Built images exist only for other devices (fairphone-fp5/fp6, google-sargo, oneplus-enchilada/fajita, x86_64...).
  The kernel package must put `vmlinuz` in `/boot`, the DTBs in `/boot/dtbs/`, the modules in `/usr/lib/modules/`
  (`mkosi.prepare` moves them into the UKI). `duranium-build` was read at commit `cdaf2da0`.

## The steps

### 1. A pmaports package of our 7.3 kernel

**State (2026-11-08, `beta`):** written and tested without the phone. Package `linux-motorola-hanoip-mainline` in
`pmaports/device/testing/`; `scripts/test-mainline-kernel-package` checks its copies, its trees, its tarball list and
its install paths, and its mutations were each caught. **Not built yet.** Still open, in order:
- Build (the user runs it, `pmbootstrap` needs sudo): `scripts/setup-pmaports`, then
  `scripts/pmb build --force linux-motorola-hanoip-mainline`. Do not activate envkernel.
- Compare with `$HANOIP_SRC_DIR/hanoip-mainline-7.3/out`: the DTB must come out `900e11eb…` (it held across GCC 13.3
  and 16.2). `Image` will differ, since Alpine's cross GCC is not the host's: compare the module list and the `.config`
  without the compiler lines.
- Boot evidence before step 5 depends on it: one RAM-only `fastboot boot` of the built `Image` (the method in
  `docs/MAINLINE.md`, section 7). Not done.
- Not run: the package's `makedepends` on a clean chroot, and `depmod` with the zstd modules on the phone's `kmod`.
- Step 2 changes `kernel_mainline` in `device-motorola-hanoip`, which still depends on `linux-postmarketos-qcom-sm7150`.
  The mainline subpackage must come first: `pmaports.py` takes the first `device-<name>-kernel-*`.
- Duranium's `mkosi.prepare` takes `/boot/vmlinuz` (moved into `usr/lib/modules/*/`) and the DTB from `/boot/dtbs`:
  the package installs both where it looks. Check this again when the image is built, not before.

`linux-motorola-hanoip-mainline`, next to the 4.14's `pmaports/device/downstream/linux-motorola-hanoip`, modelled on
Nura's `device/community/linux-postmarketos-qcom-sm7150/APKBUILD`:
- sources: `linux-7.3.tar.xz` from kernel.org and, from this repository, the 195 patches in `kernel/mainline/patches`,
  `kernel/mainline/config-7.3-hanoip` and `kernel/mainline/server.config` (copied into the package directory, or
  referenced from it). The checksums with `pmbootstrap checksum`.
- `prepare()`: `git am` the patches (one has a rename, none is binary) and check both trees, as
  `scripts/build-mainline-kernel` does; merge the config with `merge_config.sh` and `olddefconfig`.
- `build()`/`package()`: `Image`, modules and `qcom/sm7150-motorola-hanoip.dtb`; the out-of-tree
  `hanoip_mmi_unit_info` (`kernel/mainline/extra/`, SMEM item 134, needed by the modem); install like the Nura
  package (`modules_install zinstall dtbs_install`, the hanoip DTB under `/boot/dtbs/qcom/`).
- Decided (2026-11-08): from source, not `--envkernel`. envkernel bind-mounts the source tree and needs the kbuild output
  inside it, and it forces `pkgrel=0`; a source package builds from this repository's copies alone.
- Test: a `scripts/test-*` that the package pins the same commit and trees as `scripts/build-mainline-kernel`; build
  it and compare `Image`, the DTB and the module list with `$HANOIP_MAINLINE_DIR/out`.

### 2. The device package for mainline

**State (2026-11-08, `beta`):** done in commits f5281e7 and 284fe19. The subpackage `kernel_mainline` now comes first and depends
on `linux-motorola-hanoip-mainline`; `deviceinfo` has the mainline overrides (`deviceinfo_dtb_mainline`,
`deviceinfo_kernel_cmdline_mainline`, `deviceinfo_generate_bootimg_mainline="false"`,
`deviceinfo_flash_kernel_on_update_mainline="false"`). Firmware stays local (gitignored, from `$HANOIP_COLLECTION_DIR`).
- Test: `scripts/test-deviceinfo` extended for the mainline overrides (commit 284fe19).

### 3. systemd units for the phone's own pieces

**State (2026-11-08, `beta`):** the pieces are packaged, still as OpenRC. `device-motorola-hanoip-mainline`
(commits `2ea3e8d`, `59a2196`, `f81c1c9`) carries the thirteen files of `kernel/mainline/root-overlay` as copies, each
identical to the overlay and in git, which `scripts/test-device-mainline-subpackage` checks together with the install
paths and modes; `amove` in `mainline()` keeps them out of the 4.14 server's package. What ships is what the Alpine
root in super runs today: `/etc/init.d` and `/etc/local.d` scripts, the two binaries, the module blacklist,
NetworkManager's configuration and chrony's dispatcher. Duranium is systemd, so the units are still to write. In order:
- Decide what survives. `05-hanoip-ml-guard` (every disk read-only except super), `20-hanoip-deadman` (back to the
  server after 15 minutes) and `99-hanoip-ml-up` (stage 1's boot deadline) exist because the Alpine root in super is a
  development root that must never write `userdata`; Duranium lives in `userdata`, so the guard's rule, and the matching
  line of `AGENTS.md`, ends at the switch, the boot deadline is stage 1's, and the battery needs only the charge limit,
  not the reboot under 50 %.
- Write the units: `hanoip-efs` (the modem's EFS copied to `/run/efs`), `rmtfs` and `tqftpserv` (served read-only),
  `hanoip-modem` (SMEM item 134, the remoteprocs, IPA and ath10k, `Before=NetworkManager`), `hanoip-charge`
  (`Restart=always`, the modules and the debugfs mount), `hanoip-usb-net` (the configfs gadget and `unudhcpd`),
  `hanoip-slot-mark` (oneshot after sshd, `systemctl is-active` instead of `rc-service`), `hanoip-bot`, and
  `RuntimeWatchdogSec=` in `systemd.conf.d` in place of the watchdog daemon. NetworkManager runs
  `dispatcher.d/50-hanoip-ml-chrony` under systemd too, from `/usr/lib` (`/etc` is `noexec` there; PITFALLS).
- Build the mainline kernel package (step 1) so the modules the units load exist.
- Test on the phone once the Duranium image boots.

### 4. A Duranium image for the hanoip

- `duranium-build` with the mkosi container (`scripts/mkosi-container`, podman) or Arch's mkosi 27.1; our packages
  through a local apk repository the build can read; `ui-console`.
- Headless first boot: the user with the SSH key from the server, no f0rmz on the screen, the blank LUKS2
  passphrase kept (it unlocks by itself).
- In the image: openssh, NetworkManager, Tailscale, nftables, AdGuard Home, Samba, Syncthing, the Telegram bot.
  Secrets (`/etc/hanoip/telegram.env`, Tailscale's state, Wi-Fi profiles) come from the phone at install, never from
  git.
- Test: build it, list its partitions and check the UKI holds the hanoip DTB and our kernel.

### 5. U-Boot boots Duranium

- An environment like `qcom-phone.env`: `scsi scan`, `part start`/`part size` of `userdata`, `blkmap create root`,
  `blkmap map root 0 <size> linear scsi <dev> <start>`, then the EFI boot manager or `bootflow scan`. Keep
  `bootdelay=-2`, `scsi dev` before `scsi read`, the unfed watchdog and the Volume Down menu that stops it.
- Before `userdata` holds Duranium, test what can be tested: a RAM boot of this U-Boot finds `userdata` through
  `blkmap`, finds no ESP and resets to slot b.

### 6. Slot b becomes the rescue system

Until the switch, slot b stays the 4.14. At the switch, `boot_b` gets our persistent U-Boot and the Alpine root's
kernel image, so a Duranium that fails falls back to the Alpine root in super (Wi-Fi, Tailscale, SSH). The U-Boot
environment reads `boot_a` by name now; a slot-b copy must read `boot_b`. Back up `boot_b`, `vendor_boot_b` and
`dtbo_b` first.

### 7. Back up the 4.14 server

**State (2026-11-08, `beta`):** done once with `scripts/backup-server`. In `$HANOIP_BACKUP_DIR/server-4.14-20261108`
(folder 700, files 600): `root.tar.gz` (1.7 GB, 24,228 entries, no swap file), `boot.tar.gz` (57 MB), `packages.txt`
(534 packages) and `runlevels.txt`. The hashes matched on both sides, `/etc/apk/world` restored from the archive equals
the phone's, and the phone's copy was removed. The services kept running, so a database written during the tar
(AdGuard's statistics, Syncthing's index) may be caught mid-write; tar skipped 3 Samba sockets. Run it again right
before step 8, so the backup holds the server's last state.

- What: the root inside `userdata` (4.2 GB used): service configs and data (AdGuard Home, Samba, Syncthing, the bot,
  `hanoip-status`), `/etc`, `/home`, `/var/lib`, plus the list of installed packages.
- How: a file-level archive, transferred throttled (`pv -L 1m` over USB, or over the tailnet), stored in
  `$HANOIP_BACKUP_DIR`, its hash checked on both sides, one file restored as a test.

### 8. Write Duranium into `userdata` (only after asking the user again)

- Motorola's fastboot refuses `userdata`: write the raw image through the Lineage recovery with `dd` and check the
  hash, as `scripts/flash-rootfs` does for the 4.14's GPT image (extend it rather than write a new one), or from the
  Alpine rescue root once the user approves that.
- Then: first boot, SSH, the services restored from the backup, a reboot, an A/B update and its rollback tried once.
  Write the evidence into `docs/MAINLINE.md` and `docs/STATUS.md`, and retire the 4.14 in the README.

## State of the overnight run (2026-11-09, `beta`)

Everything up to the write of `userdata` is done and tested without it; the write itself was refused by the tool's safety
check (irreversible), so it waits for the user. What exists:
- Step 1 built: `linux-motorola-hanoip-mainline-7.3-r0.apk`, DTB `900e11eb…`, the same 863 modules as the host build. Not yet
  booted from the package's own `Image` (the boots so far used the host build, same sources).
- Steps 2 and 3: the device package (pkgrel 47) builds with `scripts/pmb build --force device-motorola-hanoip`; its mainline
  subpackage ships the USB gadget, the boot-health check, the modem and charge units, and the UKI's command line.
- Step 4: `scripts/duranium-image` builds a console image in Nura's container in about 150 s: 6.4 GB, 4096-byte GPT, ESP
  with `EFI/BOOT/BOOTAA64.EFI` and one UKI without a DTB of its own, `/usr` verity and EROFS, vendor firmware, the login user, root by
  key, wizard skipped. Inspected from the outside (UKI sections, command line, files in the EROFS); never booted.
- Steps 5 and 6: the U-Boot with the blkmap/EFI environment is in `boot_a` and `boot_b` of the phone (same image, the ABL's slot
  decides). On slot a with the 4.14's userdata it found no ESP and booted the rescue root (seen: SSH over USB, kernel
  7.3.0-sm7150, slot `_a`). The positive path (an ESP in userdata) is untested.
- Step 7: fresh backup `server-4.14-20261109-final` (hashes equal on both sides), and `boot_a`/`boot_b` as they were.
- Left as it was found: boot_b was put back from its backup, slot b is active and the 4.14 server runs again (every service
  up at 00:17). `boot_a` keeps the new U-Boot, which behaves as the old one while userdata holds no ESP.

To finish (needs the user's yes, because it replaces the 4.14 server's userdata):
1. `scripts/reboot-bootloader`; `fastboot flash boot_b $HANOIP_MAINLINE_DIR/out/boot_a-duranium.img` (the rescue slot must not
   be the 4.14 any more); `fastboot set_active a`; `fastboot reboot` (slot a boots the rescue root while userdata has no ESP).
2. `scripts/duranium-write-userdata` (about 15 minutes), then `qbootctl -a a` from the rescue root or `fastboot set_active a`
   so slot a is not marked successful, then reboot: U-Boot finds the ESP, systemd-boot starts the UKI, `hanoip-health` marks the
   slot good once sshd and an address are up, and reboots after ten minutes when they are not.
3. If the DTB choice is wrong (no boot, no USB), `HANOIP_UKI_DTB=1 scripts/duranium-image` keeps the package's DTB in the UKI.

## State after the first write of `userdata` (2026-11-09, paused by the user)

**Done**
- `userdata` now holds the Duranium image (6.4 GB, written with `scripts/duranium-write-userdata` from the rescue root, 718 s,
  SHA-256 read back equal). The 4.14 server is no longer on the phone: its backup is `server-4.14-20261109-final` in
  `$HANOIP_BACKUP_DIR` (hashes checked again before the write); `boot_b` was backed up before it got the rescue U-Boot.
- Slot b is the rescue (`boot_b` = `boot_a-duranium.img`, the Alpine root in `super`, SSH over USB and Tailscale only); slot a
  is the active slot and tries Duranium first. The services of the 4.14 (AdGuard DNS, Samba, Syncthing, the bot) are down until
  Duranium boots.
- First boot of slot a: U-Boot found the ESP through `blkmap`, systemd-boot started the UKI and the package's own kernel ran
  (the EFI path is proven up to the kernel), then it oopsed at 0.46 s in `fbcon` -> `simplefb_hanoip_imageblit` writing to
  `ffff00001c000000` (level 2 translation fault); the ABL fell back to slot b. Read from `/sys/fs/pstore/console-ramoops-0`
  in the rescue root.
- Cause: patch `0121-hanoip-simplefb` writes the framebuffer at `0x9c000000` through the linear mapping. The legacy boot leaves
  that RAM mapped (`/proc/iomem`: inside `System RAM`); the EFI memory map from U-Boot reserves it, so it is not mapped.
  The DTB in the UKI is not the cause (`HANOIP_UKI_DTB=1` would not help).
- Fixed and committed on `beta`: the patch (both copies) takes the linear mapping only when
  `pfn_is_map_memory()` is true, otherwise `ioremap_wc`; the patched tree is now `0cf5808c` (was `276fbce0`, only that line
  differs), `pkgrel=1`, `scripts/test-mainline-kernel-package` fails on the old patch and passes on the new one. A write script
  bug found on the way is already committed (the rescue root's own loop over `super` stopped it).

**Left, in order**
1. Done: the sums, the fix and its test, the PITFALLS row and the CHANGELOG `Fixed` line.
2. Build (the user runs it): `scripts/pmb build --force linux-motorola-hanoip-mainline`, then `scripts/duranium-image`.
3. `grep` the patches for the same class of bug: `phys_to_virt`, `__va`, hard-coded `0x9...` addresses, anything that assumes
   a reserved region is mapped. The next EFI-only crash costs a 15-minute write.
4. `scripts/duranium-write-userdata` again (safe while no boot reached userspace: systemd-repart has not touched the GPT yet),
   `fastboot set_active a`, reboot, watch for SSH. Once a boot reaches userspace, a full rewrite wipes what repart created.
5. Then: first boot checks, services restored from the backup, a reboot, the A/B rollback once, `docs/STATUS.md` and the README.

## State after the second write of `userdata` (2026-11-09, evening, `beta`)

**Done and seen on the phone**
- The kernel package with the framebuffer fix (`linux-motorola-hanoip-mainline-7.3-r1`) and a new image were built; the UKI's
  kernel is byte-identical to the package's `vmlinuz`, the DTB `900e11eb…`. The 4.14 backup's hashes were checked, then
  `userdata` was written again from the rescue root (718 s, SHA-256 read back equal). Slot a active.
- Slot a boots Duranium through EFI to `Duranium login:` on the screen: the framebuffer oops is gone. Nothing could reach the phone
  at first, because the units were not enabled (`docs/PITFALLS.md`: mkosi's `systemctl preset-all` removes enable links in
  `/etc`). The systemd-boot menu has a `debug-shell` entry: a telnet shell in the initramfs on `172.16.42.1:23`; from there the
  root was mounted read-only (`/dev/mapper/root`, blank-passphrase LUKS) and its journal read.
- Fixed live (the image on the phone is r47-based and still has no preset): links for `hanoip-usb-gadget` (in the mutable `/etc`
  under `/var/lib/extensions.mutable`), then `systemctl enable` for `hanoip-health`, `hanoip-charge`, `hanoip-modem` and `tailscaled`.
  Fixed in the package for the next image: preset `10-hanoip.preset`, `device-motorola-hanoip` `pkgrel=49` (**not built**: `pmbootstrap`
  needed sudo and the password in `.env` was refused that evening).
- Checked after a reboot of Duranium: it comes back by itself, SSH over USB (`root`, key), `hanoip-health` marks slot `_a` good,
  Wi-Fi (the two profiles from the 4.14 backup, copied with mode 600), Tailscale with the node state from the backup (same name,
  SSH over the tailnet), port 22 closed from the LAN, nftables with the USB/tailnet SSH rules. The tailnet host key changed (new
  system): its fingerprint was compared with the one seen over USB, then the old `known_hosts` entry was replaced.

**Still open**
1. AdGuard Home (the household's DNS), Samba, Syncthing and the Telegram bot are **not in the image** and are down. They have to be added to the
   image's package list and the data restored from `server-4.14-20261109-final` (`/var/lib` of each, `/etc/AdGuardHome.yaml`, Samba's config).
2. `hanoip-pd-mapper` fails with "no pd maps available": the firmware's protection-domain maps are not in the image. Wi-Fi works without it.
3. Rebuild the package (`scripts/pmb build --force device-motorola-hanoip`, needs sudo) and the image, and check offline that the
   confext has the three enable links, before the next write. A write is now only needed for a changed image: A/B update and its rollback are untested.
4. The login user has no sudo (by design); administration is `root` over USB.

## Rules that stay

- `scripts/check-repo` before every commit and push; one commit per change; English `type(scope): summary`; no AI
  mentions, no `Co-Authored-By`; push only to `beta`, contributors only `klockmt`.
- Personal data only in `.env` (`$HANOIP_*`); never print or commit keys, passwords, tokens, serials or MACs. The
  ABL's command line in the DT (`u-boot,abl-bootargs`) holds the serial and the MACs: read only
  `androidboot.slot_suffix` from it.
- Writes from mainline: super's region (bounded loop, hashes outside before and after) and the `qbootctl` exception
  only. `qbootctl` with no arguments is not read-only.
- Never wipe or factory-reset; inspect and hash every partition before writing it; large USB transfers throttled.

## Lessons from 2026-11-08 that matter here

- A key is pending at U-Boot's autoboot: `bootdelay=-2`. Read U-Boot's own console with `fastboot oem console`.
- `scsi read` reads the current device: `scsi dev` first. UFS LUN 0 (16 MB) answers slowly under mainline.
- The unfed watchdog bites about 50 s after U-Boot starts (it programs 30 s).
- `fastboot getvar` without a device waits forever: wrap it in `timeout`, watch `lsusb`. `fastboot getvar all` prints
  the serial number: filter it.
- `tailscale ping` gets no reply from this node; SSH over the tailnet works.
- A GPT can be checked read-only by dumping its first 6 and last 5 sectors (4096 bytes) and checking both header
  CRCs, both entry-array CRCs and that the two arrays match: that showed `qbootctl -m a` changed only A/B bits.

## State of the preparation for the single-system server (2026-11-09, night, `beta`)

The goal the user set: Duranium is the only system on the phone (both Android slots), with everything the 4.14 server did, SSH
guaranteed, tested, and then a v1.0.0 only with the user's yes. **Written and tested without the phone** (each with a
`scripts/test-*` that fails on the old state): the heat protection, LED and `/status` on the 7.3 sysfs; units for AdGuard Home,
Samba, Syncthing, the heat protection, the LED, the bot (each off until its restored data or its disk is there) and the NAS mounts;
the 4.14 package list plus `fastfetch` and `lstopo` (`hwloc-tools`) in `device-motorola-hanoip-mainline`; what a headless server does
not need switched off (avahi, rtkit, oomd, getty, LLMNR/mDNS, core files, backlight); a PAM service for sudo-rs; the login user as
1001 (hdshare owns 1000); the pd-mapper maps in the image script; `scripts/restore-server` (data, `password`, `harden`); and the U-Boot
environment that tries Duranium first from both slots with the Alpine root in `super` as the last resort.

**Not done, and why** (nothing below was run on the phone): the build needs `pmbootstrap` with the PC's sudo (the agent's attempt to
read that password was refused by the harness, so the user runs it); the image, the rewrite of `userdata`, `restore-server`, the
flash of `boot_a`/`boot_b` and every stability test come after it. The password step and `harden` were refused as well, and are
left to the user. In order:

1. `scripts/setup-pmaports`, then `scripts/pmb build --force device-motorola-hanoip` (the kernel package is unchanged: r1), then
   check `ls $PMB_WORK/packages/edge/aarch64 | grep 'device-motorola-hanoip.*-r49'`.
2. `scripts/duranium-image`; look inside before writing: the confext's `/etc/passwd` must give `syncthing` and `adguardhome` any ID
   (not 105/106 if chrony or dnsmasq hold them), `etc/pam.d/sudo`, the preset, the units, the `*.jsn` maps in the firmware directory.
3. `scripts/duranium-write-userdata` from the rescue root (the same flow as the first two writes), `fastboot set_active a`.
4. `scripts/restore-server`, then `scripts/restore-server password`, then `scripts/hanoip-sudo 'id -u'` over the USB **and** over the
   tailnet; only then `scripts/restore-server harden`. Reboot once and check `systemctl is-system-running` = `running`.
5. Back up `boot_a`, `boot_b`, `vendor_boot_*`, `dtbo_*` to `$HANOIP_BACKUP_DIR` with `SHA256SUMS`, then
   `scripts/build-mainline-uboot`, `scripts/mainline-boot-a-image` (`DRY_RUN=1` first) and flash `boot_a` and `boot_b` only; prove
   each slot (`fastboot set_active b`, reboot, `fastboot getvar slot-successful:b`) and then the Alpine last resort.
6. The stability tests of the plan (10 reboots, panic, watchdog, A/B update and rollback, network, services, soak), each finding with a
   test and a row in `PITFALLS.md`; then the v1.0.0 question to the user.

## State on 2026-11-11 (`beta`): Duranium is the running system

The image built on 2026-11-09 (`IMAGE_VERSION=26110901`, device package `pkgrel 49`) was written to `userdata` and restored
(`scripts/restore-server`, `password`, `harden`) on 2026-11-10; steps 1 to 4 of the list above are done. Checked on the phone on
2026-11-11 over the USB cable, without the NAS disk:

- Slot `_a`, kernel `7.3.0-sm7150`, `systemctl is-system-running` = `running`, no failed unit, on three boots in a row;
  `hanoip-health` marked the slot good each time. `watchdog.open_timeout=300`, `panic=5`, `RuntimeWatchdogSec=20`.
- Access: `scripts/hanoip-sudo 'id -u'` prints 0; `sshd -T` gives `permitrootlogin no`, `passwordauthentication no`; a login as
  root with the key is refused. Root's `authorized_keys` comes back at every boot (the image's tmpfiles line copies it), so
  `harden` does not remove it for good; it is unused while `PermitRootLogin no` stands.
- Network: Wi-Fi and Tailscale up by themselves; from the PC on the same LAN no TCP port of the phone answers, while it answers
  ping. SSH over the tailnet was not tried: the PC was logged out of the tailnet.
- Services active: AdGuard Home (`127.0.0.1:53` and `:3000`, resolves a name), `hanoip-charge` (78 %, not charging, on the
  cable), `hanoip-thermal`, `hanoip-led`, `hanoip-bot` (its unit; no command was sent from Telegram), zram (zstd, 5.2 GB),
  `systemd-timesyncd` for the clock (chrony is not used on Duranium). `smb` and `syncthing` are enabled and wait for the disk.
- `hanoip-status` prints every line; the cycle count reads `n/a` on the mainline gauge.

Three bugs found and fixed that day (rows in `PITFALLS.md`, checks in `scripts/test-duranium-boot`), applied to the phone's
`/etc` by hand and measured over two reboots; the package that carries them is `pkgrel 50`, **not built yet**:
the NAS mounts without `nofail` held sshd for 90 s (sshd at 101 s, now 12.8 s); the journal's limit lost to pmOS's 1 GB (501 MB,
now about 200 MB); and the kernel flooded the log trying to set the PMIC RTC (about 40 lines a second, now none).

Still open before a v1.0.0, in order: the NAS disk plugged in (the mounts, Samba from a client over the tailnet, Syncthing,
a reboot with and without it; #27, #28); the bot's commands from Telegram; step 5 above (back up and flash `boot_a` and
`boot_b`, prove each slot and the Alpine last resort); a build of `pkgrel 50` and its delivery as an A/B update, with one
rollback of a bad image; then the stability list of step 6 (ten reboots, panic, watchdog, Wi-Fi loss, a 24 to 72 h run).

### Later on 2026-11-11: the new U-Boot in `boot_b`, and what stopped the slot test

- Backup first: `boot_a`, `boot_b`, `vendor_boot_a/b` and `dtbo_a/b` read from the running Duranium into
  `$HANOIP_BACKUP_DIR/2026-11-11-before-uboot/` with `SHA256SUMS`, checked on both sides. Both boot partitions held the
  same image, `boot_a-duranium.img` of 2026-11-08 (`ea819e45…` over the whole partition), the U-Boot that tries Duranium
  on slot a only.
- `scripts/build-mainline-uboot` and `scripts/mainline-boot-a-image` built the image with the U-Boot that tries Duranium
  first from either slot. It was written to **`boot_b` only**, with `dd` from Duranium (the phone was on the hub, so no
  fastboot), and read back: the whole partition is `bc2c6276…`, the image padded with zeros. `boot_a` is unchanged.
- The new U-Boot **has not run yet**: slot b could not be made active from the phone. `qbootctl -s b` fails ("Failed to
  set active": the kernel has no `SCSI_UFS_BSG`, which changes the UFS boot LUN), and this build of qbootctl lists `-i`
  (write the GPT flags anyway) in its help but does not accept it. `xbl`, `xbl_config`, `abl`, `tz` and `hyp` are
  byte-identical in both slots, so the GPT flags alone would do. `boot_a` stays as it is until the new U-Boot has
  booted once: two slots with a U-Boot nobody has seen boot would leave no way back but the cable.
- To finish step 5 with the cable on the PC: `fastboot set_active b`, reboot, check Duranium comes up and
  `fastboot getvar slot-successful:b` says yes; then write the same image to `boot_a`, `fastboot set_active a`, check
  again; then the Alpine last resort from a RAM boot.
- `hanoip-health` on the phone runs the fixed script from `/etc/hanoip` through a drop-in
  (`hanoip-health.service.d/r50.conf`) until the image carries `pkgrel 50`; remove both then.
- The owner sent `/status` to the bot on Telegram and got the full report (Ethernet through the hub, 77 %, bypass).
- The hub's Ethernet works (`eth0`, `cdc_ether`); the NAS disk did **not** appear on the bus. The only storage device is
  the hub's own card reader (`05e3:0751`, no medium), and nothing sits on the SuperSpeed bus. Samba and Syncthing are
  still unchecked.
- Ten reboots in a row over the tailnet, with the three fixes in `/etc` and without the disk: SSH over the tailnet
  answered 58 to 60 s after `reboot` every time, sshd started 12.6 to 12.9 s into the boot, the slot was marked good
  ten times, no `disallowed SPMI` line. Nine boots ended `running`; one ended `degraded` because
  `bootmac@bluetooth.service` timed out, which is now masked in the package (`PITFALLS.md`).
- `scripts/pmb build --force device-motorola-hanoip` ran with the PC's sudo (the user approved the helper once), and
  `scripts/duranium-image` built an image from it.

### The A/B update to `pkgrel 52`, its rollback and a panic (2026-11-11, night)

- **Delivery.** `scripts/pmb build --force device-motorola-hanoip` (`pkgrel 52`), then
  `scripts/duranium-image --image-version=26111101` (without the option the image keeps the version in duranium-build's
  `mkosi.version`, and sysupdate offers nothing). Checked inside the image with `dump.erofs` before sending it: the
  tmpfiles line, the `nofail` mounts, `90-hanoip.conf`, the health script and the empty udev rule. The three files
  sysupdate wants (`…usr-arm64-verity.<uuid>.raw.zst`, `…usr-arm64.<uuid>.raw.zst`, both compressed with `zstd`, and
  `….efi`) went to `/var/tmp/hanoip-update/` on the phone over the tailnet (777 MB in 107 s), hashes equal. The drop-ins in
  `/etc/sysupdate.d/*.transfer.d/10-hanoip-test.conf` point sysupdate at that directory (`Type=regular-file`); they stay,
  since no server publishes an image for this phone.
- **Update.** `/usr/lib/systemd/systemd-sysupdate update` wrote the free partition pair and
  `…_26111101+2-0.efi`. The hand-made fixes were deleted from the writable `/etc` layer
  (`/var/lib/extensions.mutable/etc`) first, so that the package's files are the ones in use. After `reboot`: SSH over
  the tailnet in 59 s, `IMAGE_VERSION=26111101`, `running`, nothing failed, sshd at 12.75 s, no SPMI line, the journal
  limit at 200 MB, the slot marked by the packaged `hanoip-health`, no `bootmac@bluetooth` unit, the boot entry renamed
  to `…_26111101.efi` (blessed). From the LAN no TCP port answers and root is refused.
- **Rollback.** A UKI broken on purpose (1 MiB of zeros in the middle of its `.linux` section) was placed as
  `…_26111102+2-0.efi`, the default entry. After `reboot` the phone came back by itself on 26111101, 117 s later, with
  the bad entry at `+0-2`; slot a stayed the ABL's slot. The bad file was removed. Which reset ended each failed try
  (the EFI stub returning, or the watchdog U-Boot leaves running) was not looked at.
- **Panic.** `echo c > /proc/sysrq-trigger` (through `systemd-run`: a background shell of the ssh session dies with it):
  "Kernel panic - not syncing: sysrq triggered crash", and the phone answered SSH on a new boot 197 s after the panic
  was armed, `running`, slot marked.
- **USB role after a reboot.** With the hub left plugged in, every boot leaves the port in the device role
  (`/sys/class/typec/port0/data_role` and `/sys/class/usb_role/a600000.usb-role-switch/role`), so the hub, its Ethernet
  and any disk are not there; the tailnet ran over Wi-Fi. Plugging the hub into the running system gives the host role.
  Writing `host` to the Type-C port changes nothing; writing `host` to the role switch brings the hub and `eth0` back.
  Nothing does that at boot yet: it must not take the USB network away from a PC on the cable, which is the way in
  when everything else is down, and that half cannot be tried without the cable. Open.
- **Not done:** the NAS disk (it never appeared on the bus, in either role); slot b and `boot_a` (the cable); a boot
  with sshd down (the health script's reboot after ten minutes is only covered by `scripts/test-duranium-boot`); a
  watchdog test on Duranium; Wi-Fi loss; a 24 to 72 h run.

### The NAS disk, once it was switched on (2026-11-12, 00:00 UTC)

- The disk (`152d:0583`, 465.8 GB, btrfs `hd-a` and `hd-b`) appears on the hub and both units mount it by hand
  (`systemctl start`), read-write with `compress=zstd`; `smb` and `syncthing` start. A disk that arrives after the boot is
  **not** mounted by itself: the mounts are only tried at boot.
- `/mnt/hd-a/obsidian` belonged to the 4.14's number for syncthing, which is `adguardhome` here: the owner step of
  `scripts/restore-server` had run while the disk was away. Done by hand with the same command; Syncthing then scanned
  the folder ("Ready to synchronize"). No file on the disk is left without a user or group.
- Samba: port 445 answers over the tailnet and not on the LAN (Wi-Fi and Ethernet addresses), and an anonymous
  `smbclient -L` is refused. A login with the share's password from a client was not tried.
- After the forced host role (the entry above) the whole hub is at 12 Mbit/s and a raw read of the disk did not finish
  256 MB in 90 s. The services were stopped and the disk unmounted again, so the hub can be unplugged and plugged back
  in, which is what gave 480 Mbit/s earlier that evening.

## Where it stands (2026-11-12): what is done and what a v1.0.0 still needs

The dated sections are the log; where one of them says "not built" or "still open", this section is what holds. The two
sections after this one ("Update 26111103" and "Update 26111201") are the detail of what is summed up here.

**The phone now.** Duranium image `26111201`, device package `pkgrel 54`, kernel 7.3.0, started by the new U-Boot from
`boot_b`, slot b marked successful, reached over the tailnet. `26111103` (`pkgrel 53`) is installed as the fallback.
`boot_a` still holds the U-Boot of 2026-11-08. The NAS disk is **not mounted**. Everything is on `beta`; `main` is at
v0.2.2.

**Done and seen on the phone:** the server's services except the two that need the disk; sudo for the login user, no
root login, no root `authorized_keys`, no port open to the LAN; an A/B update three times; the automatic rollback from
a broken boot entry; a kernel panic; `/status` from Telegram; the new U-Boot and slot b, with ten reboots in a row on
`26111103`; the status dashboard on the tailnet only, with its figures changing each second.

**Open, in the order to do it** (each needs what is in brackets):
1. [the hub unplugged and plugged back in] Mount the disk at 480 Mbit/s, start `smb` and `syncthing`, measure the read
   rate, `btrfs scrub`, a Samba login and a Syncthing sync from a client (#27). The dashboard's disk and scrub fields
   show `n/a` until then.
2. [the cable, and the owner's word] The same U-Boot image into `boot_a`, back to slot a, and the Alpine last resort
   from a RAM boot. The backup is `$HANOIP_BACKUP_DIR/2026-11-11-before-uboot/`.
3. [the cable, and a decision] The USB role at boot: with the hub plugged in, a boot leaves the port in the device role,
   so there is no Ethernet and no disk until someone plugs the hub in again. Whatever sets the host role must not take
   `usb0` away from a PC on the cable (#28). Only with it can the Ethernet-only path of `hanoip-health` be seen on the
   phone: the fix is in the image, proven by its test alone.
4. [the owner's word] The tests that break a boot on purpose: sshd down, the watchdog on Duranium, Wi-Fi loss. Each
   needs a fault that lasts one boot and its recovery written down first.
5. Ten reboots in a row on `26111201` (one boot was checked), and the dashboard page on a real phone screen.
6. [the owner] 24 to 72 hours without a restart.
7. `docs/HOMELAB.md` rewritten for Duranium (only its dashboard section is current); then `git log main..beta` to the
   owner and the release question (152 commits since v0.2.2 on 2026-11-12).

**How to make and deliver an update** (done once, 2026-11-11): `scripts/setup-pmaports`,
`scripts/pmb build --force device-motorola-hanoip` (the PC's sudo: the user approves it), `scripts/duranium-image
--image-version=YYMMDDNN`, look inside with `dump.erofs`, compress the `usr` and `usr-verity` files with `zstd`, copy
them and the `.efi` to `/var/tmp/hanoip-update/` on the phone, `/usr/lib/systemd/systemd-sysupdate update`, reboot.

## Update 26111103 and the slot b boot (2026-11-12)

- **Build.** `scripts/pmb build --force device-motorola-hanoip` gave `pkgrel 53` (the first try failed: the package did
  not create `/usr/share/device-motorola-hanoip` before writing the revision; fixed in `9040246`, with a check in
  `scripts/test-dashboard`). `scripts/duranium-image --image-version=26111103` built the image; inside it `pkgrel` reads
  `53`, `hanoip-health` counts `eth0`, the dashboard files are there, and the root line of the tmpfiles is gone.
- **Delivery.** The three files went to `/var/tmp/hanoip-update/` over the USB cable at 1 MB/s (`pv -L 1m`), hashes
  equal on both sides. Two helper files that the glob also sent were removed from the phone.
- **Update.** `systemd-sysupdate update` (with `sudo`) installed `26111103+2-0` on the free pair, which is slot b.
  `26111101` stays installed as the fallback.
- **Slot b.** `scripts/reboot-bootloader`, then `fastboot set_active b` and `fastboot reboot`. The boot came up on
  `26111103` (`usrhash=09779c4d`). `fastboot getvar slot-successful:b` answers `yes`, `slot-unbootable:b` answers `no`.
  The ABL reports `_b` (`/usr/bin/hanoip-ml-abl-slot`); `/proc/cmdline` always says `_a`, which is why the health
  script reads the ABL.
- **Ten reboots in a row** on slot b, each by `reboot` from Linux: all ten came back on `_b`, with SSH on the tailnet
  and the health mark set each time. Each one still showed `starting` at the check, waiting for the NAS disk devices
  (the mounts are `nofail`); `running` was reached after a while in the earlier checks.
- **Dashboard.** `hanoip-dashboard` listens on the Tailscale address only, port 8080: the page and `/api/status` answer
  from the tailnet, the USB address refuses, the LAN address does not answer. On slot b it reports `slot` `b` and
  `slot_successful` true, and `pkgrel` 53, read from the package file.

**Not done, and waiting for the owner:** writing `boot_a` with the new U-Boot (the backups are verified in
`$HANOIP_BACKUP_DIR/2026-11-11-before-uboot/`), and the tests that need a broken boot on purpose (sshd down, watchdog,
Wi-Fi loss). The 24-72 hour run is the owner's.

**Owner's report, 2026-11-12:** one full day in service, with one reboot in the middle, started by the owner. Measured on
the phone (UTC): the boot from 02:28 to 17:47 (about 15 h 19 min), the owner's `systemd-reboot` at 17:47:54, then the
boot up since 17:48 (6 h 06 min at 23:55). About 21 h 27 min of service across the two boots. The 24 h without a restart
is therefore **not measured yet**; it is open until one boot reaches 24 h.

## Update 26111201: the redesigned dashboard on the phone (2026-11-12)

- **Build.** `scripts/pmb build --force device-motorola-hanoip` gave `pkgrel 54`; `scripts/duranium-image
  --image-version=26111201`. Inside the image: `pkgrel` 54, the page with the 1 s period, the server with `slow_at`, no
  root line in the tmpfiles.
- **Delivery over the tailnet, without the cable.** The link went through a DERP relay (no direct connection, 90 to
  240 ms): the 700 MB file stopped at 27 MB and its hash differed. A loop that appends from the size the phone already
  has finished it; the three hashes were equal before `systemd-sysupdate update`. On a relayed link, copy with a
  resume and compare the hashes; on the cable or the same LAN the copy is direct.
- **Boot.** After `reboot`: `IMAGE_VERSION=26111201`, the ABL slot `_b` marked successful, sshd and
  `hanoip-dashboard` active, nothing failed. `26111103` stays installed as the fallback.
- **Dashboard.** From the tailnet, `/api/status` answered in 0.25 to 0.4 s through the relay, with `at` advancing each
  second and the CPU, power and network figures changing between answers; `slow_at`, the ping and the slot stayed from
  the slow part. The first request after the start waited for the first slow collection (over 6 s), and its CPU and
  network rates were null, as designed. The page served has the 1 s period.

**Not checked:** the page on a real phone screen and in another browser, the load of an hour of open page on the
phone, ten reboots of this image.

## USB host at 480 Mbit/s with two hubs (2026-11-14, image `26111304`, `pkgrel 56`)

Measured on the phone over the tailnet, kernel 7.3.0, the device tree of U-Boot. Two hubs were on the cable in turn: the
old one (WCH `1a86:8095`, with the `1a86:5397` `cdc_ether` adapter and the NAS disk `152d:0583`) and a Realtek dock
(hub `05e3:0610`, `0bda:8153` `r8152`, the same disk).

- **Realtek dock, boot with the dock on the cable.** The dock swaps the data role by itself (PD), so the port is host
  before `hanoip-usb-role boot` looks: hub at 480 Mbit/s 3.6 s into the boot, both NAS mounts at 13.9 s, the `eth0`
  lease at 15 s, Wi-Fi off at 20 s. At 32.7 s the script, which did not look at the role, reconnected the Type-C port:
  `BTRFS critical ... device id 1 has gone missing`, `emergency shutdown`, both mounts dead, `smb` and `syncthing` down.
  It happened on every boot with this dock. Fixed in `pkgrel 57` (the script returns when the role is already host);
  the fix is proven by `scripts/test-duranium-boot` alone, **no image with it was built**.
- **Realtek dock, after the reconnection.** Host at 480, `eth0` with its lease, `ping -I eth0` to the gateway 0% loss,
  0 TX errors; the same after two more reconnections by hand (port type `source`, then `dual`).
- **Old hub, plugged into the running system** (the owner swapped the hubs): the hub got the host role by itself,
  everything at 480. 700 pings of 1400 bytes at 10 ms: 3 lost, 0 TX errors. A raw read of the disk over UAS: 400 MiB at
  30.2 MB/s, and 600 MiB at 30.7 MB/s while 1500 such pings ran with none lost.
- **Old hub, a reconnection by hand** with the NAS unmounted: host at 480 again, 200 of 200 pings.
- **Old hub, one reboot with the hub on the cable.** The port stays in the device role until the script reconnects it at
  30.7 s; the hub is up at 480 at 35.9 s, the `eth0` lease at 41.9 s, both NAS mounts at 42.3 s, Wi-Fi off at 47 s; `smb`
  and `syncthing` active, 300 of 300 pings, 0 TX errors. So this hub needs the reconnection at boot and the dock must not
  get it.
- **Internet through the old hub's Ethernet** (default route on `eth0`): three downloads of 25 MB at 89.6 to 89.9
  Mbit/s and an upload of 20 MB at 89.7 Mbit/s, the adapter at 480 and no RX error. The equal figures look like a
  100 Mbit/s ceiling (the adapter or the line); which one was not checked.
- **The Ethernet that could not transmit at 480** (old hub, the morning of the same day: `NETDEV WATCHDOG` tx timeouts,
  no DHCP lease after a reconnection) **did not come back** in any of the three cases above. Its cause is not known.
- **The PHY values.** The mainline `phy-qcom-qusb2` table for this PHY differs from what the 4.14 writes: `PORT_TUNE1`
  `0x30` against `0x37` plus the trim of the efuse (bits 25 to 27 at `0x780200`; the U-Boot tree has no `nvmem-cells`
  for it), and `IMP_CTRL2` `0x58` against `0x18`. Nothing was changed: 480 with a working transmit side was measured
  with the mainline values. A function trace showed that a role switch never runs `qusb2_phy_init` again, only
  `qusb2_phy_set_mode`.
- **Reading the PHY registers through `/dev/mem` hangs the phone.** Three reads in a row worked while the port had
  nothing enumerated; one in the device role and one in the working host state stopped the phone, and the watchdog
  restarted it both times. The function tracer and `/sys/kernel/debug/usb/tcpm-*/log` gave what was needed without it.
- **A port reset from the sink state** (port type `sink`, then `dual`) left the dock silent on PD: no
  `Source_Capabilities`, two hard resets, a non-PD `SNK_READY` in the device role, and `echo host > data_role` failed
  with `EINVAL`. `source` then `dual` is the order that works.

**Not checked on `26111304`:** ten reboots in a row with either hub; the dock plugged into the running system by hand;
24 h without a restart (the phone was restarted several times this day, twice by the hang above).

### Image `26111401` (`pkgrel 57`) and ten reboots in a row (2026-11-14, evening)

- **Build and delivery.** `scripts/duranium-image --image-version=26111401` (usrhash `621bfa1e`); inside the image
  `pkgrel` 57 and the new line of `hanoip-usb-role`. The three files went over the tailnet with the resumable copy, the
  hashes equal, then `systemd-sysupdate update`. `26111304` stays installed as the fallback.
- **First boot.** `IMAGE_VERSION=26111401`, the old hub and everything on it at 480 Mbit/s, the default route on `eth0`,
  100 of 100 pings and 0 TX errors, both NAS mounts, `smb` and `syncthing` active, `systemctl is-system-running`
  `running`, nothing failed, no btrfs error.
- **Ten reboots in a row** with the old hub on the cable, each one checked from the PC: the image, every device at 480,
  `eth0` with its IPv4 address and the default route, the boot marked good, the system `running`. Ten of ten passed. In
  each boot the port was still in the device role after the wait and the script reconnected it. After the tenth: both
  NAS mounts, `smb` and `syncthing` active, no `BTRFS critical`, no `NETDEV WATCHDOG`, 0 TX errors.

**Not checked on `26111401`:** a boot with the Realtek dock (the owner uses it elsewhere), so the `pkgrel 57` fix for a
port that is already host is proven by `scripts/test-duranium-boot` alone; the dock plugged into the running system;
24 h without a restart (`scripts/check-uptime`), counted from the last of the ten reboots.

## Image `26121502` (`pkgrel 70`) and a rebuilt build host (2026-12-15)

- **Why.** On 2026-12-15 at about 09:18 UTC the UFS stall of 2026-12-07 came back on `26120506` and the sentinel
  crashed the kernel; the fix (`pkgrel 69`, clock scaling off) had not reached an image (#52). Its crash log was lost
  (#53), so `pkgrel 70` sends the kernel log to Telegram with each report.
- **Build host.** The PC was reinstalled on 2026-12-11 and the pmbootstrap venv, its work folder, `duranium-build` and
  the vendor firmware collection were not kept. Rebuilt: pmbootstrap 3.12.1 from its source tree, the old
  `pmbootstrap_v3.cfg`, `pmbootstrap init` with its saved answers, `duranium-build` pinned at `282659c` (the last commit
  before image `26120506`), and the firmware copied from the running phone (hashes equal on both sides) into a new
  directory given through `HANOIP_COLLECTION_DIR`. The kernel package (`7.3-r2`) was rebuilt from the same sources; it
  is not byte-identical to the one it replaces. Host packages needed: `podman`, `qemu-user-static-binfmt`,
  `multipath-tools` (`kpartx`), `tmux`. `pmbootstrap shutdown` unregisters `qemu-aarch64`: `systemctl restart
  systemd-binfmt` brings it back before mkosi runs.
- **Alpine edge on 2026-12-15.** Three workarounds, none in this repo:
  - `libxml2` moved to 2.15.4 with a new soname on 2026-12-14 and `librsvg`, `libnbd` and `libvirt` still want
    `libxml2.so.2`. The default tools tree's `runtime` profile (qemu) pulls them: build with
    `--tools-tree-profile=misc --tools-tree-profile=package-manager`. The `dev-tools` sysext pulls libvirt: build only
    the base with `--dependency= --dependency=base` (the phone gets no sysext).
  - `apk-tools` 3.0.12 (2026-12-10) caps `--cache-max-age` at `UINT_MAX/60` and the mkosi container (`28~devel`)
    passes 999999999. A local image with the same tag replaces the value with 71582788; `podman pull` of the tag undoes it.
- **Checked inside the image** (erofs extracted in a container): `pkgrel` 70, the sentinel equal to the repo's, the
  UFS rule, modules `7.3.0-sm7150`, 70 vendor firmware files, 49 `hanoip-*` units.
- **Delivery.** Direct tailnet link; no `rsync` on the phone, so `cat` over ssh appending from the size already there.
  Three hashes equal, `systemd-sysupdate update` installed it, `26120506` is kept as the protected fallback.
- **Boot.** `IMAGE_VERSION=26121502`, `running`, nothing failed, slot `_b` marked successful, `clkscale_enable` 0 from
  the rule in `/usr` (the copy put in `/etc/udev/rules.d/` that morning was removed). The UFS stats count one Logical
  Unit Reset 2 minutes after boot, so that count comes from the boot, not from a stall.


## Image `26121801` (`pkgrel 72`, kernel `7.3-r3`) and the build through `sudo-answer` (2026-12-18)

- **Why.** The DNS latency work (issues #51, #54, #55): `HZ=250` and lazy preemption, `fq_codel` as the default queue (the
  kernel had none), the host role of the USB port restored after the hub drops it, the xHCI interrupt kept on CPU 6 with
  a 100 us wake-up limit on the big cores. The numbers are in `NOTES.md`.
- **Build, with the agent and the user's sudo through `sudo-answer`.** pmbootstrap calls plain `sudo`, so a `sudo` that
  runs `sudo -A` was put first in `PATH` for the run, with `SUDO_ASKPASS` and no `DISPLAY` (the askpass then waits on its
  pipe). Three things that cost a rebuild:
  - pmbootstrap reads `$PMAPORTS_DIR`, which is a **copy** of `pmaports/device`: run `scripts/setup-pmaports` first, or
    the build uses the files of the last copy (the kernel package there was from 2026-11-29).
  - pmbootstrap mixes stderr into the output it parses as JSON (`sudo losetup --json --list`): the askpass notice
    ("sudo is waiting: run sudo-answer") broke it with `Expecting value: line 1 column 1`. The askpass used here
    prints nothing on stderr.
  - A password prompt that waits longer than `ASKPASS_TIMEOUT` (300 s by default) fails the command: set it to 1800.
- **Firmware.** `.env` still pointed at the collection that the PC reinstall of 2026-12-11 removed;
  `HANOIP_COLLECTION_DIR` was given on the command line (the copy from the phone of 2026-12-15, 70 files).
- **Image.** `scripts/duranium-image --image-version=26121801 --tools-tree-profile=misc --tools-tree-profile=package-manager
  --dependency= --dependency=base`, 128 s, with the same two Alpine edge workarounds as `26121502`. The
  `Could not rename ... located on different devices, falling back to copying` lines are harmless.
- **Checked inside the image** (erofs extracted in a container): the `hanoip-usb-role`, `hanoip-usb-recover`,
  `hanoip-sentinel`, `hanoip-dns-guard`, `hanoip-dns-warm`, `hanoip-health` and `hanoip-ml-slot` files equal to the repo's;
  `vmlinuz` with the same hash as the `7.3-r3` package, `sch_fq_codel` in `modules.builtin`; 49 `hanoip-*` units, 70
  firmware files, the preset enabling `hanoip-usb-role` and `hanoip-usb-recover`. The kernel's embedded config could not
  be read from outside: `HZ`, lazy preemption and the queue were read on the phone.
- **Delivery.** `zstd -12` of the two `usr` files, a resumable copy (append from the size already there) over the tailnet
  in 23 s, three SHA-256 equal on both sides, `systemd-sysupdate update`; `26121502` is kept as the protected fallback.
  The user approved the write and the reboot.
- **Boot.** `IMAGE_VERSION=26121801`, `running`, nothing failed, the host role with the hub and `eth0` at 480 Mbit/s,
  `/proc/config.gz`: `CONFIG_HZ=250`, `PREEMPT_LAZY`, `PREEMPT_DYNAMIC`, `NET_SCH_FQ_CODEL`, `DEFAULT_NET_SCH="fq_codel"`;
  `eth0` on `fq_codel`; the xHCI interrupt on CPU 6 and 100 us on CPUs 6 and 7 from the package, AdGuard on
  `size_memory: 100`, a 7 day log, `cache_optimistic_max_age: 2d`. `/sys/kernel/debug/sched/preempt` switches the model
  at run time.
- **Not checked on `26121801`:** the hub dropping again with the new image (the fix was seen only from `/run`); 24 h
  without a restart; the cost of the wake-up limit on the big cores in heat and battery.

## Samba, Syncthing and the NAS disk removed (2026-12-18)

The server no longer runs Samba or Syncthing, and the phone no longer mounts the NAS disk. Removed from the source:

- the units `smb.service` and `syncthing.service`, the firewall file `03_hanoip-samba.nft`, the mount units `mnt-hd\x2da` and `mnt-hd\x2db`, and their preset and package entries;
- the users `hdshare` and `syncthing` in `hanoip-sysusers.conf` (`adguardhome` stays);
- the NAS and Samba fields of the dashboard (`hanoip-dashboard` and its page);
- the Samba and Syncthing steps of `scripts/restore-server`, including the owner fix of Syncthing's folder;
- the Samba and NAS checks in the tests.

Kept on purpose: the hub recovery (`hanoip-usb-recover`), which still brings back the USB hub that carries the Ethernet and now stops and unmounts nothing; the 240 s hung-task timeout, whose value was not changed without a test on the phone; btrfs in the kernel config.

Not done: the disk was not formatted, wiped or repartitioned. Its data (`obsidian` on `hd-a`, the `cloud` share on `hd-b`) stays on it. The phone runs image `26121801` with the old units until a new image is built and delivered; building and delivering are separate steps, and delivering needs the user's word. Issue #27 (Samba and Syncthing from a client) stays open until the user decides.

## Image `26122001` (`pkgrel 74`): the UFS wear alert (2026-12-20)

- **Why.** The dashboard shows the flash wear in words and `hanoip-flash-guard` tells on Telegram when it gets worse (#58).
- **Build.** `scripts/setup-pmaports`, then `scripts/pmb build --force device-motorola-hanoip` by the agent with a `sudo`
  that runs `sudo -A` first in `PATH` and an askpass that prints nothing on stderr (the desktop's password window); first
  try. The kernel package (`7.3-r3`) was not rebuilt. `scripts/duranium-image` with the options of `26121801`, the
  firmware collection given through `HANOIP_COLLECTION_DIR` (the copy from the phone of 2026-12-15).
- **Checked inside the image** against `26121802` (erofs extracted in a container): one more enable link
  (`hanoip-flash-guard.timer`), none lost, though mkosi prints `Failed to preset all unit: ... qbootctl.service is masked`;
  the new files equal to the repo's; the same kernel modules and firmware.
- **Delivery.** `zstd -12`, copied over the tailnet, three SHA-256 equal on both sides, `systemd-sysupdate update`, reboot;
  `26121802` is kept as the fallback. The user approved the write and the reboot.
- **Boot.** `IMAGE_VERSION=26122001`, `running`, nothing failed, slot `_b` marked successful, no opaque directory in the
  `/etc` overlay, `pkgrel` 74, AdGuard answering, `clkscale_enable` 0, the timer scheduled, one run of
  `hanoip-flash-guard` without error (it noted `eol` 1, life step 4).
- **Not checked:** an alert really arriving on Telegram.

## Image `26122002` (`pkgrel 75`): no-route rates in `hanoip-status` (2026-12-20)

- **Why.** `hanoip-status` shows `n/a` for the network rates with no default route (#46).
- **Build.** As for `26122001`: `scripts/setup-pmaports`, `scripts/pmb build --force device-motorola-hanoip` (first try),
  then `scripts/duranium-image` with the same options and `HANOIP_COLLECTION_DIR`. The kernel package was not rebuilt.
- **Checked inside the image** against `26122001` (both `usr` erofs extracted in a container): 14832 files in each, none
  added or lost, five changed (`hanoip-status`, equal to the repo's; `pkgrel`, 75; the package list; `os-release`; the
  confext release file).
- **Delivery.** `zstd -12`, copied over the tailnet, three SHA-256 equal on both sides, `systemd-sysupdate update`, reboot;
  `26122001` is kept as the protected fallback. The user approved the write and the reboot.
- **Boot.** `IMAGE_VERSION=26122002`, `running`, nothing failed, the boot counter cleared from the `.efi` name, sshd,
  tailscaled, AdGuard, the bot, the dashboard and NetworkManager active, a name resolved by AdGuard; 51.0 s in all,
  `graphical.target` 4.8 s into userspace.
- **Not checked:** `n/a` without a default route on the phone (only with a route: rates shown).

## Image `26122003` (`pkgrel 76`, kernel `7.3-r4`): lz4 zram and `-mtune` (2026-12-20)

- **Why.** zram on lz4 (#32) and the kernel and C tools tuned with `-mtune=cortex-a76.cortex-a55` (#38).
- **Build.** `scripts/setup-pmaports`, then `scripts/pmb build --force linux-motorola-hanoip-mainline
  device-motorola-hanoip` by the agent (`sudo -A` first in `PATH`); the kernel took 58 min. `scripts/duranium-image` with
  the options of `26121801` and `HANOIP_COLLECTION_DIR`.
- **Checked inside the image** against `26122002`: 14832 files in each, none added or lost; changed: the rebuilt modules,
  the three C tools and the version files. `vmlinuz` equal to the `7.3-r4` package, `deviceinfo_zram_swap_algo="lz4"`.
- **Delivery.** `zstd -12`, three SHA-256 equal on both sides, `systemd-sysupdate update`, reboot; `26122002` is the
  fallback. The user asked for the build and the delivery.
- **Boot.** `IMAGE_VERSION=26122003`, `running`, nothing failed, the boot counter cleared, zram on `[lz4]` with
  `swappiness=180`, the services active, `clkscale_enable` 0, a name resolved by AdGuard; 50.7 s in all. The kernel log
  matches the previous boot for errors (none).
- **Not measured:** the kernel's speed with `-mtune` against without it.

## Image `26122004` (`pkgrel 77`): Wi-Fi and uptime off the hub (2026-12-21)

- **Why.** Off the hub the phone had no Wi-Fi (`wld0`, #59) and rebooted every 5 minutes (`hanoip-sentinel`, #61).
- **Build.** As for `26122002`: `scripts/setup-pmaports`, `scripts/pmb build --force device-motorola-hanoip` (1 min 47 s),
  `scripts/duranium-image` with the same options (2 min 54 s). The kernel package was not rebuilt.
- **Checked inside the image** against `26122003` (both `usr` erofs extracted in a container): one file added
  (`10-hanoip-wlan.link`), none lost; changed: `hanoip-sentinel`, `pkgrel`, the package list, the version files and the
  last-change date in `shadow`. The link file and the sentinel are equal to the repo's.
- **Delivery.** `zstd -12`, over the USB cable at 1 MB/s with `hanoip-sentinel` stopped for that boot (it would have
  rebooted the phone during the copy), three SHA-256 equal on both sides, `systemd-sysupdate update`, reboot; `26122003`
  is the protected fallback. The user approved the write and the reboot.
- **Boot, off the hub.** `IMAGE_VERSION=26122004`, `running`, nothing failed, slot `_b` marked successful, the boot
  counter cleared. `wlan0` (from `10-hanoip-wlan.link`) connected by itself. At 732 s, still the same boot: SSH over the
  tailnet, a name resolved, AdGuard stopped by design, no restart or reboot asked by the sentinel.
- **Hub plugged and unplugged live, in the same boot.** Plugged: `eth0` at 1000 Mbit/s with the LAN DNS address and the
  default route, AdGuard started by itself and answered a query from the PC, Wi-Fi went off. Unplugged: `eth0` gone at
  1335 s, AdGuard stopped at 1339 s, Wi-Fi connected again at 1346 s (about 12 s without a network), SSH over the
  tailnet, no restart or reboot asked by the sentinel.
- **Known and harmless:** the sentinel logs a `socket.gaierror` traceback when it looks up Telegram's address before the
  network is up.

## Images `26122401` to `26122403` (`pkgrel 91` to `93`): the security audit (2026-12-24)

- **Why.** The fixes of the audit (CHANGELOG, "Security"). The first two images were replaced the same evening by what the phone showed.
- **Build.** `scripts/setup-pmaports`, `scripts/pmb -o build --force device-motorola-hanoip` and `scripts/duranium-image` with the
  options of `26121801`, all by the agent. `-o` (offline) because that day's Alpine edge index had packages with two `p:` lines, which
  pmbootstrap 3.12.1 refuses ("Key provides specified twice"): the index files of 2026-12-21 were copied over the new ones in its
  `cache_apk_aarch64`. The kernel package was not rebuilt.
- **Checked inside the images.** `26122401` against `26122105`: 14844 files against 14845. `lib/repart.d/00-esp.conf` is gone and the
  verity partition has a fixed 400 MB, the size the phone already has (duranium-build of 2026-12-22); gcc's libraries and mesa are newer;
  the changed `hanoip` files are equal to the repo's. Each later image differs from the one before only in the files of its fixes.
- **Delivery.** SHA-256 equal on both sides, `systemd-sysupdate update`, `scripts/slot-update`, reboot: 74 or 75 s from the reboot command to SSH.
- **`26122401`, slot a.** The dashboard did not start (a credential line that systemd refuses), and the units copied to `/etc` on
  2026-12-05 and a hand-made firewall file hid the new ones (PITFALLS).
- **`26122402`, slot b.** Both fixed. The first `systemd-sysupdate` was cut with its SSH connection and the phone was rebooted
  before that was noticed: it came back on slot a, with nothing in slot b to fall back to until the update was done again.
- **`26122403`, slot a, the one running.** `hanoip-sentinel` and `hanoip-slot-install` corrected after a second review. `running`, nothing
  failed, slot marked successful, `scripts/hanoip-etc-opaque` clean. From the LAN only port 53 answers (22, 880, 3000 and 8080 do not);
  the dashboard refuses a foreign host name (403) and shows AdGuard's figures; the modem's EFS copies and the black box log are root's.
- **Warm-up.** 2572 of 2574 names in 126 s, after about 3.5 min reading a log that still holds 1.46 million queries of the load tests of
  2026-12-17 and 18. It was 28 to 46 s before.
- **Not checked on the phone:** a hung service or a silent gateway up to the reboot limits, a refused SSH flood, a connection from the LAN to a
  tailnet device (the rule was read, not tried), the pages over the USB cable.

## edgegauge in the image (image `26122501`, 2026-12-25)

- **A package of its own**, `pmaports/device/testing/edgegauge`, with files that are not in git
  (`scripts/edgegauge-source`), so that the public repository carries no file of a private one and no binary. The
  APKBUILD pins the commit and the sha512 of every file; the release build gives the same bytes from any folder.
- **In through `install_if="device-motorola-hanoip-mainline"`**, not as a dependency and not with a mkosi option: a
  dependency would stop the image build for anyone without the private checkout, and the device packages go into the
  `base` image, which a `--package` on the command line does not name. `scripts/duranium-image` copies the apk into
  `mkosi.packages` when the files are there.
- **The user is made at build time** from `/usr/lib/sysusers.d/zz-edgegauge.conf` (mkosi runs `systemd-sysusers`, and
  `mkosi.finalize` moves `/etc` into the confext). The phone has no `passwd` of its own in the mutable layer, so the
  image's is the one in use.
- **Enabled by its own preset** (`20-edgegauge.preset`), so the device package changes only in its firewall file.
- **Build.** `scripts/edgegauge-source`, `scripts/setup-pmaports`, `scripts/pmb -o build --force` for the device package and for
  `edgegauge`, and `scripts/duranium-image` with the options of `26121801`. Offline and with the index files of 2026-12-21, as for
  `26122403`. pmbootstrap wanted `crossdirect`, which an offline build does not have: the package says `!pmb:crossdirect`.
- **Checked inside the image** against `26122403` (erofs extracted in a container): the 8 files of edgegauge and its plugin are the
  only new ones; one new user (988), every other number the same; `hanoip-health`, `hanoip-ml-charge` and the firewall file as in this
  repo; and from Alpine iproute2 7.4.0 (7.3.0 before) and mesa r1.
- **Delivery.** SHA-256 equal on both sides, `systemd-sysupdate update` as a service of the phone (35 s), `veritysetup verify` of the new
  pair, `scripts/slot-update` (slot b), reboot: 74 s from the reboot command to SSH. `26122403` stays in slot a.
- **On the phone, the first minutes.** `running`, nothing failed, slot b marked good, `/run/hanoip-slot-good` says `yes`,
  `hanoip-etc-opaque` clean, DNS answers, the battery at 82 % and not charging. edgegauge waited for the tailnet and listens on its two
  addresses only; from the LAN 8470 does not answer. It read every figure and the plugin's 13 items, with 5.5 MB of memory.
- **Two lines of the comparison say DIFFERS from the first samples, and this is why.** `power.watts`, 1.68 W old and 1.21 W new over 26
  samples: both read the same two files, but the dashboard reads them while it answers the request, and edgegauge on its own 10 s
  timer. The energy each one adds up by itself agrees: 1.28 W and 1.35 W on average over the same 9 minutes. The daily energy is the
  figure to judge. `cpu.mhz_min`, 1180 and 729 MHz: probably the same cause, not proven.
- **Known:** `http://motorola-hanoip:8470/` answers 403, because the kernel's name is `duranium`; the full `.ts.net` name and the
  address work. Fixed in edgegauge, not in this image.
- **Not checked:** a charge past the limit (`/run/hanoip-ml-charge.over`), the port over the USB cable, the address filter against a
  neighbour on the LAN.

