//! Windows only: embed the app icon and version info (VERSIONINFO) into `pilotlight.exe`, so
//! Explorer, the taskbar, the Start menu and Alt-Tab show the lynx.
//!
//! On every other target this does nothing. A missing resource compiler is a warning, so a
//! cross-compile from macOS or Linux still links, unless `PILOTLIGHT_REQUIRE_WINRES=1` turns it
//! into an error (for release and Nightly builds).

#[path = "src/build_channel.rs"]
mod build_channel;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=PILOTLIGHT_BUILD_CHANNEL");
    println!("cargo:rustc-check-cfg=cfg(pilotlight_nightly_v1)");
    // Only the Nightly producer sets this; anything else is a build error, never a silent fallback.
    let nightly = match std::env::var("PILOTLIGHT_BUILD_CHANNEL").as_deref() {
        Ok("nightly-v1") => {
            println!("cargo:rustc-cfg=pilotlight_nightly_v1");
            true
        }
        // An empty value (an unset CI input) means the default stable build.
        Ok("stable" | "") | Err(std::env::VarError::NotPresent) => false,
        _ => {
            eprintln!("unsupported PILOTLIGHT_BUILD_CHANNEL (expected stable or nightly-v1)");
            std::process::exit(1);
        }
    };
    println!("cargo:rerun-if-changed=../../assets/app-icon/pilotlight.ico");
    println!("cargo:rerun-if-changed=../../assets/app-icon/pilotlight-nightly.ico");
    println!("cargo:rerun-if-env-changed=PILOTLIGHT_REQUIRE_WINRES");
    println!("cargo:rerun-if-env-changed=PILOTLIGHT_VERSION");
    println!("cargo:rerun-if-env-changed=PILOTLIGHT_OVERRIDE_VERSION");
    let built_version = if nightly {
        // The feed identity: PILOTLIGHT_VERSION, or the packaging scripts' PILOTLIGHT_OVERRIDE_VERSION.
        match std::env::var("PILOTLIGHT_VERSION").or_else(|_| std::env::var("PILOTLIGHT_OVERRIDE_VERSION")) {
            Ok(version) if build_channel::is_nightly_version(&version) => version,
            _ => {
                eprintln!("nightly-v1 requires an explicit PILOTLIGHT_VERSION feed identity");
                std::process::exit(1);
            }
        }
    } else {
        std::env::var("CARGO_PKG_VERSION").unwrap_or_default()
    };
    println!("cargo:rustc-env=PILOTLIGHT_BUILT_VERSION={built_version}");
    println!("cargo:rerun-if-env-changed=PILOTLIGHT_BUILD_SHA");
    let built_commit = std::env::var("PILOTLIGHT_BUILD_SHA").unwrap_or_default();
    if nightly && !(built_commit.len() == 40 && built_commit.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))) {
        eprintln!("nightly-v1 requires the exact PILOTLIGHT_BUILD_SHA source commit");
        std::process::exit(1);
    }
    println!("cargo:rustc-env=PILOTLIGHT_BUILD_COMMIT={built_commit}");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon(build_channel::windows_icon_path(nightly))
        .set("ProductName", if nightly { "PilotLight Nightly" } else { "PilotLight" })
        .set(
            "FileDescription",
            if nightly { "PilotLight Nightly photo library and raw developer" } else { "PilotLight photo library and raw developer" },
        )
        .set("LegalCopyright", "Copyright (c) the LightCraft authors. MIT OR Apache-2.0.")
        .set("OriginalFilename", "pilotlight.exe")
        .set("InternalName", "pilotlight");
    if nightly {
        // The Launcher verifies the PE ProductVersion against the exact feed identity, not FileVersion.
        res.set("ProductVersion", &built_version);
    }
    if let Err(e) = res.compile() {
        if std::env::var_os("PILOTLIGHT_REQUIRE_WINRES").is_some() {
            panic!("embedding Windows resources failed: {e}");
        }
        println!("cargo:warning=pilotlight.exe built without icon/version resources: {e}");
    }
}
