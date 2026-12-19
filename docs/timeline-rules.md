# Timeline and date rules

- Sort canonical history by `event_date`, subject to explicit `parent_events` dependencies.
- Keep `event_date`, audience-facing release date, and dataset `recorded_at` separate.
- Use ISO 8601 UTC timestamps for ordering. When canon only gives a year or broad period, include the original `event_period` and mark the normalized `event_date` approximate; the timestamp is a sorting anchor, not a claim of an exact day.
- For events sharing one known period, deterministic serialization may impose an order that the source does not establish. Treat that tie-break as a Git display convention, not a canonical sequence or causal dependency.
- Preserve uncertainty and cite the film or series that supports the event.
- Generated author dates should follow `event_date`; generated committer dates should be deterministic and documented by the generator.
