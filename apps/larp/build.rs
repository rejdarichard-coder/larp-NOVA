//! Exports the two data symbols the D3D12 loader reads to pick the Agility
//! SDK's runtime (`src/agility.rs`), and compiles the replacement shaders.
//!
//! The replacement shaders (`shaders/replace/`, its `README.md`) are loaded
//! by the layer from `target/shader-replace/`, compiled. They are compiled
//! here so that no build of the program leaves them out or behind their
//! sources: each `<16 hex>.<stage>.hlsl` into `<16 hex>.<stage>.dxil` when
//! that is missing or older than the source or than any include (`*.hlsli`,
//! `*.h` under `shaders/`); and a `.views` or `.interface` file beside a
//! source is copied beside the output. A file that fails, or is misnamed,
//! fails the build.
//!
//! The compiler is dxc: the one `DXC` names, else on a Windows host the
//! newest of the Windows Kits, else `dxc` on the path. Flags: `-O3` (dxc's
//! default, stated); validation on, which also writes the container's hash
//! (native D3D12 refuses a container without one outside developer mode);
//! `-Qstrip_reflect` drops the reflection part, which no runtime reads.
//!
//! The script runs again when anything under `shaders/` changes, and when
//! the output folder does: a compiled file taken out of it (to see a fault
//! go with a replacement) is put back by the next build. A build that
//! wrote into that folder is therefore followed by one more run of the
//! script, which writes nothing.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/EXPORT:D3D12SDKVersion,DATA");
        println!("cargo:rustc-link-arg-bins=/EXPORT:D3D12SDKPath,DATA");
    }
    // The build the command line and `zip-logs` name: the tag the checkout is
    // at, with -dirty for local changes (`git describe`);
    // LARP_RELEASE_VERSION for a build whose sources have no git (a release
    // zip); and nothing, read as "source", otherwise. A rebuild picks up a
    // new tag: cargo watches .git/HEAD, not the tags.
    println!("cargo:rerun-if-changed=../../.git/HEAD");
    println!("cargo:rerun-if-env-changed=LARP_RELEASE_VERSION");
    let version = std::env::var("LARP_RELEASE_VERSION")
        .ok()
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty())
        .or_else(|| {
            let out = std::process::Command::new("git")
                .args(["describe", "--tags", "--always", "--dirty"])
                .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(".."))
                .output()
                .ok()?;
            (out.status.success())
                .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
                .filter(|v| !v.is_empty())
        });
    if let Some(version) = version {
        println!("cargo:rustc-env=LARP_VERSION={version}");
    }
    replacements();
}

/// A replacement's stage names and dxc's target profiles.
const STAGES: [(&str, &str); 4] = [("compute", "cs_6_6"), ("pixel", "ps_6_6"), ("vertex", "vs_6_6"), ("mesh", "ms_6_6")];

/// The target profile of a file named `<16 hex>.<stage>` (without its
/// extension); `None` for any other name.
fn profile(name: &str) -> Option<&'static str> {
    let (hash, stage) = name.split_once('.')?;
    if hash.len() != 16 || !hash.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
        return None;
    }
    STAGES.iter().find(|(s, _)| *s == stage).map(|(_, p)| *p)
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// The newest include under `dir`, by modification time.
fn newest_include(dir: &Path, newest: &mut Option<SystemTime>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            newest_include(&path, newest);
        } else if matches!(path.extension().and_then(|e| e.to_str()), Some("hlsli" | "h")) {
            *newest = (*newest).max(modified(&path));
        }
    }
}

fn dxc() -> PathBuf {
    if let Some(named) = std::env::var_os("DXC").filter(|d| !d.is_empty()) {
        return named.into();
    }
    #[cfg(windows)]
    {
        let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
        let mut found: Vec<PathBuf> = std::fs::read_dir(kits)
            .into_iter()
            .flatten()
            .flatten()
            .map(|version| version.path().join("x64").join("dxc.exe"))
            .filter(|exe| exe.is_file())
            .collect();
        found.sort();
        if let Some(newest) = found.pop() {
            return newest;
        }
    }
    "dxc".into()
}

/// Compiles one replacement for a particular descriptor heap layout.
/// The source is staged beside the output so every variant gets the same
/// parameterized layout constants while normal includes resolve from sources.
fn compile(
    dxc: &Path,
    from: &Path,
    source_dir: &Path,
    to: &Path,
    profile: &str,
    heap_size: u32,
    variant: &str,
) -> Result<(), String> {
    let part = to.with_extension("dxil.part");
    let generated = to.with_extension("generated.hlsl");
    let source = std::fs::read_to_string(from).map_err(|e| format!("{}: {e}", from.display()))?;
    let source = source
        .replace("999999u", "LARP_NULL_SLOT")
        .replace("606782u", "LARP_TITLE_LIMIT")
        .replace("606783u", "LARP_HEAP_VIEW_SLOT");
    // NOVA builds triangle BLAS only (rt.rs). Specialize only the listed
    // queries, without touching dynamic flags, masks or candidate bodies.
    let source = if variant == "LARP_NOVA_TRIANGLE_RT" {
        assert!(source.contains("RayQuery<RAY_FLAG_"));
        assert!(!source.contains("RAY_FLAG_SKIP_TRIANGLES"));
        source.replace("RayQuery<RAY_FLAG_", "RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES | RAY_FLAG_")
    } else {
        source
    };
    let source = format!("#include \"view_heap_layout.hlsli\"\n{source}");
    std::fs::write(&generated, source).map_err(|e| format!("{}: {e}", generated.display()))?;
    let heap_define = format!("LARP_VIEW_HEAP_SIZE={heap_size}u");
    let mut compiler = Command::new(dxc);
    if variant == "LARP_NOVA_FP16" {
        compiler.args(["-enable-16bit-types", "-D", "NOVA_NATIVE_HALF=1"]);
    } else if !variant.is_empty() {
        compiler.args(["-D", "NOVA_FAST=1"]);
    }
    let run = compiler
        .args(["-nologo", "-T", profile, "-E", "main", "-HV", "2021", "-O3", "-Qstrip_reflect", "-D"])
        .arg(&heap_define)
        .arg("-I")
        .arg(source_dir)
        .arg(&generated)
        .arg("-Fo")
        .arg(&part)
        .output();
    let _ = std::fs::remove_file(&generated);
    let run = run.map_err(|e| format!("dxc ({}) did not start: {e}; name the compiler in DXC", dxc.display()))?;
    if !run.status.success() {
        return Err(format!("{} (heap {heap_size}):\n{}", from.display(), String::from_utf8_lossy(&run.stderr)));
    }
    std::fs::rename(&part, to).map_err(|e| format!("{}: {e}", to.display()))
}

