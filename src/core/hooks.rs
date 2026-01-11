use std::ffi::c_void;

use il2cpp_resolver::StaticVec;
use retour::RawDetour;
use unity_libs::runtime::HookProvider;

pub struct Hooks {
    detours: StaticVec<RawDetour>
}

impl Hooks {
    pub const fn new() -> Self { Self { detours: StaticVec::new() } }
}

impl HookProvider for Hooks {
    unsafe fn install(
        &self,
        target: *mut c_void,
        detour: *mut c_void
    ) -> Result<*mut c_void, String> {
        let hook = unsafe {
            RawDetour::new(target as *const (), detour as *const ())
                .map_err(|e| format!("{:?}", e))?
        };
        let trampoline = hook.trampoline() as *const () as *mut c_void;
        self.detours.push(hook);
        Ok(trampoline)
    }

    unsafe fn enable_all(&self) -> Result<(), String> {
        self.detours.with(|hooks| {
            for hook in hooks {
                unsafe { hook.enable().map_err(|e| format!("{:?}", e))? };
            }
            Ok(())
        })
    }

    unsafe fn disable_all(&self) -> Result<(), String> {
        self.detours.with(|hooks| {
            for hook in hooks {
                unsafe { hook.disable().map_err(|e| format!("{:?}", e))? };
            }
            Ok(())
        })
    }
}
