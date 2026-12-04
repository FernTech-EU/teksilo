#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 FernTech

"""Publish the Teksilo workspace to crates.io, one crate at a time.

Drives ``cargo publish -p <crate>`` over the dependency-correct order
produced by :mod:`tools/check_release_order.py` (``--list``), and copes
with the two things that make a *first* publication awkward:

  * **crates.io rate-limits new crates.** The registry hands out a small
    burst of publishes and then refills one token every so often (at the
    time of writing: a burst of ~10 new crates, refilling ~1 per hour —
    but the script never hardcodes those numbers). Only a crate name that
    is not on crates.io yet counts against that limit: a first publication
    of the whole workspace spans many hours, a release that adds a few new
    crates spends part of the burst. On a 429 the server
    replies with the exact instant the next publish is allowed; this
    script parses that instant and sleeps until it, rather than guessing
    a backoff.

  * **The observed refill period is then reused as a pace.** Once a 429
    has been seen, the gap between the last accepted publish and the
    server's ``try again after`` instant *is* the refill period. The
    script remembers it and waits that long between subsequent publishes,
    so the remaining crates go through on the first attempt instead of
    burning a failed upload each time. ``--min-interval`` seeds that pace
    for one run when you already know it (it is not written to the state
    file); ``--max-interval`` caps a wildly large learned value.

Everything else is about being safely resumable across a run that long:

  * before each crate the script asks the sparse index whether that exact
    ``name@version`` is already up, and skips it if so — so re-running
    after a crash, a Ctrl-C, or a reboot picks up where it stopped;
  * a state file records what has been published plus the learned pace,
    so a resumed run does not immediately hammer the registry;
  * after each successful publish it waits for the version to actually
    appear in the index before moving on, because the next crate in the
    order may depend on it;
  * a ``crate version ... is already uploaded`` error is treated as
    success (the index is CDN-cached and can lag a stale 404).

Usage:
    python3 tools/publish_crates.py --plan          # show what would run
    python3 tools/publish_crates.py --dry-run       # cargo publish --dry-run
    python3 tools/publish_crates.py                 # the real thing
    python3 tools/publish_crates.py --limit 10      # just spend the burst
    python3 tools/publish_crates.py --start-at teksilo-widgets
    python3 tools/publish_crates.py --self-test     # parser unit checks

Authentication is cargo's: run ``cargo login`` first, or export
``CARGO_REGISTRY_TOKEN``. The script never sees or stores the token.

Note: cargo 1.90+ can publish a whole workspace in one go
(``cargo publish --workspace``), which handles ordering and index waits
itself — but it gives up on the first rate-limit refusal, which is fatal
for a first publication of more names than the burst allows. Hence this
script.

The version published is the one the manifests carry. A crate new in this
release is published at the release version, from the release commit,
after `cargo release` has bumped the workspace: its dependencies at the
current version are published by the same run, ahead of it. Publishing it
at a version already released (the manifests not bumped yet) would pair it
with the registry's copies of its dependencies, which lack this commit's
changes. The script refuses to publish when the tag ``v<version>`` exists
and is not the commit checked out (see ``tag_blocks_publish``).
"""

from __future__ import annotations

import argparse
import datetime as dt
import email.utils
import json
import os
import re
import subprocess
import sys
import time
import urllib.error
import urllib.request
from dataclasses import dataclass, field

SPARSE_INDEX = "https://index.crates.io"
USER_AGENT = "teksilo-publish-crates (https://github.com/ferntech-eu/teksilo)"

# --- Server-message recognition ---------------------------------------
#
# crates.io answers a throttled publish with HTTP 429 and a body along the
# lines of:
#
#   You have published too many new crates in a short period of time.
#   Please try again after 2026-07-23T15:04:05+0000 or email
#   help@crates.io to have your limit increased.
#
# The wording has changed over the years ("crates" vs "new crates" vs
# "versions of this crate"), so match the stable middle of the sentence
# rather than any one full phrasing.
_RATE_LIMIT_RES = [
    re.compile(r"too many (?:new )?crates? in a short period", re.I),
    re.compile(r"too many (?:versions|updates).{0,40}short period", re.I),
    # cargo prints the HTTP status with its reason phrase — "(status 429
    # Too Many Requests)". Match the phrase, never a bare 429: "exit
    # status 429" from a linker is a build failure, and reading one as a
    # rate limit would make the script sleep and retry it forever.
    re.compile(r"too many requests|\b429\b[^\n]{0,40}rate.?limit", re.I),
    # The proxy in front of crates.io refuses with an empty body, and cargo
    # then prints only this sentence.
    re.compile(r"failed to get a 200 OK response, got 429\b"),
]
# "this exact version is already on the registry" — the one failure that
# means "done", so it has to be the registry saying it. A bare "already
# exists" also shows up in packaging and build-script errors, and taking
# one for a successful publish would record the crate as done and skip it
# on every resume, stranding the workspace half-uploaded.
_ALREADY_UPLOADED_RE = re.compile(
    r"crate version\s+`?[^`\s]+`?\s+is already (?:uploaded|being uploaded)"
    r"|version\s+`?[^`\s]+`?\s+already (?:uploaded|exists)"
    r"|already (?:uploaded|exists) (?:on|in|at) (?:the )?(?:crates\.io|registry)",
    re.I)

