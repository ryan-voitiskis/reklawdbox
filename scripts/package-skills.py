#!/usr/bin/env python3
"""Build one portable, reproducible ZIP per Reklawdbox skill using only the standard library."""
import argparse
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ROOT = Path(__file__).resolve().parents[1]


def package_skills(destination):
    destination.mkdir(parents=True, exist_ok=True)
    for entry in sorted((ROOT / "skills").glob("*/SKILL.md")):
        name = entry.parent.name
        text = entry.read_text(encoding="utf-8")
        if f"\nname: {name}\n" not in text.partition("\n---\n")[0] + "\n":
            raise ValueError(f"{entry} must declare its directory name in frontmatter")
        with ZipFile(destination / f"{name}.zip", "w") as archive:
            info = ZipInfo(f"{name}/SKILL.md")
            info.external_attr = 0o100644 << 16
            archive.writestr(info, text.encode("utf-8"), compress_type=ZIP_DEFLATED)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=ROOT / "site/public/skills")
    parser.add_argument("--check", type=Path, help="Verify published ZIPs against the current skill sources")
    options = parser.parse_args()
    if options.check:
        with TemporaryDirectory() as temp:
            expected = Path(temp)
            package_skills(expected)
            archives = lambda root: {path.name: path.read_bytes() for path in root.glob("reklawdbox-*.zip")}
            if archives(expected) != archives(options.check):
                parser.exit(1, "Published skill ZIPs differ from current sources. Rebuild the site.\n")
    else:
        package_skills(options.output)
