# Security policy

Report suspected vulnerabilities privately to [iletisim@korayoner.dev](mailto:iletisim@korayoner.dev). Include the CLI
version, platform, and a minimal reproduction with synthetic values.

The comparison runs offline and accepts bounded JSON inputs. Exported
snapshots can contain raw values, including secrets. Store them in a
restricted directory and avoid uploading them as CI artifacts.

Reports show public field names, unmasked values, and whether masked fields
changed. Built-in masking is based on field names. Use `--redact-path` for any
other sensitive fields, including credential-shaped strings under generic
names. Mask an entire object if its keys themselves are sensitive. Treat
reports as sensitive until the redaction coverage has been reviewed.

Use a stable workspace with ordinary permissions. Path checks do not isolate
concurrent filesystem changes. HTTPS URLs in config values are treated as
data. HTML reports escape displayed content and load without JavaScript or
network resources.
