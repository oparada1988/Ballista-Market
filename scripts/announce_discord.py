#!/usr/bin/env python3
"""Post formatted Ballista Market plugin release & update embeds to Discord."""

from __future__ import annotations

import argparse
import datetime as dt
import json
import os
import re
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PLUGINS_DIR = ROOT / "plugins"

DEFAULT_MARKET_REPO = "oparada1988/Ballista-Market"
BALLISTA_PURPLE = 9520895  # #9146ff (matches Ballista Releases embed accent)

RUNTIME_LABELS = {
    "ballista": "Ballista Native (Rust)",
    "streamcontroller": "StreamController Bridge",
    "icon_pack": "Icon Pack",
    "wallpaper_pack": "Wallpaper Pack",
}

SURFACE_LABELS = {
    "keys": "Keys",
    "dials": "Dials",
    "touchscreen": "Touchscreen",
    "touch_strip": "Touch Strip",
}


def market_icon_url(repo: str) -> str:
    return f"https://raw.githubusercontent.com/{repo}/main/assets/ballista-market-icon.png"


def format_version(ver: str) -> str:
    v = ver.strip()
    return v if v.startswith("v") else f"v{v}"


def format_surfaces(surfaces: list[str] | None) -> str:
    if not surfaces:
        return "Keys"
    labels = [SURFACE_LABELS.get(s, s.replace("_", " ").title()) for s in surfaces]
    return " · ".join(labels)


def extract_github_owner_repo(github_url: str) -> tuple[str, str] | None:
    m = re.match(r"^https://github\.com/([^/]+)/([^/?#]+)", github_url.strip())
    if not m:
        return None
    owner, repo = m.group(1), m.group(2)
    if repo.endswith(".git"):
        repo = repo[:-4]
    return owner, repo


def fetch_github_release_notes(github_url: str, version: str) -> tuple[str | None, str | None]:
    """Fetch release body and HTML URL from GitHub Releases for v{version} (or {version})."""
    parsed = extract_github_owner_repo(github_url)
    if not parsed:
        return None, None
    owner, repo = parsed
    token = os.environ.get("GITHUB_TOKEN", "").strip()
    headers = {
        "Accept": "application/vnd.github+json",
        "User-Agent": "Ballista-Market-Announcer/1.0",
    }
    if token:
        headers["Authorization"] = f"Bearer {token}"

    clean_ver = version.strip().lstrip("v")
    for tag in (f"v{clean_ver}", clean_ver):
        api_url = f"https://api.github.com/repos/{owner}/{repo}/releases/tags/{tag}"
        req = urllib.request.Request(api_url, headers=headers)
        try:
            with urllib.request.urlopen(req, timeout=12) as resp:
                data = json.loads(resp.read().decode("utf-8"))
                body = (data.get("body") or "").strip()
                html_url = (data.get("html_url") or "").strip() or None
                if not body:
                    # Fallback to annotated tag message or tagged commit message on GitHub
                    body = fetch_github_tag_message(owner, repo, tag, headers) or ""
                return (body or None), html_url
        except Exception:
            continue
    return None, None


def fetch_github_tag_message(owner: str, repo: str, tag: str, headers: dict[str, str]) -> str | None:
    """Best-effort fallback to the annotated tag message or tagged commit message."""
    ref_url = f"https://api.github.com/repos/{owner}/{repo}/git/ref/tags/{tag}"
    try:
        with urllib.request.urlopen(urllib.request.Request(ref_url, headers=headers), timeout=10) as r:
            ref = json.loads(r.read().decode("utf-8"))
        obj = ref.get("object") or {}
        obj_type = obj.get("type", "")
        obj_url = obj.get("url", "")
        if not obj_url:
            return None
        with urllib.request.urlopen(urllib.request.Request(obj_url, headers=headers), timeout=10) as r2:
            detail = json.loads(r2.read().decode("utf-8"))
        if obj_type == "tag":
            msg = (detail.get("message") or "").strip()
            if msg:
                return msg
            commit_sha = (detail.get("object") or {}).get("sha")
            if commit_sha:
                c_url = f"https://api.github.com/repos/{owner}/{repo}/git/commits/{commit_sha}"
                with urllib.request.urlopen(urllib.request.Request(c_url, headers=headers), timeout=10) as r3:
                    cdetail = json.loads(r3.read().decode("utf-8"))
                return (cdetail.get("message") or "").strip() or None
        elif obj_type == "commit":
            return (detail.get("message") or "").strip() or None
    except Exception:
        return None
    return None


def truncate_markdown(text: str, max_len: int = 1800) -> str:
    text = text.strip()
    if len(text) <= max_len:
        return text
    cut = text[:max_len].rsplit("\n", 1)[0].rstrip()
    return (cut or text[:max_len]) + "\n… *(see full release notes on GitHub)*"


def kind_noun(runtime: str) -> tuple[str, str]:
    """Return (emoji, noun) for the item runtime."""
    if runtime == "icon_pack":
        return "🎨", "Icon Pack"
    if runtime == "wallpaper_pack":
        return "🖼️", "Wallpaper Pack"
    return "🧩", "Plugin"


