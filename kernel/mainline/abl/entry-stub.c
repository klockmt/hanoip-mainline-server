// SPDX-License-Identifier: GPL-2.0-only
/*
 * Runs before a kernel that the ABL starts directly (issue #6). scripts/abl-wrap-image appends it to an arm64 Image and
 * points the header's branch at it. Nothing can be seen of a hang that early on this phone, so the stub:
 *   1. starts the APSS watchdog: a kernel that hangs before qcom_wdt probes still resets, and the A/B fallback works;
 *   2. leaves what the ABL handed over in RAM, in the format and zones of ramoops, where the next boot can read it:
 *      the registers in console-ramoops-0, the raw device tree in pmsg-ramoops-0. That tree holds the serial and the MACs;
 *   3. goes on to the kernel with x0-x3 as they came, or lets the watchdog reset the phone when built with PROBE_ONLY.
 * Position independent, MMU off, no writable globals.
 */
typedef unsigned char u8;
typedef unsigned int u32;
typedef unsigned long u64;

#ifndef WDT_BASE
#define WDT_BASE 0x17c10000UL
#endif
#define WDT_RST 0x04
#define WDT_EN 0x08
#define WDT_STS 0x0c
#define WDT_BARK 0x10
#define WDT_BITE 0x14
#define WDT_HZ 32764UL
#ifdef PROBE_ONLY
#define WDT_SECONDS 2UL
#else
#define WDT_SECONDS 60UL
#endif

/*
 * Not the 0x9d800000 of the other hanoip device trees: that RAM does not survive a reset (docs/PITFALLS.md), the stock
 * recovery's 0xaf000000 does. 1 MiB of dmesg records, 1 MiB of console, 2 MiB of pmsg. The stack sits at the end of
 * the records.
 */
#ifndef RAMOOPS_BASE
#define RAMOOPS_BASE 0xaf000000UL
#endif
#define CONSOLE_ZONE (RAMOOPS_BASE + 0x100000UL)
#define PMSG_ZONE (RAMOOPS_BASE + 0x200000UL)
#define PMSG_SIZE 0x200000UL
#define PERSISTENT_RAM_SIG 0x43474244U /* fs/pstore/ram_core.c */
#define FDT_MAGIC 0xd00dfeedU
#define FDT_COPIES 3 /* a reset flips some bits: scripts/abl-read-handover takes the majority */

struct zone {
	u32 sig, start, size;
	u8 data[];
};

struct entry_regs {
	u64 x0, x1, x2, x3, base;
};

#define XSTR(x) #x
#define STR(x) XSTR(x)

/* kernel_delta is filled in by abl-wrap-image: the kernel's entry point minus the stub's first byte. */
__asm__(".section .text.entry, \"ax\"\n"
	".globl _start\n"
	"_start:	b	1f\n"
	"	.balign	8\n"
	"kernel_delta:	.quad	0\n"
	"1:	ldr	x9, =" STR(RAMOOPS_BASE) " + 0x100000\n"
	"	mov	sp, x9\n"
	"	adr	x10, _start\n"
	"	stp	x0, x1, [sp, #-48]!\n"
	"	stp	x2, x3, [sp, #16]\n"
	"	str	x10, [sp, #32]\n"
	"	mov	x0, sp\n"
	"	bl	stub_main\n"
	"	ldp	x2, x3, [sp, #16]\n"
	"	ldp	x0, x1, [sp], #48\n"
	"	adr	x10, _start\n"
	"	ldr	x9, kernel_delta\n"
	"	add	x9, x10, x9\n"
	"	br	x9\n"
	"	.ltorg\n"
	".previous\n");

static u32 rd32(u64 a) { return *(volatile u32 *)a; }
static void wr32(u64 a, u32 v) { *(volatile u32 *)a = v; }

static void put(struct zone *z, char c) { z->data[z->size++] = c; }

/* The label's characters live in the instructions (a string literal is PC-relative in the tiny code model). */
static void put_hex(struct zone *z, const char *label, u64 v)
{
	while (*label)
		put(z, *label++);
	put(z, '=');
	for (int s = 60; s >= 0; s -= 4) {
		u32 d = (v >> s) & 15;
		put(z, d < 10 ? '0' + d : 'a' + d - 10);
	}
	put(z, '\n');
}

