#!/usr/bin/env python3
# This python script will fetch the latest data on scryfall,
# a MTG card database with a suitable API to update the various
# files in the data/ directory.
#
# Those files are then used by generate_rust_source.py to generate the required
# enums for the game, so the usual update sequence is:
#
#     ./data_fetcher.py && ./generate_rust_source.py && cargo build
#
# This script shall be run every once in a while (with every new extension)
# to keep up with the new sets.
#
# Scryfall's catalogs are not authoritative: they are derived from Scryfall's
# own card tagging, which misses some printed values and invents others. The
# known defects live in data/overrides.json; this script applies them and
# regenerates SCRYFALL_ERRORS.md from them, so the report never drifts away
# from the data. Everything in data/ is fully regenerated on each run -- put
# corrections in overrides.json, never in the .txt files.

import json
import time
import unicodedata
from pathlib import Path

import requests

HEADERS = {"User-Agent": "Hexxed Dev Team", "Accept": "application/json"}
DATA_DIR = Path("data")
OVERRIDES = DATA_DIR / "overrides.json"
REPORT = Path("SCRYFALL_ERRORS.md")

# Scryfall asks for 50-100ms between requests. Be a good citizen.
THROTTLE = 0.1

# (destination stem, catalog endpoint). The stem drives the generated enum name,
# so data/creature_type.txt -> CreatureType in src/creature_type.rs.
CATALOGS = [
    ("ability_word", "ability-words"),
    ("artifact_type", "artifact-types"),
    ("battle_type", "battle-types"),
    ("card_type", "card-types"),
    ("creature_type", "creature-types"),
    ("enchantment_type", "enchantment-types"),
    ("flavor_word", "flavor-words"),
    ("keyword_ability", "keyword-abilities"),
    ("keyword_action", "keyword-actions"),
    ("land_type", "land-types"),
    ("planeswalker_type", "planeswalker-types"),
    ("spell_type", "spell-types"),
    ("supertype", "supertypes"),
    ("watermark", "watermarks"),
]

# Deliberately not generated as enums: the powers, toughnesses and loyalties
# catalogs hold values such as "*", "1+*", "*²", ".5", "001", "1d4+1" and
# "∞". Those are characteristic *values*, not a closed vocabulary -- they
# belong in a dedicated numeric type, and several of them cannot even be turned
# into a Rust identifier.
SKIPPED_CATALOGS = ["powers", "toughnesses", "loyalties"]

# Any card carries the full set of legality keys, so one lookup gives us every
# format Scryfall knows about. Hand-maintaining this list is how "pionner" and a
# long-dead "explorer" ended up in it.
FORMAT_PROBE = "Lightning Bolt"


def get(url, **params):
    response = requests.get(url, headers=HEADERS, params=params)
    payload = response.json()
    if payload.get("object") == "error":
        raise RuntimeError(f"{url} returned an error: {payload}")
    time.sleep(THROTTLE)
    return payload


def normalize(value):
    """Fold the typographic apostrophe to the ASCII one.

    flavor-words is the only catalog that mixes U+2019 and U+0027 (see
    overrides.json). Scryfall's own oracle_text uses U+0027, and so does every
    other catalog, so we align on that and the generated enums round-trip.
    """
    return unicodedata.normalize("NFC", value).replace("’", "'")


def fetch_catalog(endpoint):
    payload = get(f"https://api.scryfall.com/catalog/{endpoint}")
    values = payload["data"]
    if payload["total_values"] != len(values):
        raise RuntimeError(
            f"{endpoint}: expected {payload['total_values']} values, got {len(values)}"
        )

    # A catalog is supposed to be a set, but it is not always one: flavor-words
    # lists "Top of the Food Chain" twice, and total_values counts it twice too,
    # so the check above cannot catch it. Drop exact repeats, keep case variants
    # (the generator collapses those) and say what was dropped.
    deduplicated, seen = [], set()
    for value in (normalize(value) for value in values):
        if value in seen:
            print(f"    note: {endpoint}: dropped repeated value {value!r}")
            continue
        seen.add(value)
        deduplicated.append(value)
    return deduplicated


def fetch_formats():
    card = get("https://api.scryfall.com/cards/named", exact=FORMAT_PROBE)
    return list(card["legalities"].keys())


def apply_patches(stem, values, patches):
    """Apply the overrides for one catalog and return (values, added, removed).

    Both directions are checked against upstream so an override that Scryfall
    has since fixed shows up as a warning instead of silently doing nothing.
    """
    patch = patches.get(stem, {})
    present = set(values)
    added, removed = [], []

    for entry in patch.get("add", []):
        value = normalize(entry["value"])
        if value in present:
            print(f"    note: {stem}: upstream now lists {value!r}, override is obsolete")
            continue
        values.append(value)
        present.add(value)
        added.append(value)

    for entry in patch.get("remove", []):
        value = normalize(entry["value"])
        if value not in present:
            print(f"    note: {stem}: upstream no longer lists {value!r}, override is obsolete")
            continue
        values.remove(value)
        present.discard(value)
        removed.append(value)

    return values, added, removed


