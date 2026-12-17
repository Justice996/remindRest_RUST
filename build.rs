use epaint_default_fonts::{EMOJI_ICON, HACK_REGULAR, NOTO_EMOJI_REGULAR, UBUNTU_LIGHT};
use miniz_oxide::deflate::compress_to_vec_zlib;
use std::{env, fs, path::PathBuf};

fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=build.rs");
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
