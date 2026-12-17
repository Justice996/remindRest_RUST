use epaint_default_fonts::{EMOJI_ICON, HACK_REGULAR, NOTO_EMOJI_REGULAR, UBUNTU_LIGHT};
use miniz_oxide::deflate::compress_to_vec_zlib;
use std::{env, fs, path::PathBuf};

fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=assets/RemindRest.ico");
        println!("cargo:rerun-if-env-changed=REMINDREST_VERSION");
        let mut resource = winresource::WindowsResource::new();
        // 本地构建默认使用 Cargo 版本。发布任务从标签传入三段式版本号。
        if let Ok(version) = env::var("REMINDREST_VERSION") {
            let parts: Vec<_> = version.split('.').collect();
            assert_eq!(parts.len(), 3, "Expected major.minor.patch");
            let mut number = 0_u64;
            for part in parts {
                let value = part
                    .parse::<u16>()
                    .expect("Expected a Windows version component in 0..=65535");
                number = (number << 16) | u64::from(value);
            }
            resource
                .set("FileVersion", &version)
                .set("ProductVersion", &version)
                .set_version_info(winresource::VersionInfo::FILEVERSION, number << 16)
                .set_version_info(winresource::VersionInfo::PRODUCTVERSION, number << 16);
        }
        resource
            .set_icon("assets/RemindRest.ico")
            .set("ProductName", "RemindRest")
            .set("FileDescription", "RemindRest - 休息提醒助手")
            .set("InternalName", "RemindRest")
            .set("OriginalFilename", "RemindRest.exe")
            .compile()?;
    }

    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for (file, data) in [
        ("hack.z", HACK_REGULAR),
        ("ubuntu.z", UBUNTU_LIGHT),
        ("noto.z", NOTO_EMOJI_REGULAR),
        ("icons.z", EMOJI_ICON),
    ] {
        fs::write(out.join(file), compress_to_vec_zlib(data, 9))?;
    }
    Ok(())
}
