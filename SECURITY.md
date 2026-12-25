# Reporting a vulnerability

[Report privately on GitHub](https://github.com/harshitthek/Gliscor/security/advisories/new). Please keep exploit details, sensitive logs and personal information out of public issues.

Include the release or commit, Windows version, steps to reproduce, observed impact and any workaround you have confirmed. A small synthetic input example is usually more useful than a full capture. Remove usernames, device serial numbers, credentials and unrelated desktop content.

Examples worth reporting privately include a way to make an untrusted page invoke a Windows control, tamper with startup registration or expose input data. For ordinary recognition errors, see [Support](SUPPORT.md).

## Versions and fixes

Reports about the latest published release or `main` are welcome. Say which one you tested. The maintainer will assess affected versions and coordinate disclosure through the private report. There is no guaranteed response time or backport schedule.

## Download checks

Use the [official releases](https://github.com/harshitthek/Gliscor/releases) or the project's own [Windows workflow](https://github.com/harshitthek/Gliscor/actions/workflows/windows.yml). Builds are unsigned. A matching checksum can detect a different file. It does not establish who signed or built it. See [installation and verification](docs/installation.md).
