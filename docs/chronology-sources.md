# Chronology sources and method

This project distinguishes three orders:

1. **Story chronology**: when the events occur in-universe.
2. **Viewing order**: a suggested sequence for watching titles, which can put out-of-time or multiverse stories where their context is easiest to follow.
3. **Release order**: when films and series were released.

They are not interchangeable. Disney+'s public article is specifically a release-order movie guide. The separate [`watch-order.json`](../watch-order.json) captures the current Disney+ Complete Timeline title order as reported by The Direct, checked December 20, 2026; it is a viewing sequence, not evidence for an exact event date. For broad in-universe periods, this dataset uses *Marvel Studios: The Marvel Cinematic Universe: An Official Timeline*, created in collaboration with Marvel Studios, as summarized by Digital Spy. Later entries use the current GamesRadar chronology as a secondary cross-check where the official book does not cover them. Exact dates are retained only where sources establish them; otherwise `event_period` preserves the source's year or season and `event_date` is a clearly approximate ordering anchor.

## References

- [Marvel Studios: The Marvel Cinematic Universe: An Official Timeline — Penguin Random House](https://www.penguinrandomhouse.com/books/723583/marvel-studios-the-marvel-cinematic-universe-an-official-timeline-by-anthony-breznican/) — publisher description identifies it as created in close collaboration with Marvel Studios.
- [Digital Spy: Marvel confirms official MCU timeline from Phase 1 to Phase 4](https://www.digitalspy.com/movies/a45640277/marvel-timeline-mcu/) — reports the timeline book's broad periods for the first four phases.
- [GamesRadar+: Marvel timeline, movies and TV shows in chronological order](https://www.gamesradar.com/mcu-timeline-marvel-movies-tv-shows/) — updated chronology for later releases, including its own explicitly estimated placements.
- [The Direct: Disney+ timeline order after VisionQuest](https://thedirect.com/article/disney-plus-mcu-timeline-visionquest-season-1) — reports the Complete Timeline's current title order; this project's watch-order file preserves that sequence without treating it as a scene-level chronology.
- [Disney+: How to watch Marvel movies in order](https://www.disneyplus.com/explore/articles/marvel-movies-in-order) — official release-order reference; not used as proof of in-universe dates.

## Scope and caveats

The dataset currently prioritizes the main MCU/Sacred Timeline and major crossover events. A title spanning multiple years can have a main-story anchor while a post-credit scene or flashback occurs elsewhere; use separate events when that distinction matters. Alternate universes and TVA/out-of-time stories are kept on their own branches or records instead of being forced into Earth-616's dated sequence. This is a sourced fan model, not an official Marvel chronology.
