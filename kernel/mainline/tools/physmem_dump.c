// SPDX-License-Identifier: GPL-2.0-only
// Reads RAM that a reset left behind, e.g. what kernel/mainline/abl/entry-stub.c wrote (STRICT_DEVMEM closes /dev/mem to it).
//   build: a Makefile with `obj-m := physmem_dump.o`, then make -C <linux> O=<obj> ARCH=arm64 CROSS_COMPILE=aarch64-linux-gnu- M=$PWD modules
//   phone: insmod physmem_dump.ko addr=0xaf000000 size=0x400000; cat /sys/kernel/debug/physmem_dump; then scripts/abl-read-handover
#include <linux/debugfs.h>
#include <linux/io.h>
#include <linux/module.h>

static ulong addr, size;
module_param(addr, ulong, 0444);
module_param(size, ulong, 0444);
static struct debugfs_blob_wrapper blob;
static struct dentry *file;

static int __init physmem_dump_init(void)
{
	if (!size || !pfn_is_map_memory(PHYS_PFN(addr)) || !pfn_is_map_memory(PHYS_PFN(addr + size - 1)))
		return -EINVAL;
	blob.data = phys_to_virt(addr);
	blob.size = size;
	file = debugfs_create_blob("physmem_dump", 0400, NULL, &blob);
	return PTR_ERR_OR_ZERO(file);
}

static void __exit physmem_dump_exit(void)
{
	debugfs_remove(file);
}

module_init(physmem_dump_init);
module_exit(physmem_dump_exit);
MODULE_DESCRIPTION("Read RAM left by the previous boot");
MODULE_LICENSE("GPL");
