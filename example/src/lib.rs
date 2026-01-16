use std::sync::LazyLock;

use scotland2_rs::{ModInfo, ModInfoCRef, scotland2_raw::CModInfo};


static MOD_INFO: LazyLock<ModInfo> = LazyLock::new(|| ModInfo {
    id: "example".to_string(),
    version: "0.1.0".to_string(),
    version_long: 1,
});

#[unsafe(no_mangle)]
extern "C" fn setup(mod_info: &mut CModInfo) {
    *mod_info = MOD_INFO.clone().into();

    let v: ModInfoCRef = mod_info.into();
    *v.version_long = 42;

    println!("Setup: {}", *mod_info);
}



#[unsafe(no_mangle)]
extern "C" fn early_load() {
    println!("Early load {}", *MOD_INFO);
}


#[unsafe(no_mangle)]
extern "C" fn late_load() {
    println!("Late load {}", *MOD_INFO);
}
