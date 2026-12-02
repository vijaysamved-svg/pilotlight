//! Give memory the system allocator keeps after frees back to the system
//! ([`pilotlight_engine::memory::set_release_hook`]). The platform call lives in
//! `pilotlight-sysmem`, the workspace's only crate allowed `unsafe`.

/// Install the hook.
pub fn install() {
    pilotlight_engine::memory::set_release_hook(release);
}

fn release() {
    let _ = pilotlight_sysmem::release_free_memory();
}