# Cargo tees a lot before it ever talks to the registry: packaging, then
# a full verify build. The registry's reply is the tail of that, so the
# detectors are pointed at the tail alone — a compile error that happens
# to say "already exists" upstream must not be read as a reply.
_ERROR_SCOPE_RES = [
    re.compile(r"the remote server responded", re.I),
    re.compile(r"failed to publish", re.I),
    re.compile(r"^\s*Caused by:", re.M),
]
_SCOPE_FALLBACK_LINES = 40

# A timestamp anywhere in the message. Accepts the RFC-3339-ish forms
# crates.io has used, with or without a zone: 2026-07-23T15:04:05+0000,
# ...Z, ...+00:00, and the space-separated "2026-07-23 15:04:05 UTC".
_TIMESTAMP_RE = re.compile(
    r"\d{4}-\d{2}-\d{2}[T ]\d{2}:\d{2}:\d{2}(?:\.\d+)?"
    r"(?:\s*(?:Z|UTC|GMT|[+-]\d{2}:?\d{2}))?")
# The HTTP-date form crates.io sends today: "Fri, 04 Dec 2026 08:26:59 GMT".
_HTTP_DATE_RE = re.compile(
    r"(?:Mon|Tue|Wed|Thu|Fri|Sat|Sun), \d{1,2} [A-Z][a-z]{2} \d{4} "
    r"\d{2}:\d{2}:\d{2} (?:GMT|UTC|[+-]\d{4})")
# Relative forms, in case a proxy or a future crates.io answers that way.
_RETRY_AFTER_SECS_RE = re.compile(
    r"retry[- ]after\s*[:=]?\s*(\d+)", re.I)
_TRY_AGAIN_IN_RE = re.compile(
    r"try again in\s+(\d+)\s*(second|minute|hour)", re.I)


def now_utc() -> dt.datetime:
    return dt.datetime.now(dt.timezone.utc)


# ----------------------------------------------------------------------
# Parsing helpers (pure — covered by --self-test)
# ----------------------------------------------------------------------

def is_rate_limited(text: str) -> bool:
    """True when cargo's output is a registry throttling refusal."""
    return any(rx.search(text) for rx in _RATE_LIMIT_RES)


def is_already_uploaded(text: str) -> bool:
    """True when the failure is 'this exact version is already on the registry'."""
    return bool(_ALREADY_UPLOADED_RE.search(text))


def registry_error_text(output: str) -> str:
    """The tail of cargo's output that carries the registry's reply.

    Slices from the *last* anchor, so the scope is the final error rather
    than the packaging and verify-build noise before it. With no anchor
    at all (a short message, a proxy answering for itself) the last few
    lines stand in.
    """
    start = -1
    for rx in _ERROR_SCOPE_RES:
        for m in rx.finditer(output):
            start = max(start, m.start())
    if start >= 0:
        return output[start:]
    return "\n".join(output.splitlines()[-_SCOPE_FALLBACK_LINES:])


def parse_timestamp(raw: str) -> dt.datetime | None:
    """Parse one of the timestamp spellings crates.io emits, as aware UTC.

    A timestamp with no zone is read as UTC — that is what the registry
    means, and guessing local time would under-sleep by the UTC offset.
    """
    s = raw.strip()
    if _HTTP_DATE_RE.fullmatch(s):
        try:
            parsed = email.utils.parsedate_to_datetime(s.replace("UTC", "GMT"))
        except (TypeError, ValueError):
            return None
        if parsed.tzinfo is None:
            parsed = parsed.replace(tzinfo=dt.timezone.utc)
        return parsed.astimezone(dt.timezone.utc)
    # Normalize the zone suffix into something %z accepts.
    s = re.sub(r"\s*(?:UTC|GMT)$", "+0000", s)
    s = re.sub(r"Z$", "+0000", s)
    s = re.sub(r"^(\d{4}-\d{2}-\d{2}) ", r"\1T", s)
    for fmt in ("%Y-%m-%dT%H:%M:%S%z", "%Y-%m-%dT%H:%M:%S.%f%z",
                "%Y-%m-%dT%H:%M:%S", "%Y-%m-%dT%H:%M:%S.%f"):
        try:
            parsed = dt.datetime.strptime(s, fmt)
        except ValueError:
            continue
        if parsed.tzinfo is None:
            parsed = parsed.replace(tzinfo=dt.timezone.utc)
        return parsed.astimezone(dt.timezone.utc)
    return None


