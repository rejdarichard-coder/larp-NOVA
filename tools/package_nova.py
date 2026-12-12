"""Build the Windows candidate from pinned upstream runtimes and fresh Cargo outputs."""
from hashlib import sha256
from pathlib import Path
import subprocess
import sys
from zipfile import ZipFile, ZIP_DEFLATED


def verified(path, digest):
    if sha256(Path(path).read_bytes()).hexdigest() != digest:
        raise ValueError(f"Release checksum mismatch: {path}")
    return ZipFile(path)


def replace_once(data, old, new):
    if data.count(old) != 1:
        raise ValueError(f"Unexpected launcher layout: {old!r}")
    return data.replace(old, new)


def package(base, sdk, destination):
    commit = subprocess.check_output(["git", "rev-parse", "HEAD"]).strip()
    shaders = Path("target/shader-replace")
    binary = Path("target/release/larp.exe")
    with (
        verified(base, "6038e5e303c7c490bf4d4977410b5cc571e04837583ec04da2988203399d797d") as amd,
        verified(sdk, "88b8a373f30e33f3558a77a93e634f11b8132fc3047ea1a8edeead32b8471990") as intel,
        ZipFile(destination, "w", ZIP_DEFLATED) as out,
    ):
        for name in amd.namelist():
            if name == "bin/larp.exe" or name.startswith("bin/shader-replace/"):
                continue
            data = amd.read(name)
            if name == "bin/launch.ps1":
                marker = b"$env:LARP_CACHE_DIR ="
                data = replace_once(data, marker, b". (Join-Path $bin 'nova.ps1')\r\n" + marker)
                end = b'Write-Host "exit $($p.ExitCode)"'
                data = replace_once(data, end, (
                    b"if ($env:LARP_CARD_TIMES -eq '1') {\r\n"
                    b"    try { & (Join-Path $bin 'capture.ps1') -LogPath $log }\r\n"
                    b"    catch { Write-Warning $_ }\r\n"
                    b"} elseif ($env:NOVA_BENCH -eq '1') {\r\n"
                    b"    try { & (Join-Path $bin 'benchmark.ps1') -LogPath $log }\r\n"
                    b"    catch { Write-Warning $_ }\r\n"
                    b"}\r\n" + end
                ))
            if name == "options.ini":
                for old, new in [(b"xess_fg = off", b"xess_fg = 2"),
                                 (b"game_taa = auto", b"game_taa = keep"),
                                 (b"pipeline_hold = all", b"pipeline_hold = drawn")]:
                    data = replace_once(data, old, new)
            out.writestr(name, data)
        for name in ["bin/libxell.dll", "bin/libxess_fg.dll", "LICENSE.txt", "third-party-programs.txt"]:
            out.writestr("bin/xess/" + Path(name).name, intel.read(name))
        out.write(binary, "bin/larp.exe")
        out.write("tools/nova.ps1", "bin/nova.ps1")
        out.write("tools/capture.ps1", "bin/capture.ps1")
        out.write("tools/profile.cmd", "profile.cmd")
        out.write("tools/benchmark.cmd", "benchmark.cmd")
        out.write("tools/benchmark.ps1", "bin/benchmark.ps1")
        for folder in (shaders, shaders / "uncapped"):
            for line in Path("shaders/replace/nova.txt").read_text().splitlines():
                name = line.split()[0] + ".dxil"
                variant = folder / "nova" / name
                data = variant.read_bytes()
                if not data.startswith(b"DXBC") or data == (folder / name).read_bytes():
                    raise ValueError(f"Missing or unchanged variant: {variant}")
                out.write(variant, variant.relative_to("target"))
        for src in Path("shaders/replace").iterdir():
            if src.suffix in (".hlsl", ".views", ".interface"):
                for folder in (shaders, shaders / "uncapped"):
                    path = folder / (src.stem + ".dxil" if src.suffix == ".hlsl" else src.name)
                    if not path.stat().st_size:
                        raise ValueError(f"Empty shader file: {path}")
                    out.write(path, path.relative_to("target"))
        for name in ["LICENSE", "README.md", "docs/NOVA_BENCHMARK_PROTOCOL.md", "docs/NOVA_CANDIDATE.md"]:
            out.write(name)
        out.writestr("NOVA-BUILD.txt", b"NOVA " + commit + b"\r\nRuntime base: iceboerg00/larp-amd amd-4.6.1; Intel XeSS 3.0.2\r\n")
        out.writestr("NOVA-source.zip", subprocess.check_output(["git", "archive", "--format=zip", "HEAD"]))
    with ZipFile(destination) as result:
        if result.testzip() or result.read("bin/larp.exe") != binary.read_bytes():
            raise ValueError("Archive verification failed")
        for item in ["benchmark.cmd", "bin/benchmark.ps1", "launcher.cmd", "series-s.cmd", "series-x.cmd", "bin/D3D12/D3D12Core.dll",
                     "bin/fsr/amd_fidelityfx_upscaler_dx12.dll", "shader-replace/456f02b52910aabc.pixel.dxil",
                     "shader-replace/uncapped/2dc364df5d3278b8.compute.dxil"]:
            if not result.getinfo(item).file_size:
                raise ValueError(f"Empty release entry: {item}")


if __name__ == "__main__":
    package(*sys.argv[1:])
