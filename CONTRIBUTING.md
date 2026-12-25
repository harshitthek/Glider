# Contributing to Gliscor

A useful first contribution can be a device report, a failing swipe fixture or a correction to a setup step. Read the [license](LICENSE) and [community guidelines](CODE_OF_CONDUCT.md) before contributing. Contributors retain copyright and submit their work under the Gliscor terms unless agreed otherwise in writing.

## Pick a change

1. Search [issues](https://github.com/harshitthek/Gliscor/issues) and [open pull requests](https://github.com/harshitthek/Gliscor/pulls) for overlap. Discuss hardware hooks, new permissions or changes to saved settings before spending time on a large patch.
2. Fork the repository and branch from the latest `main`. Keep one user-visible problem or feature per pull request.
3. Follow the [development guide](docs/development.md). Browser work needs Node. Native work needs a Windows Rust toolchain and the Tauri prerequisites.
4. Capture the behavior before and after the change. For a bug, add a regression case that fails without the fix. Use [the test guide](docs/testing.md) to pick the smallest useful check.

## Preserve the input contract

- Preview must never adjust hardware. A center start stays a pointer gesture until lift.
- Keep device calls off the input thread. A cancelled gesture must not restart from an old report.
- Preserve reading and migration of existing settings. Loading a file must not rewrite it.
- Use synthetic data whenever possible. Do not commit raw HID dumps, device identifiers or personal screenshots.

## Open a pull request

Explain what a user can do differently. Include commands and results, note what you could not run, and distinguish simulated input from a physical device check. For visual changes, include the smallest supported window and a normal desktop view. Update [the changelog](CHANGELOG.md) for user-visible changes.

A maintainer can use GitHub Actions to run Windows checks. Never include credentials or new secrets in a patch. Report vulnerabilities [privately](SECURITY.md).