def parse_retry_at(text: str, reference: dt.datetime | None = None
                   ) -> dt.datetime | None:
    """Extract the instant the registry says the next publish is allowed.

    Absolute timestamps win over relative ones (crates.io sends an
    absolute instant, which survives a slow upload better than a duration
    measured from when we happened to read it).
    """
    reference = reference or now_utc()
    for rx in (_TIMESTAMP_RE, _HTTP_DATE_RE):
        m = rx.search(text)
        if m:
            parsed = parse_timestamp(m.group(0))
            if parsed:
                return parsed
    m = _RETRY_AFTER_SECS_RE.search(text)
    if m:
        return reference + dt.timedelta(seconds=int(m.group(1)))
    m = _TRY_AGAIN_IN_RE.search(text)
    if m:
        unit = {"second": 1, "minute": 60, "hour": 3600}[m.group(2).lower()]
        return reference + dt.timedelta(seconds=int(m.group(1)) * unit)
    return None


def index_path(name: str) -> str:
    """Sparse-index path for a crate, per cargo's own bucketing rules."""
    n = name.lower()
    if len(n) == 1:
        return f"1/{n}"
    if len(n) == 2:
        return f"2/{n}"
    if len(n) == 3:
        return f"3/{n[0]}/{n}"
    return f"{n[0:2]}/{n[2:4]}/{n}"


def human_duration(seconds: float) -> str:
    seconds = int(max(0, seconds))
    h, rem = divmod(seconds, 3600)
    m, s = divmod(rem, 60)
    if h:
        return f"{h}h{m:02d}m"
    if m:
        return f"{m}m{s:02d}s"
    return f"{s}s"


# ----------------------------------------------------------------------
# Registry queries
# ----------------------------------------------------------------------

def fetch_index_versions(name: str, timeout: float = 15.0) -> set[str] | None:
    """Versions of `name` present in the sparse index.

    Returns an empty set when the crate is unknown (404 — the normal case
    for a first publication), and ``None`` when the index could not be
    reached at all, so callers can tell "not published" from "don't know".
    """
    url = f"{SPARSE_INDEX}/{index_path(name)}"
    req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    try:
        with urllib.request.urlopen(req, timeout=timeout) as resp:
            body = resp.read().decode("utf-8", "replace")
    except urllib.error.HTTPError as exc:
        if exc.code == 404:
            return set()
        print(f"    warning: index lookup for {name} failed: HTTP {exc.code}",
              file=sys.stderr)
        return None
    except Exception as exc:  # noqa: BLE001 — network, DNS, TLS, timeouts
        print(f"    warning: index lookup for {name} failed: {exc}",
              file=sys.stderr)
        return None

    versions: set[str] = set()
    for line in body.splitlines():
        line = line.strip()
        if not line:
            continue
        try:
            versions.add(json.loads(line)["vers"])
        except (ValueError, KeyError):
            continue
    return versions


def wait_for_index(name: str, version: str, timeout: float,
                   poll: float = 5.0) -> bool:
    """Block until `name@version` is visible in the index (or `timeout`).

    The next crate in the release order may depend on this one, and cargo
    resolves that dependency from the registry, not from the workspace.
    cargo's own post-publish wait usually covers this; the extra poll
    turns "usually" into "checked".
    """
    deadline = time.monotonic() + timeout
    while True:
        versions = fetch_index_versions(name)
        if versions and version in versions:
            return True
        if time.monotonic() >= deadline:
            return False
        time.sleep(poll)


# ----------------------------------------------------------------------
# Workspace inspection
# ----------------------------------------------------------------------

def tag_blocks_publish(version: str, tag_commit: str | None,
                       head_commit: str) -> str | None:
    """Why publishing `version` from `head_commit` is refused, or None.

    `tag_commit` is the commit the tag `v<version>` names, None when there is
    no such tag. A release is published from its own commit: before the tag
    exists (the release commit, not pushed yet) or at the tag. A tag on
    another commit means `version` was already released from there, and the
    crates of this checkout would go out under its number."""
    if tag_commit is None or tag_commit == head_commit:
        return None
    return (f"v{version} is tagged on {tag_commit[:12]}, not on the commit "
            f"checked out ({head_commit[:12]}): {version} was released from "
            "there. Bump the workspace with `cargo release` and publish from "
            "the release commit.")


def git_commit(root: str, rev: str) -> str | None:
    """The commit `rev` names in the repository at `root`, or None."""
    proc = subprocess.run(["git", "rev-parse", "--verify", "--quiet",
                           rev + "^{commit}"], cwd=root,
                          capture_output=True, text=True)
    if proc.returncode != 0:
        return None
    return proc.stdout.strip() or None


