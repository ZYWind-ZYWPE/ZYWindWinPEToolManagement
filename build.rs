// build.rs —— 把图标与版本信息编译进 exe；找不到 rc.exe 时静默跳过
use std::path::{Path, PathBuf};
use std::process::Command;

fn find_rc() -> Option<(PathBuf, PathBuf, PathBuf)> {
    let kits = Path::new("C:\\Program Files (x86)\\Windows Kits\\10");
    let bin = kits.join("bin");
    let inc = kits.join("Include");

    let mut vers: Vec<String> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&bin) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.starts_with("10.") && e.path().is_dir() {
                vers.push(n);
            }
        }
    }
    vers.sort();
    vers.reverse();

    for v in &vers {
        let rc = bin.join(v).join("x64").join("rc.exe");
        let um = inc.join(v).join("um");
        let shared = inc.join(v).join("shared");
        if rc.exists() {
            return Some((rc, um, shared));
        }
    }
    None
}

fn main() {
    println!("cargo:rerun-if-changed=res/app.rc");
    println!("cargo:rerun-if-changed=res/app.ico");

    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let res = out.join("zytoolbox.res");

    let (rc, um, shared) = match find_rc() {
        Some(v) => v,
        None => {
            println!("cargo:warning=rc.exe not found, skipping icon resource");
            return;
        }
    };

    let res_dir = Path::new("res").canonicalize().unwrap_or_else(|_| PathBuf::from("res"));
    let rc_file = Path::new("res/app.rc")
        .canonicalize()
        .unwrap_or_else(|_| PathBuf::from("res/app.rc"));

    let out_res = match Command::new(&rc)
        .arg("/nologo")
        .arg(format!("/fo{}", res.display()))
        .arg(format!("/i{}", um.display()))
        .arg(format!("/i{}", shared.display()))
        .arg(format!("/i{}", res_dir.display()))
        .arg(&rc_file)
        .output()
    {
        Ok(o) => o,
        Err(e) => {
            println!("cargo:warning=rc.exe spawn failed: {}", e);
            return;
        }
    };

    if out_res.status.success() && res.exists() {
        println!("cargo:rustc-link-arg={}", res.display());
    } else {
        let err = String::from_utf8_lossy(&out_res.stderr);
        let o = String::from_utf8_lossy(&out_res.stdout);
        println!("cargo:warning=rc failed: {}{}", o.trim(), err.trim());
    }
}
