#!/usr/bin/env python3
"""Remember which mutants a pull request's tests have noticed, so that its next round leaves them out.

Why this file exists: each push to a pull request ran every mutant of its changed lines again. The line
width step's hold about 590, and a round took 1 h 53 min, on 32 runners, to try a few that a test had
missed and hundreds that one had noticed the round before (docs/src/design/conformance.md). mutants.yml keeps this record in a cache that only the pull request reads, and starts with none.

- `noticed.py record RECORD PART…` adds the mutants each PART's lists say were noticed, timed out or did
  not build, with a hash of the code of the file they change.
- `noticed.py keep RECORD OUT` writes to OUT the mutants of the record whose file still ships the same
  code. A mutant is named by its line and column, so a file that ships other code is tried whole again.
  A file's `mod tests` is not shipped code: a round that only adds tests there tries what was missed.
- `noticed.py test` checks this file.

It is Python and not part of xtask because the job that reads the record starts every other one, and
building xtask there would add minutes to each round.
"""
import hashlib
import json
from pathlib import Path
import re
import sys
import tempfile

# cargo-mutants' lists of the mutants that need no second try; `previously_caught.txt` is what `keep` wrote.
SETTLED = ("caught.txt", "timeout.txt", "unviable.txt", "previously_caught.txt")
# The unit tests at a file's end, which Clippy keeps last (`items_after_test_module`).
UNIT_TESTS = re.compile(r"^#\[cfg\(test\)\]\nmod tests \{.*", re.MULTILINE | re.DOTALL)


def shipped(path):
    """A hash of the code the file at `path` ships, or None when there is no such file."""
    try:
        text = Path(path).read_text(encoding="utf-8")
    except FileNotFoundError:
        return None
    return hashlib.sha256(UNIT_TESTS.sub("", text).encode()).hexdigest()


def load(record):
    """The record: for each file, the hash of its shipped code and the mutants noticed in it."""
    path = Path(record)
    return json.loads(path.read_text(encoding="utf-8")) if path.exists() else {}


def still_noticed(known):
    """The mutants of `known` whose file ships the code they were noticed in."""
    return sorted(name for file, entry in known.items() if shipped(file) == entry["code"] for name in entry["mutants"])


def record(path, parts):
    noticed = set(still_noticed(load(path)))
    for part in parts:
        for name in SETTLED:
            for listed in Path(part).rglob(name):
                noticed.update(line for line in listed.read_text(encoding="utf-8").splitlines() if line.strip())
    known = {}
    for mutant in sorted(noticed):
        file = mutant.split(":", 1)[0]
        known.setdefault(file, {"code": shipped(file), "mutants": []})["mutants"].append(mutant)
    Path(path).parent.mkdir(parents=True, exist_ok=True)
    Path(path).write_text(json.dumps(known, indent=1), encoding="utf-8")
    print(f"{len(noticed)} mutants noticed so far")


def keep(path, out):
    kept = still_noticed(load(path))
    Path(out).parent.mkdir(parents=True, exist_ok=True)
    Path(out).write_text("".join(f"{mutant}\n" for mutant in kept), encoding="utf-8")
    print(f"{len(kept)} mutants noticed in an earlier round, in code that has not changed since")


def test():
    with tempfile.TemporaryDirectory() as folder:
        folder = Path(folder)
        code, part, known, out = folder / "a.rs", folder / "part-1", folder / "r" / "record.json", folder / "k" / "kept.txt"
        tests = "#[cfg(test)]\nmod tests {\n    // one\n}\n"
        code.write_text("fn a() {}\n" + tests)
        part.mkdir()
        lists = {"caught.txt": "1:1: x", "timeout.txt": "1:2: x", "unviable.txt": "1:3: x", "missed.txt": "1:4: x"}
        for name, place in lists.items():
            (part / name).write_text(f"{code}:{place}\n")
        settled = [f"{code}:1:{column}: x" for column in (1, 2, 3)]

        def kept():
            keep(known, out)
            return out.read_text().splitlines()

        assert kept() == [], "a first round has no record"
        record(known, [part])
        assert kept() == settled, "a missed mutant is tried again"
        code.write_text("fn a() {}\n" + tests.replace("one", "two"))
        assert kept() == settled, "a new unit test is no shipped code"
        # The next round's parts list what they left out and what they noticed.
        for name in lists:
            (part / name).write_text("")
        (part / "caught.txt").write_text(f"{code}:1:4: x\n")
        record(known, [part])
        assert kept() == settled + [f"{code}:1:4: x"], "the rounds add up"
        code.write_text("fn b() {}\n" + tests)
        assert kept() == [], "other shipped code is tried whole"
        record(known, [])
        code.write_text("fn a() {}\n" + tests)
        assert kept() == [], "a record of code that has gone is dropped"
        code.unlink()
        assert kept() == []
        # Code below a `mod tests;` is shipped code.
        code.write_text("#[cfg(test)]\nmod tests;\nfn a() {}\n")
        before = shipped(code)
        code.write_text("#[cfg(test)]\nmod tests;\nfn b() {}\n")
        assert shipped(code) != before
    print("noticed.py: ok")


if __name__ == "__main__":
    match sys.argv[1:]:
        case ["record", path, *parts]:
            record(path, parts)
        case ["keep", path, out]:
            keep(path, out)
        case ["test"]:
            test()
        case _:
            sys.exit(__doc__)
