# GUI + Web editor

## Build

Run `devtools/scripts/build_gui_editor.sh` for a release build, or `devtools/scripts/build_gui_editor.sh --debug` for a debug build.
Any other argument fails.
The script runs from any directory, needs docker, and writes the binary to `gui_editor/target/release/gui_editor`.
The build, check, and release scripts and the supply-chain policy files are in `devtools/scripts`; see the Scripts section of [devtools/README.md](../devtools/README.md).

# TODO all this shit looks like something that belongs in a dev doc, why the fuck would the user of this app need to know all these shit details.

- Pinned toolchain: the build runs in the tool image, built from the Rust image pinned by version and digest; see [Tool image](#tool-image).
  - `RUST_IMAGE` overrides the base image only in the form `<image>:<tag>@sha256:<digest>`.
- Locked dependencies: `cargo build --locked` uses the committed `Cargo.lock`.
- Shellcheck gate: `build_gui_editor.sh` stops before the supply-chain checks when a committed script fails the gate; see [Shellcheck gate](#shellcheck-gate).
- Supply-chain checks: `cargo audit` and `cargo deny` fail on any unignored finding.
  - Both checks run before `cargo build`, so a flagged dependency never runs its build script.
  - Both checks fetch a clean advisory database into the container `/tmp` on every run; see [Tool image](#tool-image).
- Advisory exceptions: record each exception in three mirrored lists.
  - Add `{ id = "RUSTSEC-...", reason = "..." }` to `ignore` in `devtools/scripts/deny.toml` and in `devtools/scripts/deny-gui_editor.toml`.
  - Copy the same ID to `ignore` in `devtools/scripts/.cargo/audit.toml`, with the reason as a comment above it.
  - `check_advisory_ignores.sh` fails the build when the lists differ.
- Container user: the build output and test files that a container command writes are owned by you.
  - Rootless docker runs as container root, which rootless docker maps to your user.
- Rootful docker: never used, because access to a rootful engine is root access to the host.
  - Every build and container script checks for the `name=rootless` entry in `docker info` before starting a container.
  - The scripts stop with an error when docker is rootful or when `docker info` fails.
  - See GEDT-AR-00061 in [REQUIREMENTS.md](docs/REQUIREMENTS.md).
- Agents: Claude Code agents run container commands only with rootless docker.
  - The rule and the engine check are in `.claude/CLAUDE.md`, section Container engine.
- Registry cache: `.cargo-home/` holds the crate cache and is not committed.
- Writable paths: the container writes only to `target/` and `.cargo-home/`, and mounts the rest of `gui_editor` and `devtools/scripts` read-only.
  - A build script or proc macro cannot change `build_gui_editor.sh`, `tool_image.sh`, or a policy file, which run or apply on the host later.
  - `build_gui_editor.sh` stops when `target` or `.cargo-home` is a symlink, because the engine would mount the symlink target writable.
- System headers: none needed, because the windowing libraries are loaded at run time.

## Tool image

Every cargo step of `build_gui_editor.sh` and `tool_image.sh run` runs in one local tool image, defined by `devtools/scripts/Containerfile`.
The tool image is a build and check environment, not a dev shell, and the GUI does not run in a container.

- Content: the official `docker.io/library/rust` image, pinned by version tag and digest, plus five tools.
  - `cargo-audit` 0.23.0 and `cargo-deny` 0.22.0, installed with `cargo install --locked --version`.
  - `clippy` and `rustfmt`, added with `rustup component add`, at the version of the pinned toolchain.
  - `shellcheck`, installed with `apt-get install` from the signature-checked Debian trixie archive of the base, at the version that the release provides, with no version pin.
- Tag: `localhost/gui_editor-tools:<hash>`, so a changed Containerfile or another base builds a new image.
  - `<hash>` is the sha256 over the Containerfile bytes, one NUL byte, and the checked base reference without a trailing newline.
  - The image is built locally when the tag is missing, and is never pushed to a registry.
- Content check before each use: the build stops when a check fails.
  - The digest in the `org.opencontainers.image.base.name` label must match the pinned base digest.
  - `cargo-audit --version`, `cargo-deny --version`, `cargo fmt --version`, and `cargo clippy --version` must report the pinned versions, without network.
  - `build_gui_editor.sh` runs `cargo-audit` and `cargo-deny` by the checked absolute paths in `/usr/local/cargo/bin`, so no cargo `[alias]` replaces them.
  - `/usr/bin/shellcheck --version` must succeed, and the gate runs `shellcheck` by that absolute path.
- Base override: `RUST_IMAGE` with another pinned reference gets its own tag, so the first build with the override builds a new image.
  - An image whose label does not match the configured base digest still fails the label check.
  - Remove such an image with `docker image rm <tag>`, as the error message shows, and run the build again.
- Planted overrides: `build_gui_editor.sh` and `tool_image.sh run` stop when a mounted directory holds a file that would replace or weaken the checked tools.
  - In `.cargo-home/`: `bin`, `config`, `config.toml`, or `audit.toml`.
  - In the working directory, and for `run` also in the repository root: `.cargo/config`, `rust-toolchain`, or `rust-toolchain.toml`.
  - For `run`: a `.cargo/config.toml` in the repository root, which commits none.
  - For `run`: a `<dir>/.cargo/config.toml` that git does not track, or that is a symlink.
  - When git is missing, or the repository is not a git checkout, `run` refuses every `<dir>/.cargo/config.toml`.
  - The check also catches a symlink of one of these names, even one that dangles on the host.
  - Older versions of the build script installed `cargo-audit` and `cargo-deny` in `.cargo-home/bin`; remove the directory once.

Run the checks through `build_gui_editor.sh`.
To run another cargo command in the tool image, use `devtools/scripts/tool_image.sh run <dir> <command>`, where `<dir>` is a top-level directory of the repository.
`build_gui_editor.sh` runs only the checks and `cargo build`, so run the tests through `tool_image.sh run`.
For example, `devtools/scripts/tool_image.sh run gui_editor cargo test --locked` runs the `gui_editor` tests.

- `devtools/scripts/tool_image.sh build` builds and checks the image, and prints its reference.
- `run` mounts the whole repository read-only, `<dir>` included, so a build script, proc macro, or test changes no file of the repository.
  - `<dir>` must not be a symlink, and `gui_editor/.cargo-home` must not be a symlink.
- `run` writes only to `gui_editor/.cargo-home/`, mounted as the crate cache, to `<dir>/test-output/`, and to the container `/tmp`.
  - `/tmp/target` holds the build output, and `/tmp` is lost with the container.
  - `<dir>/test-output/` is the git-ignored test output folder of the crate, kept on the host.
  - A test writes its files to `<crate>/test-output/`, `std::env::temp_dir()`, or `CARGO_TARGET_TMPDIR`.
  - A test that writes anywhere else in its crate directory fails with `Read-only file system`.
  - `run` creates `<dir>/test-output/` owned by you, and stops when `<dir>/test-output` is a symlink or a file.
  - `run .` mounts no test output folder, because the repository root is not a crate.
- Accepted risk: `.cargo-home/registry/src` stays writable, so a command in the container can change cached crate sources that later builds compile.
  - Remove `gui_editor/.cargo-home/` to download clean crate sources.
- Advisory databases: `cargo audit` and `cargo deny` fetch a clean copy into the container `/tmp/advisory-dbs` on every run, so no earlier container can edit the database that a later check reads.
  - `build_gui_editor.sh` sets `ADVISORY_DB_DIR=/tmp/advisory-dbs` in the container, and passes `--db "$ADVISORY_DB_DIR/cargo-audit"` to `cargo-audit`.
  - Both policy files take the `cargo-deny` database path from `ADVISORY_DB_DIR`, and `cargo-deny` fails when the variable is unset.
  - To run `cargo-deny` through `run`, put `env ADVISORY_DB_DIR=/tmp/advisory-dbs` before the command.
  - To run `cargo-audit` through `run`, pass `--db /tmp/advisory-dbs/cargo-audit`.
  - Older builds left `advisory-db` and `advisory-dbs` in `.cargo-home/`, which no check reads anymore, so remove them once.
- Accepted risk: the git check trusts your `PATH` and shell functions (O-1).
  - A fake `git` earlier on `PATH`, a `command` function loaded through `BASH_ENV`, or an exported `env` function could make an untracked `<dir>/.cargo/config.toml` pass.
  - Only you, the caller, control these, and code in the container cannot change them.
- Accepted risk: a later `cargo test` on the host follows symlinks that a container planted in `<crate>/test-output/` (O-2).
  - A `cargo test` on the host already runs the dependencies of the crate natively, so the symlinks give no access that the host run lacks.
- `run` checks whether git tracks `<dir>/.cargo/config.toml` with every `GIT_*` variable, the system configuration, and your user configuration ignored.
- `CONTAINER_ENGINE` selects the docker binary, and `RUST_IMAGE` selects another pinned base, as for `build_gui_editor.sh`.

## Run

Run `gui_editor/target/release/gui_editor` from a desktop session on Fedora.
The window, titled `gui_editor`, shows an Open button and an empty component list.
Open shows the desktop file dialog and displays the chosen path.
The editor does not read the chosen file yet.

The windowing library picks the display server from the environment.

- Wayland: `WAYLAND_DISPLAY` is set, as in a GNOME Wayland session.
- X11: `WAYLAND_DISPLAY` is unset and `DISPLAY` is set, as in an X11 session.
  - To test X11 in a Wayland session, run `env -u WAYLAND_DISPLAY gui_editor/target/release/gui_editor`, which uses XWayland.
  - `xwininfo -root -tree | grep gui_editor` lists the window only when the editor runs on X11.

## Runtime dependencies on Fedora

The editor loads these libraries at run time, and Fedora Workstation installs them by default.

- Display: `libwayland-client`, `libxkbcommon`, `libX11`, `libxcb`, and `libxkbcommon-x11`.
- OpenGL: `libEGL` and `libGL` from Mesa.
- File dialog: `xdg-desktop-portal` with a desktop backend, such as `xdg-desktop-portal-gnome`, reached through `libdbus-1` on the session bus.
  - When the portal fails, rfd runs the `zenity` program found first on `PATH`, as a direct process, with no shell and no network.

The editor makes no network connections.

## Dependency policy

`cargo deny` reads one of two policy files in `devtools/scripts`, which differ only in the `gui_editor` entries.

- `deny-gui_editor.toml`: `gui_editor` only.
  - `licenses.exceptions` allows OFL-1.1 and Ubuntu-font-1.0 for the fonts in `epaint_default_fonts` only.
  - `bans.skip` lists the Linux duplicates of the eframe 0.37 windowing stack, each with a reason, until T-43 removes them.
- `deny.toml`: `sad2md`, `sad_xml_sql`, and `tui_editor`, with empty `licenses.exceptions` and `bans.skip`.
  - cargo-deny reports an exception or a skip entry that a crate does not need, so the `gui_editor` entries would fail these crates.
- `devtools/scripts/check_dependencies.sh` runs `cargo audit` and `cargo deny` with `deny.toml` for `sad2md` and `sad_xml_sql`, which have no build script that runs them (GEDT-AR-00025).
  - The checks run in the tool image on a read-only repository, refuse rootful docker, and fail on any unignored finding.
  - `CONTAINER_ENGINE` and `RUST_IMAGE` work as for `build_gui_editor.sh`.
- Both files check the `x86_64-unknown-linux-gnu` graph only.
- `tests/test_build_pipeline_config.rs` fails when the files differ outside the `gui_editor` entries, so edit both files together.

## Shellcheck gate

`build_gui_editor.sh` runs `check_shellcheck.sh` after the tool image check and before any cargo step (GEDT-AR-00055, GEDT-AR-00056).
To run the gate alone, run `devtools/scripts/check_shellcheck.sh`; `CONTAINER_ENGINE` and `RUST_IMAGE` work as for `build_gui_editor.sh`.

- Scope: every file that git tracks under `devtools/scripts`, `gui_editor`, `sad2md`, `sad_xml_sql`, and `tui_editor` with the extension `.sh` or `.bash`, or with a bash interpreter line such as `#!/usr/bin/env bash`.
  - A new script needs no list change; the gate checks it once git tracks it.
  - Files elsewhere, such as under `aws2xml` or the rest of `devtools`, stay unchecked.
- Findings: the tool image runs `shellcheck --norc` over all scripts in one run, and any finding stops the build.
  - No option changes the checks or the severity, and `--norc` keeps any `.shellcheckrc` from changing them.
  - One run lets `shellcheck` follow `source "$SCRIPTS_DIR/tool_image.sh"` without `-x`, so a sourced script must be tracked too.
  - The run mounts the repository read-only, with no network, and writes nothing to the host.
- Disable directives: a `# shellcheck disable=` directive needs a reason comment after it on the same line, such as `# shellcheck disable=SC2016 # Reason text.`.
  - A reason on the line above does not count.
  - Fix a finding where possible, and hide it only with a real reason.

## Committed languages

# TODO what is all this giberish doing here? who will read it and why? an who is the audience and what intelligence level do they need to have to actual understand this word vomit?????????
The `gui_editor` test suite fails when a file that git tracks anywhere in the repository is program code or a script in a language other than Rust or Bash (GEDT-AR-00032, GEDT-AR-00033).
The check in `tests/test_build_pipeline_config.rs` reads the file list and contents from the git index, so untracked and ignored files are out of scope.

- The interpreter line of a script must equal `#!/bin/bash`, `#!/usr/bin/bash`, or `#!/usr/bin/env bash`, with no further character before the line end (GEDT-AR-00054).
  - Any other line fails, such as `#!./bash`, `#!/opt/x/bash`, `#!/usr/bin/env /bin/bash`, `#! /bin/bash`, a trailing space, or a CRLF line end.
  - Flags, `env` options, `-S`, and assignments fail, such as `#!/bin/bash -e` or `#!/usr/bin/env -S bash`.
  - Set bash options in the script body, such as `set -euo pipefail`.
- An executable file needs one of the three interpreter lines.
- A `.sh` or `.bash` file needs one of the three interpreter lines.
- Every other file needs the `.rs` extension or a listed data or configuration format, such as TOML, YAML, XML, Markdown, Mermaid, `Containerfile`, `Dockerfile`, `.gitattributes`, `.gitmodules`, or `.editorconfig`.
- A `.mk`, `.tmpl`, or `.pp` file fails, and so does a `Makefile` without one of the three interpreter lines, because make recipes, templates, and manifests hold code or scripts.
- A submodule fails even with a committed `.gitmodules`, because the check cannot read the language of another repository.
- Code generated by the Rust toolchain, such as `wasm-bindgen` JavaScript glue, is never committed (GEDT-AR-00053).
  - The build generates the code, and `.gitignore` keeps the output out of git, so the check has no exception for generated code.
- To commit a new data or configuration format, add its extension or file name to the lists in the test, and justify the entry in review.
