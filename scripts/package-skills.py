#!/usr/bin/env python3
"""Build or verify portable Reklawdbox skill ZIPs from the published workflow sources."""
import argparse
import json
import sys
import re
from collections import Counter
from io import BytesIO
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ROOT = Path(__file__).resolve().parents[1]
SKILLS = ROOT / "skills"
SOPS = ROOT / "site/src/partials/sops"
LINK = re.compile(r"\]\(references/([a-z0-9-]+)\.md\)")
PLAYLIST_IMPORT = "import XmlPlaylistImportSteps from './xml-playlist-import-steps.mdx';"
PLAYLIST_TAG = "<XmlPlaylistImportSteps />"


def reference(slug):
    text = (SOPS / f"{slug}.mdx").read_text(encoding="utf-8")
    if PLAYLIST_IMPORT in text or PLAYLIST_TAG in text:
        if text.count(PLAYLIST_IMPORT) != 1 or text.count(PLAYLIST_TAG) != 1:
            raise ValueError(f"Invalid playlist handoff in {slug}")
        handoff = (SOPS / "xml-playlist-import-steps.mdx").read_text(encoding="utf-8")
        text = text.replace(PLAYLIST_IMPORT + "\n", "").replace(PLAYLIST_TAG, handoff.rstrip("\n"))
    if re.search(r"^import\s+.+\s+from\s+|^<[A-Z]", text, re.MULTILINE):
        raise ValueError(f"Unresolved site component in {slug}")
    return text


def packages(sync=False):
    used = Counter()
    for entry in sorted(SKILLS.glob("*/SKILL.md")):
        name = entry.parent.name
        text = entry.read_text(encoding="utf-8")
        if not text.startswith(f"---\nname: {name}\ndescription: ") or "\n---\n" not in text[4:]:
            raise ValueError(f"Invalid skill name or description in {entry}")
        files = {"SKILL.md": text}
        for slug in sorted(set(LINK.findall(text))):
            used[slug] += 1
            relative = f"references/{slug}.md"
            source = reference(slug)
            local = entry.parent / relative
            if sync:
                local.parent.mkdir(exist_ok=True)
                local.write_bytes(source.encode("utf-8"))
            if not local.is_file() or local.read_bytes() != source.encode("utf-8"):
                raise ValueError(f"Stale or missing {local}. Run python3 scripts/package-skills.py --sync")
            files[relative] = source
        included = {p.relative_to(entry.parent).as_posix() for p in (entry.parent / "references").glob("*.md")}
        if included != set(files) - {"SKILL.md"}:
            obsolete = included - set(files)
            if not sync:
                raise ValueError(f"Unexpected references in {entry.parent}: {sorted(obsolete)}. Run with --sync")
            for name_to_remove in obsolete:
                (entry.parent / name_to_remove).unlink()
        result = BytesIO()
        with ZipFile(result, "w") as archive:
            for path, contents in files.items():
                info = ZipInfo(f"{name}/{path}")
                info.external_attr = 0o100644 << 16
                archive.writestr(info, contents.encode("utf-8"), compress_type=ZIP_DEFLATED)
        yield f"{name}.zip", result.getvalue()
    procedures = {p.stem for p in SOPS.glob("*.mdx") if not p.name.startswith("xml-")}
    if set(used) != procedures or any(count != 1 for count in used.values()):
        raise ValueError("Each published workflow procedure needs exactly one owning skill")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=ROOT / "site/public/skills")
    parser.add_argument("--check", type=Path, help="Verify built downloads against current sources")
    parser.add_argument("--runtime", action="store_true", help="Read the live help procedures as JSON on stdin and compare archived references")
    parser.add_argument("--sync", action="store_true", help="Refresh checkout skill references from the canonical site procedures")
    options = parser.parse_args()
    if options.runtime and not options.check:
        parser.error("--runtime requires --check")
    runtime = json.load(sys.stdin) if options.runtime else None
    try:
        expected = dict(packages(options.sync))
    except (ValueError, OSError) as error:
        parser.exit(1, f"{error}\n")
    if options.check:
        built = {p.name: p.read_bytes() for p in options.check.glob("reklawdbox-*.zip")}
        if expected != built:
            parser.exit(1, "Published skill ZIPs differ from current sources. Rebuild the site.\n")
        if options.runtime:
            procedures = {}
            for data in built.values():
                with ZipFile(BytesIO(data)) as archive:
                    for member in archive.namelist():
                        if "/references/" in member:
                            procedures[Path(member).stem] = archive.read(member).decode("utf-8")
            if procedures != runtime:
                parser.exit(1, "Packaged workflow references differ from the live MCP procedures.\n")
        return
    options.output.mkdir(parents=True, exist_ok=True)
    if options.output.resolve() == (ROOT / "site/public/skills").resolve():
        for previous in options.output.glob("reklawdbox-*.zip"):
            if previous.name not in expected:
                previous.unlink()
    for name, data in expected.items():
        (options.output / name).write_bytes(data)


if __name__ == "__main__":
    main()