def build_discord_payload(
    plugin: dict,
    *,
    is_new: bool,
    prev_version: str | None,
    market_repo: str = DEFAULT_MARKET_REPO,
    fetch_notes: bool = True,
) -> dict:
    name = plugin.get("name", plugin.get("id", "Unknown Plugin"))
    version = str(plugin.get("version", "0.0.0")).strip()
    ver_tag = format_version(version)
    runtime = plugin.get("runtime", "ballista")
    category = plugin.get("category", "Utility")
    author = plugin.get("author", "community")
    short_desc = (plugin.get("short_description") or "").strip()
    full_desc = (plugin.get("description") or "").strip()
    github_url = (plugin.get("github_url") or "").strip()
    download_url = (plugin.get("download_url") or "").strip()
    plugin_icon = (plugin.get("icon") or "").strip()
    hero_banner = (plugin.get("thumbnail") or "").strip()
    surfaces = plugin.get("surfaces") or []

    store_icon = market_icon_url(market_repo)
    market_url = f"https://github.com/{market_repo}"

    release_notes, release_url = (
        fetch_github_release_notes(github_url, version)
        if (fetch_notes and github_url)
        else (None, None)
    )

    emoji, noun = kind_noun(runtime)
    if is_new:
        title = f"✨ New {noun} in Ballista Market: {name} {ver_tag}"
        intro = f"A new {noun.lower()} is now available to install directly from **Ballista Store**!"
        how_to = f"Open **Ballista → Ballista Store**, search **{name}**, and click **Install**."
        ver_display = f"`{ver_tag}`"
    else:
        title = f"{emoji} {noun} Update: {name} {ver_tag}"
        intro = f"An update for **{name}** is now live in **Ballista Market**!"
        how_to = (
            f"Open **Ballista → Ballista Store** and click **Update to {ver_tag}** "
            f"(or **Update All**)."
        )
        ver_display = (
            f"`{format_version(prev_version)} → {ver_tag}`"
            if prev_version
            else f"`{ver_tag}`"
        )

    desc_parts = [intro]
    if short_desc:
        desc_parts.append(f"\n> {short_desc}")

    if is_new:
        if full_desc and full_desc != short_desc:
            desc_parts.append(f"\n### ✨ Overview\n{truncate_markdown(full_desc, 1400)}")
        elif release_notes:
            desc_parts.append(f"\n### ✨ Highlights\n{truncate_markdown(release_notes)}")
    elif release_notes:
        desc_parts.append(f"\n### 📝 What's Changed\n{truncate_markdown(release_notes)}")

    links = []
    if release_url:
        links.append(f"[Release Notes]({release_url})")
    if github_url:
        links.append(f"[GitHub Repository]({github_url})")
    if download_url:
        links.append(f"[Direct ZIP]({download_url})")
    links.append(f"[Ballista Market]({market_url})")

    embed: dict = {
        "author": {
            "name": "Ballista Market",
            "url": market_url,
            "icon_url": store_icon,
        },
        "title": title,
        "url": release_url or github_url or market_url,
        "description": "\n".join(desc_parts),
        "color": BALLISTA_PURPLE,
        "fields": [
            {"name": "📦 Version", "value": ver_display, "inline": True},
            {
                "name": "⚙️ Runtime",
                "value": RUNTIME_LABELS.get(runtime, runtime),
                "inline": True,
            },
            {"name": "🏷️ Category", "value": category, "inline": True},
            {"name": "🖥️ Surfaces", "value": format_surfaces(surfaces), "inline": True},
            {"name": "👤 Author", "value": f"`@{author}`", "inline": True},
            {"name": "⚡ How to Get It", "value": how_to, "inline": False},
            {"name": "🔗 Useful Links", "value": " • ".join(links), "inline": False},
        ],
        "footer": {
            "text": "Ballista Market • Official Ballista Plugin Store",
            "icon_url": store_icon,
        },
        "timestamp": dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    }

    # Showcase both the square Plugin Icon (thumbnail) and Spotlight Hero Banner (full-width image)
    if plugin_icon.startswith("https://"):
        embed["thumbnail"] = {"url": plugin_icon}
    else:
        embed["thumbnail"] = {"url": store_icon}

    if hero_banner.startswith("https://"):
        embed["image"] = {"url": hero_banner}

    return {
        "username": "Ballista Market",
        "avatar_url": store_icon,
        "embeds": [embed],
    }


def load_json_at_ref(git_ref: str, rel_path: str) -> dict | None:
    res = subprocess.run(
        ["git", "-C", str(ROOT), "show", f"{git_ref}:{rel_path}"],
        capture_output=True,
        text=True,
        check=False,
    )
    if res.returncode != 0 or not res.stdout.strip():
        return None
    try:
        return json.loads(res.stdout)
    except json.JSONDecodeError:
        return None


