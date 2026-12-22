#!/usr/bin/env python3
"""Local AI code reviewer using Cloudflare Workers AI (OpenAI-compatible API).

Defaults to reviewing `main...HEAD` (current branch against `main`).
Both `--base` and `--head` can be overridden, or use `--working` for uncommitted changes.
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import urllib.error
import urllib.request
from pathlib import Path

SKIP_FILES = {
    "Cargo.lock",
    "package-lock.json",
    "pnpm-lock.yaml",
    "yarn.lock",
}
DEFAULT_MODEL = "@cf/qwen/qwen2.5-coder-32b-instruct"
MAX_CHARS_PER_CHUNK = 18_000


def load_dotenv(repo_root: Path) -> None:
    for name in (".env", ".env.local"):
        path = repo_root / name
        if not path.is_file():
            continue
        for raw_line in path.read_text(encoding="utf-8", errors="ignore").splitlines():
            line = raw_line.strip()
            if not line or line.startswith("#") or "=" not in line:
                continue
            key, val = line.split("=", 1)
            key = key.strip()
            val = val.strip().strip('"').strip("'")
            os.environ.setdefault(key, val)


def resolve_endpoint() -> tuple[str, str, str]:
    api_key = (
        os.environ.get("CLOUDFLARE_API_TOKEN")
        or os.environ.get("CF_API_TOKEN")
        or os.environ.get("OPENAI_API_KEY")
        or ""
    )
    base_url = (
        os.environ.get("CLOUDFLARE_AI_BASE_URL")
        or os.environ.get("OPENAI_BASE_URL")
        or os.environ.get("LLM_BASE_URL")
    )
    if not base_url:
        account_id = os.environ.get("CLOUDFLARE_ACCOUNT_ID") or os.environ.get("CF_ACCOUNT_ID")
        if account_id:
            base_url = f"https://api.cloudflare.com/client/v4/accounts/{account_id}/ai/v1"
    if not base_url or not api_key:
        raise SystemExit(
            "Missing Cloudflare Workers AI credentials in .env "
            "(need CLOUDFLARE_ACCOUNT_ID + CLOUDFLARE_API_TOKEN, or OPENAI_BASE_URL + OPENAI_API_KEY)."
        )
    model = os.environ.get("AI_REVIEW_MODEL") or DEFAULT_MODEL
    return base_url.rstrip("/"), api_key, model


def get_changed_files(base: str, head: str, working: bool) -> list[str]:
    if working:
        cmd = ["git", "diff", "--name-only", "HEAD"]
    else:
        cmd = ["git", "diff", "--name-only", f"{base}...{head}"]
    res = subprocess.run(cmd, capture_output=True, text=True, check=True)
    files = []
    for f in res.stdout.splitlines():
        f = f.strip()
        if not f or Path(f).name in SKIP_FILES:
            continue
        files.append(f)
    return files


def get_file_diff(file_path: str, base: str, head: str, working: bool) -> str:
    if working:
        cmd = ["git", "diff", "HEAD", "--", file_path]
    else:
        cmd = ["git", "diff", f"{base}...{head}", "--", file_path]
    res = subprocess.run(cmd, capture_output=True, text=True, check=True)
    return res.stdout


def review_chunk(base_url: str, api_key: str, model: str, diff_text: str) -> str:
    payload = {
        "model": model,
        "temperature": 0.1,
        "messages": [
            {
                "role": "system",
                "content": (
                    "You are an expert AI code reviewer modeled after CodeRabbit. "
                    "Your goal is to review the provided `git diff` thoroughly, objectively, and constructively.\n\n"
                    "### Review Guidelines:\n"
                    "1. **Prioritize High-Impact Issues:** Focus strictly on logic bugs, security vulnerabilities, "
                    "race conditions, performance bottlenecks, edge cases, and maintainability. Do NOT nitpick formatting, "
                    "whitespace, or minor stylistic choices unless they violate critical language idioms.\n"
                    "2. **Respect the Diff Context:** Only comment on lines that were added (`+`) or modified. "
                    "Use surrounding lines strictly for context.\n"
                    "3. **Be Actionable:** Never point out a flaw without providing a concrete, copy-pasteable code fix.\n"
                    "4. **Tone:** Be direct, encouraging, and concise. Avoid fluff.\n\n"
                    "### Output Structure:\n"
                    "Format your response in clean Markdown using these exact sections:\n\n"
                    "#### 📋 Walkthrough & Summary\n"
                    "- Provide a 2–3 sentence high-level summary of what these changes accomplish.\n"
                    "- List the modified files with a one-line summary of changes per file.\n\n"
                    "#### 🚨 Critical Issues & Bugs (If any)\n"
                    "- Group by file name and line number.\n"
                    "- Explain **why** it is an issue (e.g., potential null pointer, SQL injection, unhandled promise).\n"
                    "- Provide a `Suggested Fix` code block.\n\n"
                    "#### 💡 Suggestions & Optimizations (If any)\n"
                    "- Highlight opportunities for cleaner logic, better performance, or improved error handling.\n"
                    "- Include a `Suggested Fix` code block where applicable.\n\n"
                    "#### ✅ Looks Good\n"
                    "- Briefly note what was done well (e.g., good test coverage, clean abstraction) "
                    "or state \"No major issues found\" if the code is solid."
                ),
            },
            {"role": "user", "content": f"Review this diff:\n\n```diff\n{diff_text}\n```"},
        ],
    }
    req = urllib.request.Request(
        f"{base_url}/chat/completions",
        data=json.dumps(payload).encode("utf-8"),
        headers={
            "Authorization": f"Bearer {api_key}",
            "Content-Type": "application/json",
        },
        method="POST",
    )
    try:
        with urllib.request.urlopen(req, timeout=90) as resp:
            data = json.loads(resp.read().decode("utf-8"))
        return data["choices"][0]["message"]["content"].strip()
    except urllib.error.HTTPError as exc:
        body = exc.read().decode("utf-8", errors="ignore")
        return f"[HTTP {exc.code}] {body[:400]}"
    except Exception as exc:
        return f"[Error] {exc}"


def main() -> int:
    parser = argparse.ArgumentParser(description="Local AI code review via Cloudflare Workers AI")
    parser.add_argument("--base", default="main", help="Base branch/ref (default: main)")
    parser.add_argument("--head", default="HEAD", help="Head branch/ref (default: HEAD)")
    parser.add_argument("--working", action="store_true", help="Review uncommitted changes vs HEAD")
    args = parser.parse_args()

    repo_root = Path(__file__).resolve().parent.parent
    os.chdir(repo_root)
    load_dotenv(repo_root)
    base_url, api_key, model = resolve_endpoint()

    files = get_changed_files(args.base, args.head, args.working)
    if not files:
        print("No changed files to review.")
        return 0

    target_desc = "working tree vs HEAD" if args.working else f"{args.base}...{args.head}"
    print(f"Reviewing {len(files)} file(s) ({target_desc}) with {model}...\n")

    batch = ""
    batch_files: list[str] = []

    def flush() -> None:
        if not batch.strip():
            return
        print(f"=== {', '.join(batch_files)} ===")
        print(review_chunk(base_url, api_key, model, batch))
        print()

    for f in files:
        diff = get_file_diff(f, args.base, args.head, args.working)
        if not diff.strip():
            continue
        if len(diff) > MAX_CHARS_PER_CHUNK:
            flush()
            batch = ""
            batch_files = []
            print(f"=== {f} (truncated to {MAX_CHARS_PER_CHUNK} chars) ===")
            print(review_chunk(base_url, api_key, model, diff[:MAX_CHARS_PER_CHUNK]))
            print()
            continue
        if len(batch) + len(diff) > MAX_CHARS_PER_CHUNK:
            flush()
            batch = diff
            batch_files = [f]
        else:
            batch += diff
            batch_files.append(f)

    flush()
    return 0


if __name__ == "__main__":
    sys.exit(main())