def release_order(root: str) -> list[str]:
    """The publishable crates, dependencies first, from check_release_order.py."""
    script = os.path.join(os.path.dirname(os.path.abspath(__file__)),
                          "check_release_order.py")
    if not os.path.exists(script):
        raise SystemExit(f"error: {script} not found — it produces the order")
    proc = subprocess.run(
        [sys.executable, script, "--root", root, "--list"],
        capture_output=True, text=True)
    names = [ln.strip() for ln in proc.stdout.splitlines() if ln.strip()]
    if proc.returncode != 0:
        # --list exits non-zero on a release-blocking cycle; publishing
        # into a cycle would strand the workspace half-uploaded.
        sys.stderr.write(proc.stderr)
        raise SystemExit("error: check_release_order.py reported a "
                         "release-blocking problem — refusing to publish")
    if not names:
        raise SystemExit("error: check_release_order.py listed no crates")
    return names


def crate_versions(root: str) -> dict[str, str]:
    """name -> version for every workspace member, via `cargo metadata`."""
    proc = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"],
        cwd=root, capture_output=True, text=True)
    if proc.returncode != 0:
        sys.stderr.write(proc.stderr)
        raise SystemExit("error: `cargo metadata` failed")
    meta = json.loads(proc.stdout)
    return {pkg["name"]: pkg["version"] for pkg in meta["packages"]}


# ----------------------------------------------------------------------
# Run state (resumable across crashes, reboots, and Ctrl-C)
# ----------------------------------------------------------------------

@dataclass
class State:
    path: str
    version: str = ""
    published: list[str] = field(default_factory=list)
    # Learned registry pace, in seconds: the gap the server enforced
    # between two accepted publishes. None until a 429 teaches us one.
    interval: float | None = None
    # Wall-clock (epoch seconds) of the last accepted publish. Kept across
    # runs so a resumed run does not immediately spend a token it doesn't
    # have.
    last_publish: float | None = None
    burst: int | None = None  # uploads accepted before the first 429

    @classmethod
    def load(cls, path: str, version: str) -> State:
        try:
            with open(path, encoding="utf-8") as fh:
                data = json.load(fh)
        except (OSError, ValueError):
            return cls(path=path, version=version)
        if data.get("version") != version:
            # A different workspace version: the published list refers to
            # other artifacts and must not gate this run.
            return cls(path=path, version=version)
        return cls(path=path, version=version,
                   published=list(data.get("published", [])),
                   interval=data.get("interval"),
                   last_publish=data.get("last_publish"),
                   burst=data.get("burst"))

    def save(self) -> None:
        os.makedirs(os.path.dirname(self.path) or ".", exist_ok=True)
        tmp = self.path + ".tmp"
        with open(tmp, "w", encoding="utf-8") as fh:
            json.dump({"version": self.version, "published": self.published,
                       "interval": self.interval,
                       "last_publish": self.last_publish,
                       "burst": self.burst}, fh, indent=2)
        os.replace(tmp, self.path)  # atomic: a Ctrl-C never truncates it


# ----------------------------------------------------------------------
# Publishing
# ----------------------------------------------------------------------

def log(msg: str) -> None:
    print(f"[{dt.datetime.now().strftime('%H:%M:%S')}] {msg}", flush=True)


def sleep_until(deadline: dt.datetime, reason: str) -> None:
    """Sleep to `deadline`, printing an occasional countdown.

    Chunked rather than one long `time.sleep` so Ctrl-C is responsive and
    an hours-long wait shows signs of life.
    """
    total = (deadline - now_utc()).total_seconds()
    if total <= 0:
        return
    log(f"{reason}: waiting {human_duration(total)} "
        f"(until {deadline.astimezone().strftime('%Y-%m-%d %H:%M:%S %Z')})")
    next_report = time.monotonic() + 300
    while True:
        remaining = (deadline - now_utc()).total_seconds()
        if remaining <= 0:
            return
        time.sleep(min(5.0, remaining))
        if time.monotonic() >= next_report and remaining > 60:
            log(f"    still waiting — {human_duration(remaining)} to go")
            next_report = time.monotonic() + 300


def run_cargo_publish(root: str, name: str, dry_run: bool,
                      extra: list[str]) -> tuple[int, str]:
    """Run cargo publish for one crate, teeing its output. Returns (rc, output)."""
    cmd = ["cargo", "publish", "-p", name]
    if dry_run:
        cmd.append("--dry-run")
    cmd.extend(extra)
    log(f"$ {' '.join(cmd)}")
    proc = subprocess.Popen(cmd, cwd=root, stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT, text=True,
                            bufsize=1)
    chunks: list[str] = []
    assert proc.stdout is not None
    for line in proc.stdout:
        chunks.append(line)
        sys.stdout.write("    " + line)
        sys.stdout.flush()
    proc.wait()
    return proc.returncode, "".join(chunks)


