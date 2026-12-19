use std::{env, path::PathBuf, process::Command};
fn main() {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    for f in ["device", "host", "audio"] {
        let src = root.join(format!("native/{f}.cpp"));
        println!("cargo:rerun-if-changed={}", src.display());
        assert!(Command::new("cl.exe")
            .current_dir(&dir)
            .args([
                "/nologo",
                "/utf-8",
                "/std:c++17",
                "/O2",
                "/EHsc",
                "/MT",
                "/DNOMINMAX",
                "/DUNICODE",
                "/D_UNICODE",
                "/c"
            ])
            .arg(src)
            .stdout(std::process::Stdio::inherit())
            .status()
            .expect("Use the x64 Native Tools Command Prompt")
            .success());
        println!(
            "cargo:rustc-link-arg={}",
            dir.join(format!("{f}.obj")).display()
        );
    }
    for file in ["native/luma.rc", "native/luma.ico"] {
        println!("cargo:rerun-if-changed={file}");
    }
    let res = dir.join("luma.res");
    assert!(Command::new("rc.exe")
        .current_dir(root.join("native"))
        .arg("/nologo")
        .arg("/fo")
        .arg(&res)
        .arg("luma.rc")
        .status()
        .unwrap()
        .success());
    println!("cargo:rustc-link-arg={}", res.display());
    for lib in [
        "user32", "gdi32", "gdiplus", "ole32", "uuid", "shell32", "advapi32", "comdlg32", "dwmapi",
        "hid", "setupapi", "winmm",
    ] {
        println!("cargo:rustc-link-lib={lib}");
    }
}
