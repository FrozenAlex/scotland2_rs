use std::{
    ffi::{CStr, CString},
    fmt::{self, Display, Formatter},
};

use crate::{scotland2_raw::CModInfo, ModInfo};

/// A non-owning reference to a ModInfo structure with CStr fields.
/// Allows for safe borrowing of C ModInfo data.
#[derive(Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct ModInfoCRef<'a> {
    pub id: &'a CStr,
    pub version: &'a CStr,
    pub version_long: &'a mut u64,
}

impl<'a> ModInfoCRef<'a> {
    pub fn from_cmodinfo(cmodinfo: &'a mut CModInfo) -> Self {
        Self {
            id: unsafe { CStr::from_ptr(cmodinfo.id) },
            version: unsafe { CStr::from_ptr(cmodinfo.version) },
            version_long: &mut cmodinfo.version_long,
        }
    }
}

impl From<ModInfo> for CModInfo {
    fn from(val: ModInfo) -> Self {
        CModInfo {
            id: CString::new(val.id).unwrap().into_raw(),
            version: CString::new(val.version).unwrap().into_raw(),
            version_long: val.version_long as u64,
        }
    }
}

impl<'a> From<&'a mut CModInfo> for ModInfoCRef<'a> {
    fn from(val: &'a mut CModInfo) -> Self {
        Self {
            id: unsafe { CStr::from_ptr(val.id) },
            version: unsafe { CStr::from_ptr(val.version) },
            version_long: &mut val.version_long,
        }
    }
}

impl Display for CModInfo {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "CModInfo {{ id: {}, version: {}, version_long: {} }}",
            unsafe { CStr::from_ptr(self.id) }.to_string_lossy(),
            unsafe { CStr::from_ptr(self.version) }.to_string_lossy(),
            self.version_long
        )
    }
}

impl Display for ModInfoCRef<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "ModInfo {{ id: {}, version: {}, version_long: {} }}",
            self.id.to_string_lossy(),
            self.version.to_string_lossy(),
            self.version_long
        )
    }
}