static void clean_dcache(u64 from, u64 len)
{
	for (u64 a = from & ~63UL; a < from + len; a += 64)
		__asm__ volatile("dc civac, %0" : : "r"(a));
	__asm__ volatile("dsb sy");
}

#define SYSREG(name) ({ u64 v_; __asm__ volatile("mrs %0, " #name : "=r"(v_)); v_; })

static void start_watchdog(void)
{
	wr32(WDT_BASE + WDT_EN, 0);
	wr32(WDT_BASE + WDT_RST, 1);
	wr32(WDT_BASE + WDT_BARK, WDT_SECONDS * WDT_HZ);
	wr32(WDT_BASE + WDT_BITE, WDT_SECONDS * WDT_HZ);
	wr32(WDT_BASE + WDT_EN, 1);
	__asm__ volatile("dsb sy");
}

static void copy_fdt(u64 fdt)
{
	volatile struct zone *z = (volatile struct zone *)PMSG_ZONE;
	u32 len = __builtin_bswap32(rd32(fdt + 4));

	if (len > (PMSG_SIZE - sizeof(*z)) / FDT_COPIES)
		len = (PMSG_SIZE - sizeof(*z)) / FDT_COPIES;
	for (u32 i = 0; i < len * FDT_COPIES; i++)
		z->data[i] = *(volatile u8 *)(fdt + i % len);
	z->size = len * FDT_COPIES;
	z->start = z->size;
	z->sig = PERSISTENT_RAM_SIG;
	clean_dcache(PMSG_ZONE, z->size + sizeof(*z));
}

#ifdef PROBE_ONLY
/* The watchdog bites long before the 10 s are over; if it does not, say so and reset through the firmware. */
static void wait_for_reset(struct zone *z)
{
	u64 end = SYSREG(cntvct_el0) + 10 * SYSREG(cntfrq_el0);
	register u64 x0 __asm__("x0") = 0x84000009; /* PSCI SYSTEM_RESET */

	while (SYSREG(cntvct_el0) < end)
		;
	put_hex(z, "watchdog_did_not_bite", 1);
	z->start = z->size;
	clean_dcache(CONSOLE_ZONE, z->size + sizeof(*z));
	__asm__ volatile("smc #0" : "+r"(x0));
	for (;;)
		;
}
#endif

__attribute__((used)) void stub_main(const struct entry_regs *r)
{
	struct zone *z = (struct zone *)CONSOLE_ZONE;
	u32 wdt_en = rd32(WDT_BASE + WDT_EN), wdt_bark = rd32(WDT_BASE + WDT_BARK), wdt_bite = rd32(WDT_BASE + WDT_BITE);
	u64 el = SYSREG(CurrentEL);

	start_watchdog();
	z->size = 0;
	put_hex(z, "abl-stub x0", r->x0);
	put_hex(z, "x1", r->x1);
	put_hex(z, "x2", r->x2);
	put_hex(z, "x3", r->x3);
	put_hex(z, "stub", r->base);
	put_hex(z, "CurrentEL", el);
	put_hex(z, "SCTLR", el == 8 ? SYSREG(sctlr_el2) : SYSREG(sctlr_el1));
	put_hex(z, "MPIDR", SYSREG(mpidr_el1));
	put_hex(z, "wdt_en", wdt_en);
	put_hex(z, "wdt_bark", wdt_bark);
	put_hex(z, "wdt_bite", wdt_bite);
	if (r->x0 && !(r->x0 & 7) && rd32(r->x0) == __builtin_bswap32(FDT_MAGIC)) {
		put_hex(z, "fdt_size", __builtin_bswap32(rd32(r->x0 + 4)));
		copy_fdt(r->x0);
	} else {
		put_hex(z, "no_fdt", 0);
	}
	z->start = z->size;
	z->sig = PERSISTENT_RAM_SIG;
	clean_dcache(CONSOLE_ZONE, z->size + sizeof(*z));
#ifdef PROBE_ONLY
	wait_for_reset(z);
#endif
}
