use image::{
    codecs::ico::{IcoEncoder, IcoFrame},
    imageops::FilterType,
    ExtendedColorType,
};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

fn tool(root: &Path, dirs: &[&str]) -> Option<PathBuf> {
    let Some((dir, rest)) = dirs.split_first() else {
        return root.is_file().then(|| root.to_owned());
    };
    if *dir != "*" {
        return tool(&root.join(dir), rest);
    }
    let mut entries: Vec<_> = fs::read_dir(root)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    entries.iter().rev().find_map(|dir| tool(dir, rest))
}

fn run(name: &str, path: Option<PathBuf>, dir: &Path, args: &[&str]) {
    let status = Command::new(path.unwrap_or_else(|| name.into()))
        .current_dir(dir)
        .args(args)
        .status()
        .unwrap_or_else(|e| {
            panic!("Cannot run {name}: {e}. Install Windows SDK and Visual Studio C++ Build Tools.")
        });
    assert!(status.success(), "{name} failed");
}

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.png");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    // Keep a portable fallback for users who copy only the executable.
    println!("cargo:rerun-if-changed=data/Fields");
    let mut bundled = Vec::new();
    for entry in fs::read_dir("data/Fields").into_iter().flatten().flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if path.is_file() && name.to_ascii_lowercase().ends_with(".png") {
            let key = name.to_ascii_lowercase();
            let absolute = env::current_dir().unwrap().join(&path);
            bundled.push(format!("({key:?}, include_bytes!({absolute:?}) as &[u8]),"));
        }
    }
    bundled.sort();
    fs::write(out.join("fields.rs"), format!("&[{}]", bundled.join("\n"))).unwrap();
    let icon = image::open("assets/icon.png").unwrap();
    let frames: Vec<_> = [16, 24, 32, 48, 64, 128, 256]
        .into_iter()
        .map(|n| {
            let pixels = icon.resize_exact(n, n, FilterType::Lanczos3).into_rgba8();
            IcoFrame::as_png(&pixels, n, n, ExtendedColorType::Rgba8).unwrap()
        })
        .collect();
    IcoEncoder::new(fs::File::create(out.join("app.ico")).unwrap())
        .encode_images(&frames)
        .unwrap();
    fs::write(
        out.join("app.rc"),
        r#"
1 ICON "app.ico"
1 VERSIONINFO
FILEVERSION 0,1,0,0
PRODUCTVERSION 0,1,0,0
FILETYPE 1
BEGIN
 BLOCK "StringFileInfo"
 BEGIN
  BLOCK "040904B0"
  BEGIN
   VALUE "FileDescription", "BSS"
   VALUE "ProductName", "BSS"
   VALUE "OriginalFilename", "BSS.exe"
   VALUE "FileVersion", "0.1.0"
   VALUE "ProductVersion", "0.1.0"
  END
 END
 BLOCK "VarFileInfo"
 BEGIN
  VALUE "Translation", 0x409, 1200
 END
END
"#,
    )
    .unwrap();
    let roots: Vec<PathBuf> = ["ProgramFiles(x86)", "ProgramFiles"]
        .iter()
        .filter_map(env::var_os)
        .map(PathBuf::from)
        .collect();
    let rc = roots
        .iter()
        .find_map(|p| tool(p, &["Windows Kits", "10", "bin", "*", "x64", "rc.exe"]));
    let cvt = roots.iter().find_map(|p| {
        tool(
            p,
            &[
                "Microsoft Visual Studio",
                "*",
                "*",
                "VC",
                "Tools",
                "MSVC",
                "*",
                "bin",
                "Hostx64",
                "x64",
                "cvtres.exe",
            ],
        )
    });
    run("rc.exe", rc, &out, &["/nologo", "/fo", "app.res", "app.rc"]);
    run(
        "cvtres.exe",
        cvt,
        &out,
        &["/nologo", "/machine:x64", "/out:app.obj", "app.res"],
    );
    println!(
        "cargo:rustc-link-arg-bin=BSS={}",
        out.join("app.obj").display()
    );
}
