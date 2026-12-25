# mtg_data

Data representation for Magic: The Gathering game.
This was made in order to have similar data accross different other apps using mtg data.

## Updating

Most of `src/` is generated from the plain-text vocabularies in `data/`, which
are in turn fetched from Scryfall's `/catalog/*` endpoints. Refresh the lot with
every new set:

```sh
./data_fetcher.py          # data/*.txt  <- Scryfall, with data/overrides.json applied
./generate_rust_source.py  # src/*.rs    <- data/*.txt, rustfmt'd in place
cargo build
```

`data/` is fully regenerated on each run, so **do not hand-edit the `.txt`
files** -- a correction belongs in `data/overrides.json`, which is also what
`SCRYFALL_ERRORS.md` is generated from. See that report for what Scryfall gets
wrong and why each override exists.

`color.rs`, `error.rs`, `legality.rs` and `mana_cost.rs` are hand-written and
are not touched by either script.
