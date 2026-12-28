// The DLL's exports are those of Windows' own winmm.dll (winmm.def, made by tools\gen-exports.ps1),
// so that it can sit beside a runtime's exe as winmm.dll and pass every call on.
fn main() {
    let def = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("winmm.def");
    println!("cargo:rerun-if-changed={}", def.display());
    let gnu = std::env::var("CARGO_CFG_TARGET_ENV").unwrap() == "gnu";
    println!("cargo:rustc-cdylib-link-arg={}{}", if gnu {""} else {"/DEF:"}, def.display());
    if std::env::var_os("CARGO_FEATURE_BODYMIX").is_some() {
        assert!(gnu, "BodyMix currently requires Windows GNU x64");
        let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
        let sdk = std::path::PathBuf::from(std::env::var_os("VICEHOOK_SDK").expect("Set VICEHOOK_SDK")).join("inc");
        println!("cargo:rerun-if-env-changed=VICEHOOK_SDK");
        println!("cargo:rerun-if-changed={}",sdk.display());
        for src in ["../integrated.cpp","../story.cpp","../pickup.cpp","../wardrobe.hpp","../look_store.hpp","../tattoo_probe.hpp","../clean_body.hpp"] {
            println!("cargo:rerun-if-changed={src}");
        }
        let obj=out.join("integrated.o");
        assert!(std::process::Command::new("g++").args(["-std=c++17","-O2","-fno-exceptions","-fno-rtti","-I"])
            .arg(sdk).args(["-c","../integrated.cpp","-o"]).arg(&obj).status().unwrap().success());
        println!("cargo:rustc-cdylib-link-arg={}",obj.display());
        println!("cargo:rustc-cdylib-link-arg=-static");
        println!("cargo:rustc-cdylib-link-arg=-l:libstdc++.a");
        for lib in ["gcc_eh","gcc",":libpthread.a","mingwex","msvcrt","kernel32"] {
            println!("cargo:rustc-cdylib-link-arg=-l{lib}");
        }
    }
    // PRIVATE build: the built-in vicki-voice's build id for its log (from vicki-voice's own
    // build.rs). With the rerun-if line above cargo re-runs this only when winmm.def changes, so
    // the stamp is that of the last build-script run, not of every build.
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    println!("cargo:rustc-env=VV_BUILD_TAG={secs}");
}
