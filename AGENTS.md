# Repository Guidelines

## Project Structure & Module Organization

This workspace currently contains no application source, tests, assets, or build configuration. Establish the project layout as implementation begins, and update this guide alongside it. A suggested layout is `src/` for application code, `tests/` for automated tests, and `assets/` for static resources. Group modules by responsibility and keep related code together.

## Build, Test, and Development Commands

No build, test, or local development commands are configured yet. When introducing a toolchain, document its prerequisites and exact install, run, build, and test commands in `README.md`. Prefer repository-defined scripts or targets so contributors and CI use the same commands. Do not assume commands such as `npm test` apply until the corresponding configuration exists.

## Coding Style & Naming Conventions

Follow the idiomatic conventions of the language selected for the project. Configure a formatter and linter when adding the first implementation, and commit their configuration. Use consistent indentation within each file, descriptive names, and small modules with clear responsibilities. Avoid unrelated formatting changes in functional patches.

## Testing Guidelines

No testing framework or coverage threshold is currently defined. Add an appropriate framework with the first testable feature. Use descriptive test names that identify the behavior and expected result; follow the chosen framework’s discovery conventions. Include regression tests for bug fixes and document how to run the suite.

## Commit & Pull Request Guidelines

Git history is unavailable in this workspace, so existing commit conventions cannot be verified. Until a convention is established, use short, imperative subjects such as `Add playback controls`. Keep commits focused. Pull requests should describe the change, explain its purpose, link relevant issues, and report validation performed. Include screenshots for visual changes and disclose any checks that could not be run.

## Security & Configuration

Never commit credentials or private configuration. Document required environment variables using examples with placeholder values, and exclude local secrets and generated artifacts from version control.
