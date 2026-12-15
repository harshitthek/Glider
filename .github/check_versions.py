"""Fail before the Windows build if a package or lockfile version was missed."""

import json
import tomllib
from pathlib import Path


def verify(root: Path) -> str:
    def manifest(path: str) -> dict:
        return json.loads((root / path).read_text(encoding="utf-8"))

    def cargo(path: str) -> dict:
        return tomllib.loads((root / "src-tauri" / path).read_text(encoding="utf-8"))

    version = manifest("package.json")["version"]
    if not isinstance(version, str) or not version.strip():
        raise ValueError("Missing package.json version")
    npm = manifest("package-lock.json")
    package = cargo("Cargo.toml")["package"]
    locked = [p for p in cargo("Cargo.lock")["package"]
              if p["name"] == package["name"] and "source" not in p]
    if len(locked) != 1:
        raise ValueError("Expected one local application entry in Cargo.lock")
    versions = {
        "package-lock.json": npm["version"],
        "package-lock.json root package": npm["packages"][""]["version"],
        "tauri.conf.json": manifest("src-tauri/tauri.conf.json")["version"],
        "Cargo.toml": package["version"],
        "Cargo.lock": locked[0]["version"],
    }
    for source, value in versions.items():
        if value != version:
            raise ValueError(f"{source} has {value!r}, expected {version!r} from package.json")
    return version


if __name__ == "__main__":
    print("Glider", verify(Path(__file__).resolve().parents[1]))