@dataclass
class Options:
    root: str
    dry_run: bool
    plan: bool
    limit: int | None
    min_interval: float | None
    max_interval: float
    max_wait: float
    retry_margin: float
    index_timeout: float
    skip_index_check: bool
    keep_going: bool
    extra_cargo: list[str]


def publish_all(order: list[str], versions: dict[str, str],
                state: State, opt: Options) -> int:
    def pace() -> float | None:
        """Seconds to leave between publishes: the learned pace, floored
        by --min-interval.

        --min-interval is a seed for *this run* and deliberately stays
        out of `state`, so a one-off "I know it's an hour" does not
        become the state file's permanent opinion of the registry.
        """
        known = [v for v in (state.interval, opt.min_interval) if v]
        return max(known) if known else None

    # --plan and --dry-run change nothing on the registry, so they leave
    # the state file alone too.
    read_only = opt.plan or opt.dry_run

    accepted_this_run = 0
    done_now: list[str] = []  # confirmed on the registry, this run's view
    failures: list[str] = []
    total = len(order)

    for idx, name in enumerate(order, 1):
        version = versions.get(name)
        if version is None:
            log(f"({idx}/{total}) {name}: SKIP — not a workspace member "
                f"(cargo metadata does not know it)")
            failures.append(name)
            continue

        head = f"({idx}/{total}) {name} {version}"

        if name in state.published:
            log(f"{head}: already published in a previous run — skipping")
            done_now.append(name)
            continue

        if not opt.skip_index_check:
            known = fetch_index_versions(name)
            if known is not None and version in known:
                log(f"{head}: already on crates.io — skipping")
                done_now.append(name)
                if not read_only:
                    state.published.append(name)
                    state.save()
                continue

        if opt.plan:
            log(f"{head}: would publish")
            continue

        if opt.limit is not None and accepted_this_run >= opt.limit:
            log(f"{head}: --limit {opt.limit} reached — stopping here")
            break

        # --- Proactive pacing -------------------------------------------
        # Once the server has taught us its refill period, wait it out
        # instead of offering an upload that is certain to be refused.
        # Set when the registry actually accepted an upload, as opposed to
        # telling us this version was already there — a rejected duplicate
        # spends no rate-limit token, so it must not restart the pacing
        # clock and cost us an idle hour.
        consumed_token = False

        while True:
            interval = pace()
            if (interval and state.last_publish is not None
                    and not opt.dry_run):
                due = dt.datetime.fromtimestamp(
                    state.last_publish + interval, dt.timezone.utc)
                if due > now_utc():
                    sleep_until(due, f"{name}: pacing to the registry's "
                                     f"{human_duration(interval)} refill")

            log(f"{head}: publishing")
            rc, out = run_cargo_publish(opt.root, name, opt.dry_run,
                                        opt.extra_cargo)
            # Read the registry's reply, not the build output before it.
            err = registry_error_text(out)

            if rc == 0:
                consumed_token = True
                break

            if is_already_uploaded(err):
                # The pre-flight index check can see a stale CDN 404; the
                # registry is the authority and it says this is done.
                log(f"{head}: already uploaded (registry) — treating as done")
                rc = 0
                break

            if is_rate_limited(err):
                retry_at = parse_retry_at(err)
                if retry_at is None:
                    # Throttled but no parseable instant: fall back to the
                    # learned pace, else a conservative hour.
                    fallback = pace() or 3600.0
                    retry_at = now_utc() + dt.timedelta(seconds=fallback)
                    log(f"{head}: rate-limited, no retry instant in the "
                        f"message — backing off {human_duration(fallback)}")
                retry_at += dt.timedelta(seconds=opt.retry_margin)

                # Learn the refill period: with the bucket empty, the gap
                # from the last accepted publish to the server's "try
                # again after" IS one refill.
                if state.last_publish is not None:
                    learned = retry_at.timestamp() - state.last_publish
                    if 0 < learned <= opt.max_interval:
                        if state.interval is None or learned > state.interval:
                            state.interval = learned
                            log(f"    learned registry pace: "
                                f"{human_duration(learned)} between publishes")
                if state.burst is None:
                    # Uploads this run only: a crate skipped because the
                    # index already had it spent no rate-limit token.
                    state.burst = accepted_this_run
                    log(f"    registry accepted {state.burst} publish(es) "
                        f"this run before throttling")
                state.save()

                wait = (retry_at - now_utc()).total_seconds()
                if wait > opt.max_wait:
                    log(f"{head}: registry asks for {human_duration(wait)}, "
                        f"over --max-wait {human_duration(opt.max_wait)} — "
                        f"stopping. Re-run to resume.")
                    return 1
                sleep_until(retry_at, f"{name}: registry rate limit")
                continue  # retry the same crate

            # Anything else is a real failure: a build error, a bad
            # manifest, a missing token, a dirty tree.
            log(f"{head}: FAILED (exit {rc})")
            failures.append(name)
            if not opt.keep_going:
                log("stopping (pass --keep-going to continue past failures)")
                state.save()
                return 1
            break

        if rc != 0:
            continue

        if opt.dry_run:
            accepted_this_run += 1
            log(f"{head}: dry-run OK")
            continue

        state.published.append(name)
        done_now.append(name)
        if consumed_token:
            state.last_publish = time.time()
            accepted_this_run += 1
        state.save()
        log(f"{head}: published")

        # The next crate may depend on this one, and cargo resolves that
        # from the registry.
        if not opt.skip_index_check and idx < total:
            if wait_for_index(name, version, opt.index_timeout):
                log(f"{head}: visible in the index")
            else:
                log(f"{head}: warning — not visible in the index after "
                    f"{human_duration(opt.index_timeout)}; "
                    f"a dependent crate may fail to resolve it")

    if not read_only:
        state.save()

    # Counted over the crates this run actually looked at, so --only /
    # --start-at cannot report more done than there were to do.
    remaining = [n for n in order if n not in done_now and n not in failures]
    log("")
    if opt.dry_run:
        log(f"done: {accepted_this_run}/{total} dry-run OK, "
            f"{len(done_now)} already on crates.io"
            + (f", {len(failures)} failed" if failures else ""))
    else:
        log(f"done: {len(done_now)}/{total} published"
            + (f", {len(failures)} failed" if failures else "")
            + (f", {len(remaining)} remaining" if remaining else ""))
    if failures:
        log(f"failed: {', '.join(failures)}")
    if remaining and not opt.plan and not opt.dry_run:
        log(f"remaining: {', '.join(remaining)}")
        log("re-run this script to continue where it stopped")
    return 1 if failures else 0


