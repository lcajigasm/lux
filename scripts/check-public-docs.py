#!/usr/bin/env python3
"""Check the local documentation and website against the release inputs."""
import re
import sys
import tomllib
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[1]
ASSETS = {"lux-macos-universal.dmg", "lux-linux-x86_64", "lux-linux-amd64.deb"}
VERSION = re.compile(r"(?<![\w.])v?(\d+\.\d+\.\d+)\b")
REPO = "https://github.com/lcajigasm/lux/"
SITE = "https://lcajigasm.github.io/lux/"


class Page(HTMLParser):
    def __init__(self, source):
        super().__init__()
        self.links = []
        self.ids = set()
        self.visible = []
        self.feed(source)
        self.close()

    def handle_starttag(self, tag, attrs):
        values = dict(attrs)
        if "id" in values:
            self.ids.add(values["id"])
        for attr in ("href", "src"):
            if values.get(attr):
                self.links.append(values[attr])
        if values.get("property") == "og:image":
            self.links.append(values.get("content", ""))

    def handle_data(self, data):
        self.visible.append(data)


def anchors(path):
    source = path.read_text()
    page = Page(source)
    for title in re.findall(r"^#{1,6}\s+(.+)$", source, re.M):
        page.ids.add(re.sub(r"[^\w -]", "", title.lower()).replace(" ", "-"))
    return page.ids


def check_link(root, source, link, version):
    url = urlsplit(link)
    if link.startswith(REPO + "releases/"):
        parts = url.path.split("/")[4:]
        if parts == ["latest"]:
            return
        if parts == ["tag", f"v{version}"]:
            return
        if parts[:2] == ["download", f"v{version}"] and len(parts) == 3 and parts[2] in ASSETS:
            return
        return f"unknown release target {link}"
    if link.startswith(SITE):
        target = root / "site" / unquote(url.path.removeprefix("/lux/"))
    elif link.startswith((REPO + "tree/main/", REPO + "blob/main/")):
        target = root / unquote(url.path.split("/main/", 1)[1])
    elif link.rstrip("/") == REPO + "wiki":
        target = root / "docs/wiki/Home.md"
    elif url.scheme or url.netloc:
        return
    else:
        target = source.parent / unquote(url.path) if url.path else source
    target = target.resolve()
    if not target.is_relative_to(root) or not target.exists():
        return f"missing local target {link}"
    if target.is_dir() and target.is_relative_to(root / "site"):
        target = target / "index.html"
        if not target.is_file():
            return f"missing index for {link}"
    if url.fragment and target.suffix in (".md", ".html"):
        if unquote(url.fragment) not in anchors(target):
            return f"missing anchor {link}"


def audit(root):
    version = tomllib.loads((root / "Cargo.toml").read_text())["workspace"]["package"]["version"]
    guides = root / "docs/guide"
    locales = [{p.name for p in (guides / lang).glob("*.md")} - {"README.md"} for lang in ("en", "es")]
    if not locales[0] or locales[0] != locales[1]:
        yield f"Unpaired guides: {locales[0] ^ locales[1]}"
    pages = [root / name for name in (
        "README.md", "README.es.md", "docs/wiki/Home.md", "docs/guide/README.md",
        "site/index.html", "site/es/index.html",
    )]
    pages.extend(guides.glob("*/*.md"))
    for path in pages:
        name = path.relative_to(root)
        if not path.is_file():
            yield f"{name}: missing"
            continue
        source = path.read_text()
        html = Page(source)
        if path.suffix == ".md":
            html.links.extend(re.findall(r"\]\(([^\s)]+)\)", source))
        versions = set(VERSION.findall(" ".join(html.visible)))
        if versions - {version}:
            yield f"{name}: expected Lux {version}, found {sorted(versions)}"
        if path.suffix == ".html":
            dmg = f"{REPO}releases/download/v{version}/lux-macos-universal.dmg"
            if dmg not in html.links or version not in versions:
                yield f"{name}: missing current release label or download"
        for link in html.links:
            error = check_link(root, path, link, version)
            if error:
                yield f"{name}: {error}"

    images = root / "site/assets/screenshots"
    mirrors = root / "docs/screenshots"
    names = {p.name for folder in (images, mirrors) for p in folder.glob("*.png")}
    if not names:
        yield "No screenshots found"
    for name in sorted(names):
        source, copy = mirrors / name, images / name
        if not source.is_file() or not copy.is_file():
            yield f"Unpaired screenshot: {name}"
            continue
        data = source.read_bytes()
        if not data.startswith(b"\x89PNG\r\n\x1a\n") or not data.endswith(b"IEND\xaeB`\x82"):
            yield f"Invalid or truncated screenshot: {name}"
        if copy.read_bytes() != data:
            yield f"Website screenshot differs from docs/screenshots/{name}"
    release = (root / ".github/workflows/release.yml").read_text()
    for asset in sorted(ASSETS | {"SHA256SUMS"}):
        if asset not in release:
            yield f"Missing release artifact in workflow: {asset}"


if __name__ == "__main__":
    errors = list(audit(ROOT))
    if errors:
        sys.exit("\n".join(errors))
    print("Public documentation, links, screenshots and release targets passed")