def detect_changed_plugins(before: str, after: str) -> list[tuple[dict, bool, str | None]]:
    """Return list of (plugin_dict, is_new, prev_version) for added or version-bumped plugins."""
    zero_sha = "0" * 40
    base = f"{after}~1" if (not before or before == zero_sha) else before

    res = subprocess.run(
        [
            "git",
            "-C",
            str(ROOT),
            "diff",
            "--name-status",
            base,
            after,
            "--",
            "plugins/*/plugin.json",
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    if res.returncode != 0:
        print(f"git diff warning: {res.stderr.strip()}", file=sys.stderr)
        return []

    changes: list[tuple[dict, bool, str | None]] = []
    for raw_line in res.stdout.splitlines():
        parts = raw_line.strip().split("\t")
        if len(parts) < 2:
            continue
        status = parts[0]
        rel_path = parts[-1]
        if status.startswith("D"):
            continue

        cur_path = ROOT / rel_path
        if not cur_path.is_file():
            continue
        try:
            cur_data = json.loads(cur_path.read_text(encoding="utf-8"))
        except Exception as e:
            print(f"Skipping unreadable manifest {rel_path}: {e}", file=sys.stderr)
            continue

        if status.startswith("A"):
            changes.append((cur_data, True, None))
        else:
            prev_data = load_json_at_ref(base, rel_path)
            if prev_data is None:
                changes.append((cur_data, True, None))
            else:
                old_ver = str(prev_data.get("version", "")).strip()
                new_ver = str(cur_data.get("version", "")).strip()
                if new_ver and new_ver != old_ver:
                    changes.append((cur_data, False, old_ver or None))
    return changes


def post_webhook(webhook_url: str, payload: dict) -> None:
    body = json.dumps(payload).encode("utf-8")
    req = urllib.request.Request(
        webhook_url,
        data=body,
        method="POST",
        headers={
            "Content-Type": "application/json",
            "User-Agent": "Ballista-Market-Announcer/1.0",
        },
    )
    try:
        with urllib.request.urlopen(req, timeout=15) as resp:
            if resp.status >= 300:
                raise RuntimeError(f"Discord webhook returned HTTP {resp.status}")
    except urllib.error.HTTPError as e:
        detail = e.read().decode("utf-8", errors="replace")
        raise RuntimeError(f"Discord webhook HTTP {e.code}: {detail}") from e


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Announce new or updated Ballista Market plugins to Discord."
    )
    parser.add_argument("--before", default="", help="Git commit SHA before push")
    parser.add_argument("--after", default="HEAD", help="Git commit SHA after push")
    parser.add_argument("--plugin-id", default="", help="Manually announce a single plugin ID")
    parser.add_argument(
        "--prev-version",
        default="",
        help="Optional previous version when using --plugin-id (omit for new/single display)",
    )
    parser.add_argument(
        "--is-new",
        action="store_true",
        help="Format manual --plugin-id announcement as a brand-new plugin launch",
    )
    parser.add_argument(
        "--market-repo",
        default=os.environ.get("GITHUB_REPOSITORY", DEFAULT_MARKET_REPO),
        help="GitHub owner/repo hosting Ballista-Market assets",
    )
    parser.add_argument(
        "--no-fetch-notes",
        action="store_true",
        help="Skip fetching GitHub Release notes via API",
    )
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="Print Discord JSON payload(s) without sending",
    )
    args = parser.parse_args()

    items: list[tuple[dict, bool, str | None]] = []
    if args.plugin_id.strip():
        pid = args.plugin_id.strip()
        manifest = PLUGINS_DIR / pid / "plugin.json"
        if not manifest.is_file():
            print(f"Error: Plugin manifest not found: {manifest}", file=sys.stderr)
            return 1
        data = json.loads(manifest.read_text(encoding="utf-8"))
        prev_v = args.prev_version.strip() or None
        items.append((data, args.is_new, prev_v))
    else:
        items = detect_changed_plugins(args.before.strip(), args.after.strip())

    if not items:
        print("No new plugins or plugin version bumps detected — skipping Discord announcement.")
        return 0

    webhook_url = os.environ.get("DISCORD_WEBHOOK_URL", "").strip()
    if not args.dry_run and not webhook_url:
        print(
            "Error: DISCORD_WEBHOOK_URL secret is not set in Ballista-Market repository settings.",
            file=sys.stderr,
        )
        return 1

    for idx, (plugin, is_new, prev_ver) in enumerate(items):
        payload = build_discord_payload(
            plugin,
            is_new=is_new,
            prev_version=prev_ver,
            market_repo=args.market_repo,
            fetch_notes=not args.no_fetch_notes,
        )
        if args.dry_run:
            print(json.dumps(payload, indent=2, ensure_ascii=False))
        else:
            post_webhook(webhook_url, payload)
            print(
                f"Posted Discord announcement for {plugin.get('name')} "
                f"{format_version(str(plugin.get('version', '')))}."
            )
            if idx + 1 < len(items):
                time.sleep(1.0)

    return 0


if __name__ == "__main__":
    sys.exit(main())
