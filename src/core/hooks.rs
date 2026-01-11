use std::ffi::c_void;

use minhook::MinHook;
use unity_libs::runtime::HookProvider;

pub struct Hooks;

impl HookProvider for Hooks {
    unsafe fn install(
        &self,
        target: *mut c_void,
        detour: *mut c_void
    ) -> Result<*mut c_void, String> {
        unsafe { MinHook::create_hook(target, detour).map_err(|e| format!("{:?}", e)) }
    }

    unsafe fn enable_all(&self) -> Result<(), String> {
        unsafe { MinHook::enable_all_hooks().map_err(|e| format!("{:?}", e)) }
    }

    unsafe fn disable_all(&self) -> Result<(), String> {
        unsafe { MinHook::disable_all_hooks().map_err(|e| format!("{:?}", e)) }
    }
}
