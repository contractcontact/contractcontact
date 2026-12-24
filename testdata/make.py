#!/usr/bin/env python3
"""Writes the shared test files. Every reader, in every language, must give the
answer in expected.json for each of them, with 2026-12-24 as "today"."""
import json
import pathlib

HERE = pathlib.Path(__file__).parent


def text(s):
    b = s if isinstance(s, bytes) else s.encode()
    return len(b).to_bytes(4, "big") + b + bytes(-len(b) % 4)


def note(key, value):
    return bytes(4) + text(key) + text(value)


def leb(n):
    out = b""
    while True:
        n, low = n >> 7, n & 0x7F
        out += bytes([low | (0x80 if n else 0)])
        if not n:
            return out


def section(content, name=b"contractmetav0"):
    body = leb(len(name)) + name + content
    return b"\0" + leb(len(body)) + body


HEADER = b"\0asm\x01\0\0\0"
C, P, X = "security_contact", "security_policy", "security_expires"
MAIL, LINK = "mailto:security@example.org", "https://example.org/security"
ok = dict(status="found", contact=MAIL)


def one(*pairs):
    return HEADER + section(b"".join(note(k, v) for k, v in pairs))


cases = {
    "found": (one(("rsver", "1.90.0"), (C, MAIL), (P, LINK), (X, "2027-12-31")), dict(ok, policy=LINK, expires="2027-12-31")),
    "found-link": (one((C, LINK)), dict(status="found", contact=LINK)),
    "found-two-sections": (HEADER + section(note("rsver", "1.90.0")) + section(b"x", b"other") + section(note(C, MAIL)), ok),
    "found-last-day": (one((C, MAIL), (X, "2026-12-24")), dict(ok, expires="2026-12-24")),
    "missing": (one(("rsver", "1.90.0")), dict(status="missing")),
    "missing-no-notes": (HEADER, dict(status="missing")),
    "expired": (one((C, MAIL), (X, "2026-12-23")), dict(ok, status="expired", expires="2026-12-23")),
}
invalid = {
    "not-wasm": b"hello",
    "empty-file": b"",
    "cut-short": one((C, MAIL))[:-8],
    "huge-length": HEADER + section(bytes(4) + b"\xff\xff\xff\xff"),
    "javascript-link": one((C, "javascript:alert(1)")),
    "http-link": one((C, "http://example.org")),
    "link-with-user": one((C, "https://example.org@evil.example")),
    "mail-with-header": one((C, "mailto:a?bcc=b@example.org")),
    "mail-without-domain": one((C, "mailto:security")),
    "space": one((C, "mailto:security@example.org ")),
    "hidden-character": one((C, "mailto:secu\u202erity@example.org")),
    "bad-bytes": one((C, b"mailto:\xff@example.org")),
    "too-long": one((C, "https://example.org/" + "a" * 256)),
    "two-contacts": one((C, MAIL), (C, "mailto:other@example.org")),
    "bad-date": one((C, MAIL), (X, "2027-02-29")),
    "bad-policy": one((C, MAIL), (P, "example.org")),
    "policy-without-contact": one((P, LINK)),
}
cases |= {f"invalid-{k}": (v, dict(status="invalid")) for k, v in invalid.items()}

expected = {}
for name, (wasm, answer) in cases.items():
    (HERE / f"{name}.wasm").write_bytes(wasm)
    expected[f"{name}.wasm"] = answer
(HERE / "expected.json").write_text(json.dumps(expected, indent=2) + "\n")
