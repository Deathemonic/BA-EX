use std::ffi::c_void;
use std::mem::transmute;

use retour::RawDetour;
use tracing::debug;
use unity_libs::runtime::HookProvider;

pub struct Hooks;

impl Hooks {
    pub fn new() -> Self { Self }
}

impl HookProvider for Hooks {
    unsafe fn install(
        &self,
        target: *mut c_void,
        detour: *mut c_void
    ) -> Result<*mut c_void, String> {
        debug!("Installing hook: target={:?}, detour={:?}", target, detour);

        let hook = unsafe {
            RawDetour::new(target as *const (), detour as *const ())
                .map_err(|e| format!("{:?}", e))?
        };

        let trampoline: *mut c_void = unsafe { transmute(hook.trampoline()) };
        debug!("Trampoline: {:?}", trampoline);

        unsafe { hook.enable().map_err(|e| format!("{:?}", e))? };
        debug!("Hook enabled: {}", hook.is_enabled());

        // Leak to static lifetime - workaround for retour inlining bug
        // https://github.com/Hpmason/retour-rs/issues/59
        Box::leak(Box::new(hook));

        Ok(trampoline)
    }

    unsafe fn enable_all(&self) -> Result<(), String> { Ok(()) }

    unsafe fn disable_all(&self) -> Result<(), String> { Ok(()) }
}
