# MCU story order in this dataset

This is an in-universe reading order for the project's current event anchors. The year and season are more reliable than the normalized month/day in `timeline.json`; those ISO timestamps are sorting anchors when the cited source gives only a broad period. For the full title-level viewing sequence currently reported for Disney+, see [`watch-order.json`](../watch-order.json). A viewing list can place multiverse and out-of-time stories for context, so it is not a scene-by-scene chronology. See [chronology sources and method](chronology-sources.md) for how sources are weighed.

| Story period | Main Earth-616 sequence | Release order can differ |
| --- | --- | --- |
| 1943 | Steve Rogers receives the serum (*Captain America: The First Avenger*) | Film released 2011 |
| Summer 1995 | Carol Danvers returns to Earth (*Captain Marvel*) | Film released 2019 |
| Spring 2008 | Tony Stark becomes Iron Man (*Iron Man*) | Film released 2008 |
| Spring 2010 | *Iron Man 2*, *The Incredible Hulk*, and *Thor* share the broad Fury's Big Week window | Released 2010, 2008, and 2011 respectively |
| Spring 2012 | Battle of New York (*The Avengers*) | Film released 2012 |
| Autumn and December 2013 | *Thor: The Dark World*, then *Iron Man 3* | Both released 2013 |
| 2014 | *Captain America: The Winter Soldier*, *Guardians of the Galaxy*, then *Guardians of the Galaxy Vol. 2* | Released 2014, 2014, and 2017 |
| 2015 | *Avengers: Age of Ultron*, then *Ant-Man* | Both released 2015 |
| 2016 | *Captain America: Civil War*, *Black Widow*, *Black Panther*, *Spider-Man: Homecoming*, and the start of *Doctor Strange* | The films released between 2016 and 2021 |
| Autumn 2017 | *Thor: Ragnarok* | Film released 2017 |
| Spring 2018 | *Ant-Man and the Wasp* main story, then *Avengers: Infinity War*; the former's post-credit scene overlaps the Snap | Both released 2018 |
| 2018–Autumn 2023 | *Avengers: Endgame* spans the Snap, five-year gap, and final battle | Film released 2019 |
| Autumn 2023 | *WandaVision* follows *Endgame* | Series released 2021 |
| Spring–Summer 2024 | *Shang-Chi*, *The Falcon and the Winter Soldier*, then *Spider-Man: Far From Home* | Releases range from 2019–2021 |
| 2024, separate timeline | *Deadpool & Wolverine* opens on Earth-10005 in March before its TVA and multiverse story | Film released 2024; Disney+ places the title later in its viewing order |
| Autumn 2024 | *Eternals*' modern-day Emergence, *Spider-Man: No Way Home*, then *Doctor Strange in the Multiverse of Madness* | *Eternals* also contains ancient history; this is title-level order |
| Winter 2024 | *Hawkeye* | Series released 2021 |
| 2025 | *Moon Knight*, *Black Panther: Wakanda Forever*, *Echo*, *She-Hulk*, *Ms. Marvel*, *Thor: Love and Thunder*, *Ironheart*, *Werewolf by Night*, and the Guardians Holiday Special | Release order differs from story order; many dates are approximate |
| 2026 | *Quantumania*, *Guardians Vol. 3*, *Secret Invasion*, *The Marvels*, *Agatha All Along*, and *Daredevil: Born Again* season 1 | Some placements vary by source; see `event_period` and `certainty` |
| 2027 | *Captain America: Brave New World*, *Thunderbolts\**, *Wonder Man*, *Daredevil: Born Again* season 2, and *The Punisher: One Last Kill* | Series may span multiple years; these are main-story anchors |
| 2028 | *Spider-Man: Brand New Day*, *VisionQuest*, and the Earth-616 thread of *Avengers: Doomsday* | Crossover spans multiple universes; exact event sequencing remains approximate |

This sequence follows broad periods attributed to Marvel Studios' official timeline book and later source cross-checks. When multiple projects occupy the same broad period, their display order is a viewing convention; it does not claim exact day-by-day or causal order.

## Loki's branch

During the 2012 time-travel sequence in *Avengers: Endgame*, Loki escapes with the Tesseract. That creates the `nexus/loki-2012` branch represented in the data. The Loki series then follows a variant in TVA/out-of-time contexts, so it should not be appended to Earth-616 as if it happened in ordinary calendar order. The branch is useful for showing how an alternate history starts; it is not a claim that the Loki show takes place in 2012.

## Other universe branches

*The Fantastic Four: First Steps* takes place on Earth-828 in the 1960s, a separate universe rather than an early chapter of Earth-616. The project uses a separate `universe/earth-828` branch. *Deadpool & Wolverine* begins on Earth-10005 in 2024 before the TVA brings its characters into a wider multiverse story; it is stored under `universe/earth-10005`. Their position in a watch list does not change their in-universe dates.

## What this order leaves out

The current event data is a growing set of anchors, not a complete scene-by-scene chronology. The separate title-level watch list is the Disney+ order reported by [The Direct](https://thedirect.com/article/disney-plus-mcu-timeline-visionquest-season-1); it ends at *VisionQuest* and does not yet place *Avengers: Doomsday*. Stories with flashbacks, future scenes, post-credit scenes, and multiple universes need separate event records when those moments affect the modeled history. Conflicting or inferred placements should stay marked as such.
