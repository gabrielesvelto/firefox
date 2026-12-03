/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this file,
 * You can obtain one at http://mozilla.org/MPL/2.0/. */

use std::{
    ffi::{c_int, c_uint},
    mem::MaybeUninit,
    ptr::null_mut,
};

use anyhow::{bail, Result};
use crash_helper_common::crash_annotations::CrashAnnotation::{
    AvailablePhysicalMemory, AvailableSwapMemory, PurgeablePhysicalMemory, TotalPhysicalMemory,
};
use mach2::{
    kern_return::KERN_SUCCESS, mach_init::mach_host_self, vm_page_size,
    vm_statistics::vm_statistics64_data_t,
};
use nix::libc::{
    host_statistics64, sysctl, xsw_usage, CTL_HW, CTL_VM, HOST_VM_INFO64, HOST_VM_INFO64_COUNT,
    HW_MEMSIZE, VM_SWAPUSAGE,
};

use crate::memory_info::MemoryInfo;

impl MemoryInfo {
    pub(crate) fn collect() -> MemoryInfo {
        let mut info = MemoryInfo::default();

        info.add_physical_memory_size();
        info.add_available_memory_status();
        info.add_swap_file_status();

        info
    }

    fn add_physical_memory_size(&mut self) {
        if let Ok(physical_memory_size) = sysctl_call::<usize>(CTL_HW, HW_MEMSIZE) {
            self.add_annotation(TotalPhysicalMemory, physical_memory_size as u64);
        }
    }

    fn add_available_memory_status(&mut self) {
        let host = unsafe { mach_host_self() };
        let mut stats = MaybeUninit::<vm_statistics64_data_t>::uninit();
        let mut count = HOST_VM_INFO64_COUNT;

        let stats = unsafe {
            let res =
                host_statistics64(host, HOST_VM_INFO64, stats.as_mut_ptr().cast(), &mut count);
            if res != KERN_SUCCESS {
                return;
            }

            stats.assume_init()
        };
        let vm_page_size = unsafe { vm_page_size::vm_page_size } as u64;

        self.add_annotation(
            AvailablePhysicalMemory,
            stats.free_count as u64 * vm_page_size,
        );
        self.add_annotation(
            PurgeablePhysicalMemory,
            stats.purgeable_count as u64 * vm_page_size,
        );
    }

    fn add_swap_file_status(&mut self) {
        if let Ok(swap_usage) = sysctl_call::<xsw_usage>(CTL_VM, VM_SWAPUSAGE) {
            self.values
                .insert(AvailableSwapMemory, swap_usage.xsu_avail as u64);
        }
    }
}

fn sysctl_call<T>(name1: c_int, name2: c_int) -> Result<T>
where
    T: Sized,
{
    let mut name = [name1, name2];
    let mut object = MaybeUninit::<T>::uninit();
    let mut object_len: usize = size_of_val(&object);

    unsafe {
        if sysctl(
            name.as_mut_ptr(),
            name.len() as c_uint,
            object.as_mut_ptr().cast(),
            &mut object_len,
            null_mut(),
            0,
        ) == -1
        {
            bail!("sysctl() failed");
        }

        Ok(object.assume_init())
    }
}
