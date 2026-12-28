"""Check repository-relative Markdown and HTML links offline, including case."""
from html import unescape
import posixpath
import re
from urllib.parse import unquote, urlsplit

import audit


def anchors(text):
    ids = set(re.findall(r"""(?:id|name)=["']([^"']+)["']""", text))
    for title in re.findall(r"^#{1,6}\s+(.+)$", text, re.M):
        base = re.sub(r"[^\w -]", "", unescape(title).lower()).replace(" ", "-")
        slug = base
        n = 0
        while slug in ids:
            n += 1
            slug = f"{base}-{n}"
        ids.add(slug)
    return ids


def check(root, names):
    pages = {name: (root / name).read_text(encoding="utf-8-sig")
             for name in names if name.endswith(".md")}
    targets = set(names) | {"."}
    for path in names:
        while "/" in path:
            path = posixpath.dirname(path)
            targets.add(path)
    for name, text in pages.items():
        fenced = False
        for line_no, line in enumerate(text.splitlines(), 1):
            if line.lstrip().startswith(("~~~", "```")):
                fenced = not fenced
                continue
            if fenced:
                continue
            links = re.findall(r"""\]\(\s*<?([^\s)>]+)|(?:href|src)=["']([^"']+)["']|^\s*\[[^\]]+\]:\s*<?([^ >]+)""", line)
            for match in links:
                link = urlsplit(unescape("".join(match)))
                if link.scheme or link.netloc:
                    continue
                path = unquote(link.path)
                base = "" if path.startswith("/") else posixpath.dirname(name)
                dest = posixpath.normpath(posixpath.join(base, path.lstrip("/"))) if path else name
                if dest not in targets:
                    yield f"{name}:{line_no}: missing target {dest}"
                elif link.fragment and dest in pages and unquote(link.fragment) not in anchors(pages[dest]):
                    yield f"{name}:{line_no}: missing anchor in {dest}"


if __name__ == "__main__":
    names = []
    issues = list(audit.audit_sources(audit.ROOT, names))
    if not issues:
        issues.extend(check(audit.ROOT, names))
    if issues:
        raise SystemExit("\n".join(issues))
    print("OK internal links in", sum(x.endswith(".md") for x in names), "Markdown files")