# ----------------------------------------------------------------------
# Self-test (pure parsers only — no network, no cargo)
# ----------------------------------------------------------------------

def self_test() -> int:
    failures = 0

    def check(label: str, got, want) -> None:
        nonlocal failures
        if got != want:
            print(f"FAIL {label}: got {got!r}, want {want!r}")
            failures += 1

    check("index_path 4+", index_path("teksilo-core"), "te/ks/teksilo-core")
    check("index_path 3", index_path("abc"), "3/a/abc")
    check("index_path 2", index_path("ab"), "2/ab")
    check("index_path 1", index_path("a"), "1/a")
    check("index_path case", index_path("Teksilo"), "te/ks/teksilo")

    utc = dt.timezone.utc
    check("ts offset", parse_timestamp("2026-07-23T15:04:05+0000"),
          dt.datetime(2026, 7, 23, 15, 4, 5, tzinfo=utc))
    check("ts colon offset", parse_timestamp("2026-07-23T15:04:05+00:00"),
          dt.datetime(2026, 7, 23, 15, 4, 5, tzinfo=utc))
    check("ts zulu", parse_timestamp("2026-07-23T15:04:05Z"),
          dt.datetime(2026, 7, 23, 15, 4, 5, tzinfo=utc))
    check("ts space UTC", parse_timestamp("2026-07-23 15:04:05 UTC"),
          dt.datetime(2026, 7, 23, 15, 4, 5, tzinfo=utc))
    check("ts naive is UTC", parse_timestamp("2026-07-23T15:04:05"),
          dt.datetime(2026, 7, 23, 15, 4, 5, tzinfo=utc))
    check("ts fractional", parse_timestamp("2026-07-23T15:04:05.123456+0000"),
          dt.datetime(2026, 7, 23, 15, 4, 5, 123456, tzinfo=utc))
    check("ts garbage", parse_timestamp("not a date"), None)

    msg_new = ("error: failed to publish to registry at https://crates.io\n"
               "Caused by:\n  the remote server responded with an error "
               "(status 429 Too Many Requests): You have published too many "
               "new crates in a short period of time. Please try again after "
               "2026-07-23T15:04:05+0000 or email help@crates.io to have your "
               "limit increased.")
    check("rate limit detected", is_rate_limited(msg_new), True)
    check("rate limit instant", parse_retry_at(msg_new),
          dt.datetime(2026, 7, 23, 15, 4, 5, tzinfo=utc))
    check("rate limit not already-uploaded", is_already_uploaded(msg_new), False)

    msg_existing = ("You have published too many versions of this crate in a "
                    "short period of time. Please try again after "
                    "2026-07-23 15:04:05 UTC or email help@crates.io")
    check("versions phrasing detected", is_rate_limited(msg_existing), True)
    check("versions phrasing instant", parse_retry_at(msg_existing),
          dt.datetime(2026, 7, 23, 15, 4, 5, tzinfo=utc))

    ref = dt.datetime(2026, 1, 1, tzinfo=utc)
    msg_http_date = (
        "the remote server responded with an error (status 429 Too Many "
        "Requests): You have published too many new crates in a short period "
        "of time. Please try again after Fri, 04 Dec 2026 08:26:59 GMT and "
        "see https://crates.io/docs/rate-limits for more details.")
    check("http-date instant", parse_retry_at(msg_http_date),
          dt.datetime(2026, 12, 4, 8, 26, 59, tzinfo=utc))
    check("http-date is rate limited", is_rate_limited(msg_http_date), True)
    check("proxy 429 is rate limited", is_rate_limited(
        "Caused by:\n  failed to get a 200 OK response, got 429\n  headers:"), True)
    check("exit status 429 is not", is_rate_limited(
        "linker exited with exit status 429"), False)
    check("retry-after header", parse_retry_at("Retry-After: 90", ref),
          ref + dt.timedelta(seconds=90))
    check("try again in", parse_retry_at("please try again in 5 minutes", ref),
          ref + dt.timedelta(minutes=5))

    dup = ("error: failed to publish to registry at https://crates.io\n"
           "Caused by:\n  the remote server responded with an error: "
           "crate version `0.6.2` is already uploaded")
    check("already uploaded", is_already_uploaded(dup), True)
    check("already uploaded is not a rate limit", is_rate_limited(dup), False)

    check("already uploaded, scoped",
          is_already_uploaded(registry_error_text(dup)), True)

    build_err = "error[E0432]: unresolved import `foo::bar`"
    check("build error is not a rate limit", is_rate_limited(build_err), False)
    check("build error is not already-uploaded",
          is_already_uploaded(build_err), False)

    # Failures that merely contain the words. Reading either as a
    # registry verdict is the expensive kind of wrong: one records an
    # unpublished crate as done, the other sleeps and retries forever.
    pkg_err = ("   Packaging teksilo-core v0.8.0\n"
               "error: failed to package: destination "
               "`target/package/teksilo-core-0.8.0` already exists\n")
    check("packaging 'already exists' is not an upload",
          is_already_uploaded(registry_error_text(pkg_err)), False)
    check("os 'File already exists' is not an upload",
          is_already_uploaded("could not create directory: File already "
                              "exists (os error 17)"), False)
    check("linker 'exit status 429' is not a rate limit",
          is_rate_limited("error: linking with `cc` failed: exit status 429"),
          False)
    check("'429 tests' is not a rate limit",
          is_rate_limited("error: test failed, 429 tests"), False)

    # Scoping: the registry's reply is the tail, and only the tail.
    noisy = ("error: file already exists\n"
             "error[E0432]: unresolved import `foo::bar`\n" + msg_new)
    check("scope keeps the registry reply",
          is_rate_limited(registry_error_text(noisy)), True)
    check("scope drops the build noise",
          is_already_uploaded(registry_error_text(noisy)), False)
    check("scope keeps the retry instant, not a stray timestamp",
          parse_retry_at(registry_error_text(
              "built at 2020-01-01T00:00:00Z\n" + msg_new)),
          dt.datetime(2026, 7, 23, 15, 4, 5, tzinfo=utc))
    check("scope falls back to the tail",
          is_rate_limited(registry_error_text("please try again in 5 minutes")),
          False)

    head = "a" * 40
    check("no tag: allowed", tag_blocks_publish("1.2.3", None, head), None)
    check("tag on head: allowed", tag_blocks_publish("1.2.3", head, head), None)
    check("tag elsewhere: refused",
          tag_blocks_publish("1.2.3", "b" * 40, head) is not None, True)

    check("duration hours", human_duration(3725), "1h02m")
    check("duration minutes", human_duration(125), "2m05s")
    check("duration seconds", human_duration(9), "9s")

    print("self-test: " + ("OK" if not failures else f"{failures} failure(s)"))
    return 1 if failures else 0


