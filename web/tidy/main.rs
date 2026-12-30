//! cargo tidy [--check]: checks and formats the page in web/www with Biome. Cargo cannot install Biome, so this fetches the program that Cargo.toml names, once, into target/.
//! Nothing of it gets into Tinydroid.
use std::{fs, path::Path, process::{exit, Command}};

/// What Cargo.toml says about Biome
fn told<'a>(toml: &'a str, key: &str) -> Option<&'a str> {
    let t = toml.split("[package.metadata.biome]").nth(1)?;
    t.lines().filter_map(|l| l.split_once(" = ")).find(|(k, _)| k.trim_matches('"') == key).map(|(_, v)| v.trim_matches('"'))
}
fn stop(why: &str) -> ! { eprintln!("tidy: {why}"); exit(1) }
/// The SHA-256 of a file, from the tool that each system brings along
fn sum(f: &Path) -> Option<String> {
    let mut c = if cfg!(windows) { Command::new("certutil") } else if cfg!(target_os = "macos") { Command::new("shasum") } else { Command::new("sha256sum") };
    if cfg!(windows) { c.arg("-hashfile").arg(f).arg("SHA256"); } else if cfg!(target_os = "macos") { c.args(["-a", "256"]).arg(f); } else { c.arg(f); }
    let o = c.output().ok()?;
    String::from_utf8_lossy(&o.stdout).split_whitespace().find(|w| w.len() == 64 && w.bytes().all(|b| b.is_ascii_hexdigit())).map(str::to_lowercase)
}
fn main() {
    let check = match std::env::args().skip(1).collect::<Vec<_>>().as_slice() { [] => false, [a] if a == "--check" => true, _ => stop("cargo tidy [--check]") };
    let cpu = if cfg!(target_arch = "x86_64") { "x64" } else { "arm64" };
    let name = if cfg!(windows) { format!("win32-{cpu}.exe") } else if cfg!(target_os = "macos") { format!("darwin-{cpu}") } else { format!("linux-{cpu}-musl") };
    // (asked now and not when this was built: two clones may share one folder for what they build)
    let web = Path::new(&std::env::var_os("CARGO_MANIFEST_DIR").unwrap_or_else(|| stop("start it with cargo tidy"))).join("..");
    let toml = fs::read_to_string(web.join("Cargo.toml")).unwrap_or_else(|e| stop(&format!("web/Cargo.toml: {e}")));
    let (Some(v), Some(want)) = (told(&toml, "version"), told(&toml, &name)) else { stop("Cargo.toml names no Biome for this system") };
    let dir = web.join("../target/biome");
    let exe = dir.join(format!("{v}-{name}"));
    if !exe.exists() {
        eprintln!("tidy: fetching Biome {v}, about 80 to 110 MB, this once");
        let part = dir.join(format!("{v}-{name}.part"));
        fs::create_dir_all(&dir).unwrap_or_else(|e| stop(&format!("{}: {e}", dir.display())));
        let url = format!("https://github.com/biomejs/biome/releases/download/%40biomejs%2Fbiome%40{v}/biome-{name}");
        if !Command::new("curl").args(["-fL", "--progress-bar", "-o"]).arg(&part).arg(&url).status().is_ok_and(|s| s.success()) { stop("could not fetch it (this needs curl)"); }
        if sum(&part).as_deref() != Some(want) { let _ = fs::remove_file(&part); stop("what came is not the file that Cargo.toml names, so it is gone again"); }
        #[cfg(unix)]
        fs::set_permissions(&part, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap_or_else(|e| stop(&e.to_string()));
        fs::rename(&part, &exe).unwrap_or_else(|e| stop(&e.to_string()));
    }
    let mut c = Command::new(&exe);
    c.args(["check", "--error-on-warnings"]).args((!check).then_some("--write")).arg(".").current_dir(web.join("www"));
    exit(c.status().ok().and_then(|s| s.code()).unwrap_or(1))
}