def write_lines(path, values):
    path.write_text("".join(f"{value}\n" for value in sorted(values)), encoding="utf-8")


def diff_against_disk(path, values):
    """Report what this run changes, so a fetch is reviewable before committing."""
    if not path.exists():
        return len(values), 0
    before = {line for line in path.read_text(encoding="utf-8").splitlines() if line}
    after = set(values)
    return len(after - before), len(before - after)


def render_report(overrides, applied):
    out = []
    w = out.append
    w("# Known errors in the Scryfall catalogs")
    w("")
    w("**Generated by `data_fetcher.py` from `data/overrides.json` -- do not edit by hand.**")
    w("")
    w("Scryfall's `/catalog/*` endpoints are not derived from the Comprehensive Rules.")
    w("They are aggregated from Scryfall's own per-card tagging, which means a value")
    w("only appears if some card was tagged with it, and a value can linger after the")
    w("card that justified it is gone. That produces four recurring failure modes:")
    w("")
    w("- printed values that are never tagged, so they are missing entirely;")
    w("- values that exist only on predefined tokens, which the type catalogs skip;")
    w("- values with no card behind them at all;")
    w("- values from a different taxonomy filed under the wrong catalog.")
    w("")
    w("Every entry below cites the card search that was used to check it, so a claim")
    w("can be re-verified -- and retired once Scryfall fixes it. `data_fetcher.py`")
    w("applies the corrections in the first section while building `data/`, and")
    w("prints a note when an override has become unnecessary.")
    w("")

    w("## Corrections applied to `data/`")
    w("")
    for stem, patch in sorted(overrides["patches"].items()):
        entries = [("missing", e) for e in patch.get("add", [])]
        entries += [("spurious", e) for e in patch.get("remove", [])]
        if not entries:
            continue
        added, removed = applied.get(stem, ([], []))
        w(f"### `{stem}`")
        w("")
        for kind, entry in entries:
            value = entry["value"]
            live = value in added or value in removed
            verb = "added here" if kind == "missing" else "dropped here"
            state = verb if live else "**no longer needed, fixed upstream**"
            w(f"- **`{value}`** -- {kind}, {state}")
            w(f"  - {entry['reason']}")
            w(f"  - *Evidence:* {entry['evidence']}")
        w("")

    w("## Reported but intentionally left alone")
    w("")
    for entry in overrides["report_only"]:
        values = ", ".join(f"`{v}`" for v in entry["values"])
        w(f"### `{entry['catalog']}` -- {entry['issue']}")
        w("")
        w(f"- **Values:** {values}")
        w(f"- {entry['reason']}")
        w(f"- *Evidence:* {entry['evidence']}")
        w(f"- *Not patched:* {entry['kept_because']}")
        w("")

    w("## Fixed upstream since the last report")
    w("")
    for entry in overrides["resolved"]:
        values = ", ".join(f"`{v}`" for v in entry["values"])
        w(f"- **`{entry['catalog']}`**: {values}")
        w(f"  - {entry['note']}")
    w("")

    w("## Catalogs not turned into enums")
    w("")
    w("`" + "`, `".join(SKIPPED_CATALOGS) + "` are fetched by neither this script nor")
    w("the generator. They are characteristic values rather than a closed vocabulary")
    w("(`*`, `1+*`, `*²`, `.5`, `001`, `1d4+1`, `∞`, `?`), several of which cannot be")
    w("turned into a Rust identifier at all. They belong in a dedicated numeric type.")
    w("")

    REPORT.write_text("\n".join(out) + "\n", encoding="utf-8")


def main():
    if not DATA_DIR.is_dir():
        raise SystemExit(f"Data directory not found: {DATA_DIR.resolve()}")
    overrides = json.loads(OVERRIDES.read_text(encoding="utf-8"))
    patches = overrides["patches"]
    applied = {}

    print(f"Fetching {len(CATALOGS) + 1} catalog(s):")
    for stem, endpoint in CATALOGS:
        path = DATA_DIR / f"{stem}.txt"
        values, added, removed = apply_patches(stem, fetch_catalog(endpoint), patches)
        applied[stem] = (added, removed)
        new, gone = diff_against_disk(path, values)
        write_lines(path, values)
        patched = f" [+{len(added)}/-{len(removed)} patched]" if added or removed else ""
        print(f"  {endpoint:<20} -> {path}  ({len(values)} values, +{new}/-{gone}){patched}")

    path = DATA_DIR / "format.txt"
    formats = fetch_formats()
    new, gone = diff_against_disk(path, formats)
    write_lines(path, formats)
    print(f"  {'legalities':<20} -> {path}  ({len(formats)} values, +{new}/-{gone})")

    unknown = set(patches) - {stem for stem, _ in CATALOGS}
    if unknown:
        raise SystemExit(f"overrides.json patches unknown catalog(s): {sorted(unknown)}")

    render_report(overrides, applied)
    print(f"Wrote {REPORT}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
