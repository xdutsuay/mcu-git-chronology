# Timeline and date rules

- Sort canonical history by `event_date`, subject to explicit `parent_events` dependencies.
- Keep `event_date`, audience-facing release date, and dataset `recorded_at` separate.
- Use ISO 8601 UTC timestamps for event times. When canon only gives a year or broad period, mark the timestamp approximate in `certainty` instead of implying precision.
- Preserve uncertainty and cite the film or series that supports the event.
- Generated author dates should follow `event_date`; generated committer dates should be deterministic and documented by the generator.
