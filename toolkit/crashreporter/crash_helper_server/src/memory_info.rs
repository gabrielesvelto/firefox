/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this file,
 * You can obtain one at http://mozilla.org/MPL/2.0/. */

#[cfg(any(target_os = "android", target_os = "linux"))]
mod linux;

#[cfg(target_os = "macos")]
mod macos;

use std::collections::HashMap;

use crash_helper_common::crash_annotations::CrashAnnotation::{
    self, AvailablePageFile, AvailablePhysicalMemory, AvailableSwapMemory, AvailableVirtualMemory,
    PurgeablePhysicalMemory, SystemMemoryUsePercentage, TotalPageFile, TotalPhysicalMemory,
    TotalVirtualMemory,
};
use mozannotation_server::CAnnotation;

use crate::crash_generation::make_annotation_u64;

#[derive(Default)]
pub(crate) struct MemoryInfo {
    values: HashMap<CrashAnnotation, u64>,
}

impl MemoryInfo {
    fn add_annotation(&mut self, id: CrashAnnotation, value: u64) {
        assert!(matches!(
            id,
            AvailablePageFile
                | AvailablePhysicalMemory
                | AvailableSwapMemory
                | AvailableVirtualMemory
                | PurgeablePhysicalMemory
                | SystemMemoryUsePercentage
                | TotalPageFile
                | TotalPhysicalMemory
                | TotalVirtualMemory
        ));

        self.values.insert(id, value);
    }

    pub(crate) fn into_annotations(self) -> Vec<CAnnotation> {
        self.values
            .into_iter()
            .map(|a| make_annotation_u64(a.0, a.1))
            .collect()
    }
}
