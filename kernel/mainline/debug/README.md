# Debug patches (not applied)

These patches are kept for the USB 3 investigation (issues #42, #41) and are **not** part of the kernel series:
`scripts/build-mainline-kernel` and the pmaports package apply only `kernel/mainline/patches/`. They print the
QMP combo PHY's Type-C, COM and PCS registers (`HANOIP-DBG` lines in `dmesg`) without writing to them; the values read
on 2026-11-29 are in `NOTES.md` (TXMGN_V2 and `pcs_status`).

They apply in order on top of the 199 patches up to the NCM TX timer fix (`git am`, checked 2026-12-06). To use one,
apply it by hand on a build tree, build, and remove it afterwards. The next step that needs them is in `docs/STATUS.md`:
read `pcs_status` at the attach of a known USB 3 cable or pendrive.

| Patch | What it reads |
|-------|---------------|
| `0001-...read-only-dump-of-.patch` | Type-C and PCS registers |
| `0002-...wider-dump-COM-res.patch` | COM reset and power-down, PCS reset/start, with ordering markers and a powered guard |
| `0003-...reads-TXMGN_V2-0x.patch` | TXMGN_V2 (0x014) next to PCS_STATUS (0x174) |
