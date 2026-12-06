# Architecture

The CLI accepts two resolved snapshots. Apps own the interpretation of
their configuration. The adapter examples show how an application can
export its choices and classify inherited settings.

- **Input.** Read bounded local JSON, reject duplicate keys, and validate
  the snapshot before comparison.
- **Canonicalize.** Address settings by name and rules by ID. Sort rule
  precedence by priority, retaining the input order for tied rules.
- **Redact and diff.** Compare the two trees at the same logical path.
  Sensitive subtrees stop traversal. The report receives redacted
  markers and a change bit. Container rows carry only their shape.
- **Report.** Serialize the same report to versioned JSON and a standalone
  HTML page. Escape displayed content and use per-file atomic replacement.
- **Adapters.** The demonstration exporters resolve settings in-process
  from a fixed legacy or current profile. Production integrations can
  supply snapshots directly, without teaching the comparison tool how
  to run their application.

A snapshot reflects whichever effects the producer exports. A change to
application behavior that is absent from both snapshots is outside the
comparison. Keep producers versioned and run both versions on the same
input when using Config Replay during an upgrade.
