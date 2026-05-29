use std::env;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let mode = args.first().map(String::as_str).unwrap_or("native");
    let result = match mode {
        "native" => export_native(),
        "web" | "wasm" => export_web(),
        "all" => export_native().and_then(|_| export_web()),
        "--help" | "-h" | "help" => {
            print_help();
            Ok(())
        }
        other => Err(format!(
            "unknown export target `{other}`. Use `native`, `web`, or `all`."
        )),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("export failed: {error}");
            ExitCode::FAILURE
        }
    }
}

fn print_help() {
    println!(
        "Runewitch exporter\n\n\
         Usage:\n\
           cargo run --bin export -- native   Build a native desktop binary\n\
           cargo run --bin export -- web      Build the WASM web bundle with Trunk\n\
           cargo run --bin export -- all      Build both native and web exports\n\n\
         Outputs:\n\
           exports/native/<host-triple>/\n\
           exports/web/"
    );
}

fn export_native() -> Result<(), String> {
    run(Command::new("cargo").args(["build", "--release", "--bin", "bevy-runewitch"]))?;

    let host = host_triple()?;
    let binary_name = binary_name();
    let source = Path::new("target").join("release").join(&binary_name);
    let out_dir = Path::new("exports").join("native").join(host);
    fs::create_dir_all(&out_dir).map_err(describe_io("create native export directory"))?;
    fs::copy(&source, out_dir.join(&binary_name)).map_err(describe_io("copy native binary"))?;

    println!("native export written to {}", out_dir.display());
    Ok(())
}

fn export_web() -> Result<(), String> {
    run(Command::new("trunk")
        .env_remove("NO_COLOR")
        .args(["build", "--release"]))?;

    let out_dir = Path::new("exports").join("web");
    if out_dir.exists() {
        fs::remove_dir_all(&out_dir).map_err(describe_io("clean web export directory"))?;
    }
    copy_dir(Path::new("dist"), &out_dir).map_err(describe_io("copy web bundle"))?;

    println!("web export written to {}", out_dir.display());
    Ok(())
}

fn host_triple() -> Result<String, String> {
    let output = Command::new("rustc")
        .arg("-vV")
        .output()
        .map_err(|error| format!("run rustc -vV: {error}"))?;
    if !output.status.success() {
        return Err("rustc -vV failed".to_string());
    }
    let stdout = String::from_utf8(output.stdout).map_err(|_| "rustc output was not UTF-8")?;
    stdout
        .lines()
        .find_map(|line| line.strip_prefix("host: ").map(str::to_string))
        .ok_or_else(|| "could not detect rustc host triple".to_string())
}

fn binary_name() -> String {
    if cfg!(windows) {
        "bevy-runewitch.exe".to_string()
    } else {
        "bevy-runewitch".to_string()
    }
}

fn run(command: &mut Command) -> Result<(), String> {
    let program = command.get_program().to_string_lossy().to_string();
    let args = command
        .get_args()
        .map(OsStr::to_string_lossy)
        .collect::<Vec<_>>()
        .join(" ");
    println!("running: {program} {args}");
    let status = command
        .status()
        .map_err(|error| format!("start `{program}`: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("`{program} {args}` exited with {status}"))
    }
}

fn copy_dir(source: &Path, target: &Path) -> io::Result<()> {
    fs::create_dir_all(target)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let path = entry.path();
        let destination = target.join(entry.file_name());
        if path.is_dir() {
            copy_dir(&path, &destination)?;
        } else {
            fs::copy(&path, &destination)?;
        }
    }
    Ok(())
}

fn describe_io(action: &'static str) -> impl FnOnce(io::Error) -> String {
    move |error| format!("{action}: {error}")
}
