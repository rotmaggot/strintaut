# Contributing to Strintaut

Thank you for your interest in contributing to Strintaut! This document provides guidelines for contributing to the project.

## Git Branching & Commit Guide

### Branching Strategy

| Branch              | Purpose                                                        |
|---------------------|----------------------------------------------------------------|
| `main`              | Stable, tested production version (tuner releases)             |
| `develop`           | Integration branch for tested feature branches                 |
| `feature/<name>`    | One branch per feature (e.g., `feature/yin-algorithm`)         |
| `fix/<name>`        | Bug fixes (e.g., `fix/crash-on-mic-denied`)                    |
| `experiment/<name>` | Prototypes and research (e.g., `experiment/mpm-vs-yin`)        |
| `release/<ver>`     | Release preparation (e.g., `release/0.2.0`)                    |

### Workflow

1. **Start a task**: Create an Issue in GitHub (e.g., `feat: pitch detection via YIN`).
2. **Create a branch** from `develop`:
   ```bash
   git checkout develop
   git pull
   git checkout -b feature/yin-algorithm
   ```
3. **Work and commit regularly**, following the commit convention below.
4. **Push and create a Pull Request** to `develop`:
   ```bash
   git push -u origin feature/yin-algorithm
   ```
5. **Self-review**: Check the diff in Zed (`Ctrl+Shift+G`) before merging.
6. **Merge to `main`** only after full testing on Android/iOS/Linux.

### Commit Message Convention

**Format**: `<type>: <short description in lowercase>`

| Type       | Description                                      | Example                                            |
|------------|--------------------------------------------------|----------------------------------------------------|
| `feat`     | A new feature                                    | `feat: add YIN pitch detection in Rust`            |
| `fix`      | A bug fix                                        | `fix: handle mic permission denied on Android`     |
| `refactor` | Code changes that do not affect functionality    | `refactor: extract audio buffer processing`        |
| `docs`     | Documentation changes                            | `docs: add build instructions for Linux mobile`    |
| `style`    | Formatting only, no code logic change            | `style: format rust/src/api.rs with rustfmt`       |
| `test`     | Adding or updating tests                         | `test: add unit tests for YIN algorithm`           |
| `chore`    | Maintenance: config, gitignore, dependencies     | `chore: update flutter_rust_bridge to 2.13.0`      |
| `perf`     | Performance improvements                         | `perf: optimize FFT in pitch detection`            |
| `merge`    | Branch merges                                    | `merge: feature/yin-algorithm into develop`        |

### Commit Message Rules

- Use **imperative mood**: "add", not "added".
- Keep it short (**50–72 characters**).
- Use an optional second line for details (after a blank line).

### Example Workflow

```bash
git checkout develop
git pull
git checkout -b feature/yin-algorithm

# Work on code...
git add rust/src/api.rs
git commit -m "feat: implement YIN pitch detection algorithm"

git push -u origin feature/yin-algorithm
# Open PR on GitHub → merge to develop
```

## License

Strintaut is licensed under the **GNU Affero General Public License v3.0 (AGPL-3.0)**.

This means:
- ✅ You can freely use, modify, and distribute the software
- ✅ You can create forks and derivative works
- ✅ All forks and modifications must use the same AGPL-3.0 license
- ✅ Source code must be made available to users, even for SaaS/network use
- ✅ Commercial use is permitted (but the modified code must remain open source)

See the [LICENSE](./LICENSE) file for the full license text.

By contributing to Strintaut, you agree that your contributions will be licensed under the same AGPL-3.0 license.

## Getting Started

### Prerequisites

- Flutter SDK (stable channel)
- Rust toolchain (via rustup)
- For Android: Android Studio + NDK
- For iOS: Xcode (macOS only)
- For Linux: GTK3 development libraries

### Setup

```bash
# Clone the repository
git clone https://github.com/rotmaggot/strintaut.git
cd strintaut

# Install Flutter dependencies
flutter pub get

# Install Rust dependencies
cd rust
cargo build
cd ..

# Generate Flutter-Rust bridge code
flutter_rust_bridge_codegen generate

# Run on Linux (or android/ios device)
flutter run -d linux
```

## Code Style

- **Dart/Flutter**: Follow [Effective Dart](https://dart.dev/guides/language/effective-dart)
- **Rust**: Follow [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- Format code before committing:
  ```bash
  flutter format .
  cd rust && cargo fmt && cd ..
  ```

## Reporting Issues

- Use GitHub Issues for bug reports and feature requests
- Include steps to reproduce, expected behavior, and actual behavior
- Specify platform (Android/iOS/Linux) and version

## Questions?

Feel free to open an issue or discussion on GitHub.

Thank you for contributing to Strintaut! 🎸
