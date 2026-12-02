//! Windows only: embed the app icon and version info (VERSIONINFO) into `pilotinspect.exe`.
//!
//! On every other target this does nothing for Windows resources. On all targets, the build
//! channel comes from `PILOTINSPECT_BUILD_CHANNEL`: `nightly-v1` compiles a Nightly build with
//! its own version identity, `stable`/unset is the stable build, and anything else is refused.

#[path = "src/build_channel.rs"]
mod build_channel;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/build_channel.rs");
    println!("cargo:rerun-if-changed=../../assets/app-icon/pilotinspect.ico");
    println!("cargo:rerun-if-changed=../../assets/app-icon/pilotinspect-nightly.ico");
    println!("cargo:rerun-if-env-changed=PILOTINSPECT_REQUIRE_WINRES");
    println!("cargo:rerun-if-env-changed=PILOTINSPECT_BUILD_SHA");
    println!("cargo:rerun-if-env-changed=PILOTINSPECT_BUILD_CHANNEL");
    println!("cargo:rerun-if-env-changed=PILOTINSPECT_VERSION");
    println!("cargo:rustc-check-cfg=cfg(pilotinspect_nightly_v1)");

    let nightly = match std::env::var("PILOTINSPECT_BUILD_CHANNEL").as_deref() {
        Ok("nightly-v1") => {
            println!("cargo:rustc-cfg=pilotinspect_nightly_v1");
            true
        }
        Ok("stable" | "") | Err(std::env::VarError::NotPresent) => false,
        _ => {
            eprintln!("unsupported PILOTINSPECT_BUILD_CHANNEL (expected stable or nightly-v1)");
            std::process::exit(1);
        }
    };
    let built_version = if nightly {
        match std::env::var("PILOTINSPECT_VERSION") {
            Ok(version) if build_channel::is_nightly_version(&version) => version,
            _ => {
                eprintln!("nightly-v1 requires an explicit PILOTINSPECT_VERSION feed identity");
                std::process::exit(1);
            }
        }
    } else {
        std::env::var("CARGO_PKG_VERSION").unwrap_or_default()
    };
    println!("cargo:rustc-env=PILOTINSPECT_BUILT_VERSION={built_version}");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon(build_channel::windows_icon_path(nightly))
        .set("ProductName", if nightly { "PilotInspect Nightly" } else { "PilotInspect" })
        .set(
            "FileDescription",
            if nightly { "PilotInspect Nightly: find out how any software works" } else { "PilotInspect: find out how any software works" },
        )
        .set("LegalCopyright", "Copyright (c) the ArtCraft Team and the Craft Anything contributors. MIT OR Apache-2.0.")
        .set("OriginalFilename", "pilotinspect.exe")
        .set("InternalName", "pilotinspect");
    if nightly {
        // The Launcher verifies the PE ProductVersion against the exact feed identity, not FileVersion.
        res.set("ProductVersion", &built_version);
    }
    if let Err(e) = res.compile() {
        if std::env::var_os("PILOTINSPECT_REQUIRE_WINRES").is_some() {
            println!("cargo::error=embedding Windows resources failed: {e}");
            return;
        }
        println!("cargo:warning=pilotinspect.exe built without icon/version resources: {e}");
    }
}