fn replacements() {
    const PORTABLE_HEAP: u32 = 1_000_000;
    const UNCAPPED_HEAP: u32 = 1 << 21;
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let shaders = repo.join("shaders");
    let sources = shaders.join("replace");
    let out = repo.join("target").join("shader-replace");
    let uncapped = out.join("uncapped");
    let build_script = Path::new(env!("CARGO_MANIFEST_DIR")).join("build.rs");
    println!("cargo:rerun-if-changed={}", shaders.display());
    println!("cargo:rerun-if-changed={}", out.display());
    println!("cargo:rerun-if-env-changed=DXC");
    let Ok(entries) = std::fs::read_dir(&sources) else {
        return;
    };
    let mut files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    files.sort();
    for dir in [&out, &uncapped] {
        std::fs::create_dir_all(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    }
    let mut include = None;
    newest_include(&shaders, &mut include);
    let script_time = modified(&build_script).max(modified(&sources.join("nova.txt")));
    // Serialize builds sharing target/shader-replace. The lock lives
    // outside that directory so the runtime cannot see it as a shader.
    let lock = std::fs::File::options().create(true).write(true).truncate(false)
        .open(repo.join("target/nova-shaders.lock")).expect("open shader build lock");
    lock.lock().expect("lock shader build outputs");
    let variants = include_str!("../../shaders/replace/nova.txt");
    let mut jobs = Vec::new();
    let mut failed: Vec<String> = Vec::new();
    for path in &files {
        let (Some(name), Some(kind)) =
            (path.file_stem().and_then(|s| s.to_str()), path.extension().and_then(|e| e.to_str()))
        else {
            continue;
        };
        if !matches!(kind, "hlsl" | "views" | "interface") {
            continue;
        }
        let Some(profile) = profile(name) else {
            failed.push(format!("{}: not named <16 hex digits>.<compute|pixel|vertex|mesh>.{kind}", path.display()));
            continue;
        };
        let source_time = modified(path);
        if kind != "hlsl" {
            for dir in [&out, &uncapped] {
                let to = dir.join(format!("{name}.{kind}"));
                let newest = [source_time, script_time].into_iter().flatten().max();
                let current = modified(&to).zip(newest).is_some_and(|(made, required)| made >= required);
                if !current
                    && let Err(e) = std::fs::copy(path, &to)
                {
                    failed.push(format!("{}: {e}", to.display()));
                }
            }
            continue;
        }
        let newest = [source_time, include, script_time].into_iter().flatten().max();
        for (dir, heap_size) in [(&out, PORTABLE_HEAP), (&uncapped, UNCAPPED_HEAP)] {
            let extra = variants.lines().filter_map(|line| line.split_once(' '))
                .find_map(|(file, switch)| (file == name).then_some(switch));
            for variant in std::iter::once("").chain(extra) {
                let folder = if variant.is_empty() { dir.clone() } else { dir.join("nova") };
                std::fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{}: {e}", folder.display()));
                let to = folder.join(format!("{name}.dxil"));
                let current = modified(&to).zip(newest).is_some_and(|(made, required)| made >= required);
                if !current {
                    jobs.push((path.as_path(), to, profile, heap_size, variant));
                }
            }
        }
    }
    // Adapted from skuza-oss/vodka f6e2b6cf5 (GPL-3.0). Each DXC
    // process has distinct generated, partial and final output paths.
    if !jobs.is_empty() {
        let compiler = dxc();
        let workers = std::env::var("NUM_JOBS").ok().and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(1).clamp(1, 4).min(jobs.len());
        let queue = std::sync::Mutex::new(jobs.into_iter());
        let worker = || {
            std::iter::from_fn(|| queue.lock().unwrap().next())
                .filter_map(|(from, to, profile, heap, variant)| {
                    compile(&compiler, from, &sources, &to, profile, heap, variant).err()
                })
                .collect::<Vec<_>>()
        };
        std::thread::scope(|scope| {
            let others: Vec<_> = (1..workers).map(|_| scope.spawn(worker)).collect();
            failed.extend(worker());
            for handle in others {
                failed.extend(handle.join().unwrap());
            }
        });
        failed.sort_unstable();
    }
    assert!(failed.is_empty(), "replacement shaders:\n{}", failed.join("\n"));
}
