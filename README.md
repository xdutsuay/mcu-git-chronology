# MCU Git Chronology

**Every universe has a history. Every timeline has a branch. Every paradox has a commit.**

MCU Git Chronology is an open, data-first experiment for exploring Marvel Cinematic Universe chronology and the multiverse with ordinary Git. In-universe events become commits, alternate realities become branches, and character or artifact state lives in tracked files you can inspect with `git log`, `git diff`, and `git blame`.

The project is for developers, Git learners, and MCU fans curious about how timelines can be modeled as version history. Its event data is kept separate from the Rattle implementation so the chronology can support other tools later.

> Unofficial fan-made educational project. Not affiliated with, endorsed by, or sponsored by Marvel, Disney, or Anthropic. Marvel and MCU names belong to their respective owners. Rattle is an experimental language from Anthropic; this project is not an Anthropic project.

## Explore the model

```sh
git log --oneline --graph --all       # follow chronological events and timeline branches
git branch --all                      # list represented timelines
git diff main..nexus/loki-2012 -- characters/
git blame artifacts/tesseract.json    # trace an artifact's recorded state
git tag --list                        # inspect story milestones
git reflog                            # inspect local reference movements
```

The dataset currently covers 58 major story anchors from *Captain America: The First Avenger* through the reported 2028 MCU crossover period, including the Loki escape divergence and separate-universe stories. The [story-order guide](docs/story-order.md) explains how to follow those anchors. This is a model for learning, not a claim to encode every MCU event or settle disputed chronology.

## Data model

[`timeline.json`](timeline.json) is the canonical event dataset. Each event distinguishes:

- `event_date`: when an event occurs in the fictional chronology;
- `release_date`: when the audience saw the source film or series;
- `recorded_at`: when the dataset entry was authored.

Branches represent divergent histories or universes, not individual character arcs. Character and artifact state is tracked in JSON files so normal Git history commands remain useful. See [the Git-to-MCU mapping](docs/git-mcu-mapping.md), [timeline rules](docs/timeline-rules.md), and [multiverse rules](docs/multiverse-rules.md).

## Rattle implementation status

The planned generator and validator are being written in Anthropic's Rattle, with the event dataset independent of that code. Rattle is currently a research preview; its documented compiler target is x86-64 Linux. The source tree includes a Rattle-compatible Rust-dialect core, but the generator is not yet a complete, locally verified executable. See [Rattle setup notes](docs/rattle.md) before trying to build it.

## Contribute

Corrections and additions should identify the source title and explain chronology assumptions. Keep uncertain dates explicit and avoid inventing canon. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Project files

- [`timeline.schema.json`](timeline.schema.json) describes the event format.
- [`docs/story-order.md`](docs/story-order.md) summarizes the current in-universe order.
- [`watch-order.json`](watch-order.json) records the reported 69-title Disney+ Complete Timeline viewing order.
- [`docs/chronology-sources.md`](docs/chronology-sources.md) explains sources and date handling.
- [`characters/`](characters/) and [`artifacts/`](artifacts/) contain the latest state snapshots represented by the event data.
- [`rattle/src/lib.rs`](rattle/src/lib.rs) starts the Rattle implementation.
