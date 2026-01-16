use std::{
    ffi::CStr,
    fmt::{self, Display, Formatter},
};

use crate::scotland2_raw::CModInfo;

#[derive(Debug, Clone, Default, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct ModInfo {
    pub id: String,
    pub version: String,
    pub version_long: usize,
}

impl ModInfo {
    pub fn new(id: String, version: String, version_long: usize) -> Self {
        Self {
            id,
            version,
            version_long,
        }
    }

    pub fn into_c(self) -> CModInfo {
        self.into()
    }
    
    /// Converts the ModInfo into a raw pointer to CModInfo.
    /// The caller is responsible for freeing the memory.
    pub fn into_c_raw(self) -> *mut CModInfo {
        Box::into_raw(Box::new(self.into_c()))
    }

    pub fn from_c(cmodinfo: &CModInfo) -> ModInfo {
        cmodinfo.into()
    }

    /// # Safety
    /// The pointer must be valid and point to a properly initialized CModInfo. e.g `ModInfo::into_c_raw()`
    pub unsafe fn from_c_raw(cmodinfo: *mut CModInfo) -> ModInfo {
        let boxed = unsafe { Box::from_raw(cmodinfo)};
        boxed.as_ref().into()
    }
}

// Implementing From trait for conversion from ModInfoBuf to CModInfo
impl From<&CModInfo> for ModInfo {
    fn from(val: &CModInfo) -> Self {
        Self {
            id: unsafe { CStr::from_ptr(val.id) }
                .to_string_lossy()
                .to_string(),
            version: unsafe { CStr::from_ptr(val.version) }
                .to_string_lossy()
                .to_string(),
            version_long: val.version_long as usize,
        }
    }
}


// display
impl Display for ModInfo {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "ModInfoBuf {{ id: {}, version: {}, version_long: {} }}",
            self.id, self.version, self.version_long
        )
    }
}
