# Changelog

## 0.1.0

- Compare versioned effective configuration snapshots with default provenance
  and ordered or independent rules.
- Classify unchanged values, default shifts, rule divergences, and changes
  to redacted fields. Produce deterministic JSON and standalone HTML reports.
- Support built-in secret field names and custom JSON Pointer redaction.
- Provide configurable CI failure gates and synthetic adapter fixtures.
- Verify the real CloakDB policy exporter and the replay gate with two local
  builds and a controlled change to the risk threshold.