# ----------------------------------------------------------------------

def main() -> int:
    ap = argparse.ArgumentParser(
        description=__doc__,
        formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--root", default=None,
                    help="workspace root (default: parent of this script's dir)")
    ap.add_argument("--plan", action="store_true",
                    help="list what would be published (queries the index, "
                         "never runs cargo publish)")
    ap.add_argument("--dry-run", action="store_true",
                    help="pass --dry-run to cargo publish. Only meaningful "
                         "for crates whose dependencies are already on "
                         "crates.io — verification resolves from the registry")
    ap.add_argument("--yes", "-y", action="store_true",
                    help="skip the confirmation prompt")
    ap.add_argument("--limit", type=int, default=None,
                    help="stop after N successful publishes this run — or N "
                         "successful dry-runs under --dry-run (e.g. --limit "
                         "10 to spend the burst and come back later)")
    ap.add_argument("--start-at", metavar="CRATE",
                    help="skip everything before CRATE in the release order")
    ap.add_argument("--only", metavar="LIST",
                    help="comma-separated crates to publish (still in "
                         "release order)")
    ap.add_argument("--min-interval", type=float, default=None, metavar="SECS",
                    help="seed the pace between publishes when you already "
                         "know the registry's refill period (e.g. 3600). "
                         "This run only — never stored in the state file")
    ap.add_argument("--max-interval", type=float, default=6 * 3600,
                    metavar="SECS",
                    help="reject a learned pace longer than this "
                         "(default: 6h — guards against a bogus timestamp)")
    ap.add_argument("--max-wait", type=float, default=24 * 3600, metavar="SECS",
                    help="stop instead of sleeping longer than this for one "
                         "rate limit (default: 24h)")
    ap.add_argument("--retry-margin", type=float, default=15.0, metavar="SECS",
                    help="extra seconds added to the server's retry instant, "
                         "for clock skew (default: 15)")
    ap.add_argument("--index-timeout", type=float, default=300.0,
                    metavar="SECS",
                    help="how long to wait for a published version to appear "
                         "in the sparse index (default: 300)")
    ap.add_argument("--skip-index-check", action="store_true",
                    help="do not query the sparse index at all (offline / "
                         "rely purely on the state file)")
    ap.add_argument("--keep-going", action="store_true",
                    help="continue after a non-rate-limit failure")
    ap.add_argument("--state", default=None, metavar="PATH",
                    help="state file (default: "
                         "<root>/target/publish-crates-state.json)")
    ap.add_argument("--cargo-arg", action="append", default=[], metavar="ARG",
                    help="extra argument for cargo publish (repeatable), "
                         "e.g. --cargo-arg=--no-verify")
    ap.add_argument("--self-test", action="store_true",
                    help="run the parser unit checks and exit")
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    if args.root:
        root = os.path.abspath(args.root)
    else:
        root = os.path.abspath(os.path.join(os.path.dirname(__file__),
                                            os.pardir))

    order = release_order(root)
    versions = crate_versions(root)

    if args.only:
        wanted = {n.strip() for n in args.only.split(",") if n.strip()}
        unknown = wanted - set(order)
        if unknown:
            raise SystemExit("error: not publishable crates in this "
                             f"workspace: {', '.join(sorted(unknown))}")
        order = [n for n in order if n in wanted]
    if args.start_at:
        if args.start_at not in order:
            raise SystemExit(f"error: --start-at {args.start_at} is not in "
                             "the release order")
        order = order[order.index(args.start_at):]

    # Shared-version workspace (release.toml sets `shared-version = true`),
    # so any member's version keys the state file; prefer the umbrella.
    ws_version = versions.get("teksilo") or versions.get(order[0], "")
    state_path = args.state or os.path.join(root, "target",
                                            "publish-crates-state.json")
    state = State.load(state_path, ws_version)

    opt = Options(root=root, dry_run=args.dry_run, plan=args.plan,
                  limit=args.limit, min_interval=args.min_interval,
                  max_interval=args.max_interval, max_wait=args.max_wait,
                  retry_margin=args.retry_margin,
                  index_timeout=args.index_timeout,
                  skip_index_check=args.skip_index_check,
                  keep_going=args.keep_going, extra_cargo=args.cargo_arg)

    log(f"workspace: {root}")
    log(f"crates: {len(order)} in release order, version {ws_version}")
    if state.published:
        log(f"state: {len(state.published)} already published "
            f"(from {state_path})")
    if state.interval:
        log(f"state: learned registry pace {human_duration(state.interval)}")

    head = git_commit(root, "HEAD")
    blocked = head and tag_blocks_publish(
        ws_version, git_commit(root, f"refs/tags/v{ws_version}"), head)
    if blocked:
        if not args.plan:
            raise SystemExit(f"error: {blocked}")
        log(f"warning: {blocked}")

    if not (args.plan or args.dry_run):
        if not (os.environ.get("CARGO_REGISTRY_TOKEN")
                or os.path.exists(os.path.expanduser(
                    "~/.cargo/credentials.toml"))
                or os.path.exists(os.path.expanduser("~/.cargo/credentials"))):
            log("warning: no CARGO_REGISTRY_TOKEN and no ~/.cargo/credentials"
                " — run `cargo login` first")
        if not args.yes:
            pending = [n for n in order if n not in state.published]
            print(f"\nAbout to publish {len(pending)} crate(s) at version "
                  f"{ws_version} to crates.io.")
            print("Publishing is PERMANENT — a version can be yanked but "
                  "never replaced or deleted.")
            try:
                reply = input("Type 'publish' to continue: ").strip()
            except (EOFError, KeyboardInterrupt):
                print()
                return 130
            if reply != "publish":
                print("aborted")
                return 130

    try:
        return publish_all(order, versions, state, opt)
    except KeyboardInterrupt:
        print()
        state.save()
        log("interrupted — state saved; re-run this script to resume")
        return 130


if __name__ == "__main__":
    raise SystemExit(main())
