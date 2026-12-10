# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog][kac], and the project follows
[Semantic Versioning][semver].

These tools read logs; they never create one. Which stored segment file formats
a build understands is therefore the `tcslog` version it was built against, not
this one — a build reads a file whose major format version matches the
library's and whose minor version is no greater. Each entry below says which
library version it requires.

[kac]: https://keepachangelog.com/en/1.1.0/
[semver]: https://semver.org/spec/v2.0.0.html

## [Unreleased]

### Added

- `make release-set`, which `make check` runs, fails where a TCS
  deliverable this is built from is at another version than tcs-helpers'
  release set, or comes from a checkout of another project. It needs
  tcs-helpers 0.15.0.

### Changed

- `tcslog-dump --verbose` shows a segment file's segment and session IDs
  as dates and times, as `tcslog-dumphdr` does, leaving the hexadecimal
  form to the file's name above them, and counts "record(s)" rather
  than "message(s)".
- `--version` and the usage shown on a usage error name the tool,
  `tcslog-dump` or `tcslog-dumphdr`, rather than the package,
  `tcslog-tools`.

### Fixed

- `tcslog-dump` explains a log it cannot open in a message starting
  `tcslog-dump:` and the directory, saying what to change, rather than
  `Error: InvalidPathname`, `Error: NoSegmentFiles` or a raw I/O error.
- `tcslog-dump` fails, with exit status 1, when files are named as the
  log's segment files are but none is a segment file, rather than
  printing nothing and exiting 0 as though the log were empty.

## [0.3.1] - 2026-12-08

Requires `tcslog` 0.7, which split its code generator into a package of
its own, tcslog-gen, and left the library, and the stored formats it
reads, as 0.6 had them. A patch release: the tools read the same logs,
and the library target exports nothing.

### Changed

- Built against `tcslog` 0.7 rather than 0.6. The checkout beside this
  one is 0.7.0, which the old requirement, `^0.6`, refused, so the
  packages would not build.
- `tcslog` comes from crates.io, as it does for the published crate,
  rather than from a checkout beside this one, so building from a
  checkout needs no `tcslog` checkout, and CI checks none out.
- Installing and packaging use the packaging scripts the TCS projects
  share -- the package linter, the Debian file generator and the
  `tcslog-tools-links` template -- from a checkout of
  [tcs-helpers](https://github.com/vomlehn/tcs-helpers) beside this one,
  or wherever `TCS_HELPERS` says, rather than a copy of their own. `make
  tcs-helpers` checks that the checkout is there and at least 0.4.0, and
  installing and packaging do first.
- `make install` builds the packages, as whoever runs it, and installs
  the one this system takes with its usual installer, under `sudo` for
  that step alone: the .deb with `apt-get` on Debian and Ubuntu, the RPM
  with `dnf`, or `yum`, on Fedora and Red Hat's, and with `zypper` on
  SUSE's, as `/etc/os-release` says the system is. `make uninstall`
  removes the package with the same installer. `DRY_RUN=1` has the
  installer show what it would do and change nothing; `PACKAGE_FORMAT`
  and `INSTALLER` choose the kind and the installer, and `SUDO` what runs
  it. Both are tcs-helpers' `packaging.mk`'s.
- The copy of the files into `PREFIX` and `DESTDIR` that `make install`
  and `make uninstall` were is `make install-files` and `make
  uninstall-files`, as it was in every other way; `make stage`, and so
  the packages, use it. `make install` and `make uninstall` stop, naming
  `install-files`, when given `DESTDIR` or `PREFIX`.
- `make deb` without `dpkg-deb` says so and builds nothing, without
  failing, as `make rpm` does without `rpmbuild`, so that `make packages`
  builds what it can. The RPM's release is `DEB_REVISION`, as the .deb's
  revision is, rather than always 1.
- The packaging targets -- `stage`, `deb`, `rpm`, `packages`,
  `lint-packages`, `links` and `unlinks` -- are tcs-helpers'
  `packaging.mk`, which the Makefile includes, and the .deb is built by its
  `build-deb.sh`, as tcs-xtce's is. The Debian control file and `prerm`
  moved to `packaging/deb/tcslog-tools/DEBIAN`, and the conffiles are found
  under `/etc` rather than listed. The packages are unchanged but for the
  .deb's `Installed-Size`, 4 KiB smaller for no longer counting the
  `DEBIAN` directory, which is not installed.

### Fixed

- The packages take the programs from where cargo built them,
  `CARGO_TARGET_DIR` where that is set, as portable-packages sets it,
  rather than always `target/release`.

## [0.3.0] - 2026-10-30

Requires `tcslog` 0.6, whose stored format 1.1 widens a `VariableTsRc`
record count to 48 bits; it still reads format 1.0.

### Added

- `tcslog-dump --rec-size <bytes>` sets the largest payload read without
  truncation.
- `make lint-packages` checks the packages with lintian and rpmlint, and
  their shell scripts with shellcheck, and fails on any finding not
  overridden with its reason.
- The .deb carries `/usr/share/doc/tcslog-tools/copyright`, in Debian's
  machine-readable format, `changelog.Debian.gz` and lintian overrides,
  and the RPM a `%changelog` and a `Group`, all made from the version as
  the package is built.
- The .deb carries `DEBIAN/md5sums`, the MD5 of every file it installs,
  which `dpkg --verify` and debsums check an installed package against.

### Changed

- `tcslog-dump` reads a record's payload into 64 KiB by default, as
  tcslog's record iterator does, rather than 256 bytes.

## [0.2.0] - 2026-10-30

Requires `tcslog` 0.5. Built with it, the tools read logs in its stored
format, 1.0.0, and refuse those written by tcslog 0.4.3 and earlier.

### Fixed

- The crate declares Rust 1.75 but did not build on it: the lock file held
  clap 4.6, whose `clap_lex` needs edition 2024 and so Rust 1.85. Dependencies
  are now resolved to the newest versions that support 1.75, through
  `incompatible-rust-versions = "fallback"` in `.cargo/config.toml`, and the
  installation instructions say `cargo install --locked`, which is what makes
  an older Cargo use them.

### Added

- Packages: `make deb` and `make rpm` build a `tcslog-tools` .deb and RPM,
  and `make packages` both, from one install into
  `build/stage/tcslog-tools` (`make stage`), as
  `tcslog-tools_<version>-1_<arch>.deb` and
  `tcslog-tools-<version>-1.<arch>.rpm`. The binaries they ship are
  stripped unless `STRIP=0`, as are those `make install` installs. They
  install under `/opt/tcs`, with `/etc/profile.d/tcslog-tools.sh` putting
  `/opt/tcs/bin` on `PATH`.
- `make install` installs the README, licences, changelog and HTML manual
  in `share/doc/tcslog-tools`.
- `/opt/tcs/sbin/tcslog-tools-links` links both tools into
  `/usr/local/bin`, or `--dir`, for sudo, cron and other environments that
  do not read `/etc/profile.d`, and `--remove` takes the links away; `make
  links` and `make unlinks` run it after `make install`. Removing the
  package removes its links; installing it makes none.

- GitHub Actions CI running `make check` and `make test` against the sibling
  `tcslog` checkout, and `cargo test --locked` under Rust 1.75.
- The README and manual say the tools read a log whichever language wrote
  it: Rust, C/C++, or Python 3.

### Changed

- Built against `tcslog` 0.5 rather than 0.4, so the tools read logs in its
  stored format, 1.0.0, and not those of tcslog 0.4.3 and earlier.
- `make install` installs under `/opt/tcs` by default rather than `$HOME`,
  and builds with `cargo build --release --locked` and copies the
  binaries, rather than using `cargo install`, which left `.crates.toml`
  and `.crates2.json` in the prefix. `HOOKS=1` also installs the
  `/etc/profile.d` file a package does.

- The library's manual is referred to by its new name, `docs/manual.rst`.

## [0.1.8] - 2026-10-06

Requires `tcslog` 0.4.

### Changed

- The `tcslog` requirement becomes 0.4. That release adds a field to
  `Record`, the value `LogRead::iter` yields, which breaks a caller that
  constructs or exhaustively destructures one. Neither tool does either:
  both read through `LogRead::read` into a buffer of their own, and neither
  names `Record` at all. Nothing in either binary changes, and the records
  they read are the same records, the stored format being unchanged at
  0.1.0.

  The new field says whether the record handed back is a whole one or only
  its front. `tcslog-dump` already reports that distinction, because `read`
  always made it: a record cut short arrives as `ReadTruncated` carrying the
  bytes recovered, and the tool prints them marked. What 0.4.0 fixes is the
  iterator, which handed partial records over unmarked — an interface these
  tools never used.

  The requirement still has to move, because a caret requirement on 0.3 does
  not match 0.4. A build of these tools against `tcslog` 0.3 is equally
  correct and will go on working for anyone who has one; this says which
  release they are built against from here.

- The manual's prerequisites and the README name 0.4 as the library version
  these tools are built against, as 0.1.7 had them name 0.3. The
  prerequisites now account for both of the library's breaking changes
  rather than only the first, since a reader who meets either in the
  library's own documentation has reason to ask whether it reaches these
  tools. Neither does: `WriteCallbacks` is on the writing side, which is not
  compiled here, and `Record` is what the iterator yields, which neither tool
  uses.

## [0.1.7] - 2026-10-04

Requires `tcslog` 0.3.

### Changed

- The `tcslog` requirement becomes 0.3. That release turns `WriteCallbacks`
  from a structure of function pointers into a trait, which is a breaking
  change to the library's writing side -- and these tools do not write: they
  take the library with its default features off, so the `write` module is
  not even compiled here. Nothing in either binary changes, and the records
  they read are the same records, the stored format being unchanged at
  0.1.0.

  The requirement still has to move, because a caret requirement on 0.2 does
  not match 0.3. A build of these tools against `tcslog` 0.2 is equally
  correct and will go on working for anyone who has one; this says which
  release they are built against from here.
- The manual's prerequisites and the README now name the library version
  these tools are built against, and say what that version decides: which
  stored segment file formats a build understands. Neither had named it, so
  this file was the only place that said so, and it says it per release
  rather than for the build someone is about to make. The prerequisites
  also account for the `WriteCallbacks` change behind the move, since a
  reader who meets it in the library's own documentation has reason to ask
  whether it reaches these tools. It does not.

## [0.1.6] - 2026-10-04

Requires `tcslog` 0.2.

### Added

- `bin/make-releases` creates a GitHub release for each tag, with the notes
  for each taken from `docs/release-notes/<version>.md`. A tag alone is enough
  for this file's footer links, which resolve whether or not a release exists;
  the releases exist so that page carries the version's notes rather than just
  its commit. The notes are kept as files rather than extracted from here
  because a release that changed neither tool says so in its notes and nowhere
  in this file. The sibling `tcslog` repository carries the same script for
  its own tags.

### Changed

- The keyword `recovery` becomes `spacecraft`. The five are meant to be what
  these tools are and the vehicles the data comes off, and `recovery` was
  neither. Keywords are published metadata, so crates.io shows the old set
  until the next release.

## [0.1.5] - 2026-10-04

Requires `tcslog` 0.2.

### Added

- A library target carrying the README as the crate's documentation, which is
  what docs.rs renders. These are two command-line programs, so there had been
  no library to document and so no docs.rs page for the crate at all -- only
  one per binary, which is not where anyone looks first. The target exports
  nothing and no dependent has reason to link it. The README is included
  rather than copied, so the page cannot drift from what crates.io shows.
- The README points at the documentation: `docs/tcslog-tools.rst` for these
  tools at greater length, and `docs/tcslog.rst` in the `tcslog` repository
  for the log format they read and the recovery rules they report on, those
  belonging to the library rather than here.

## [0.1.4] - 2026-10-03

Requires `tcslog` 0.2.

### Changed

- `tcslog-dump` now prints a payload as hexadecimal by default: two lower-case
  digits a byte, separated by one space. It had printed each byte as the
  character of that value, which is Latin-1 rather than anything asked for, and
  which handed the terminal control bytes to act on.

  Hexadecimal is the rendering that assumes nothing. Telemetry is bytes and
  most of it is not text at all — a fixed-format record is counters and flags,
  which say nothing shown as characters — so reading a payload as text is now
  what `--text` is for, and the default shows the bytes.

  **Output changes for every caller**, not only those passing a flag. The 20
  expected-output files in the `tcslog` repository's error-recovery suite were
  regenerated; every payload line there was confirmed to decode back to exactly
  what it had shown, with no structural line changed.

## [0.1.3] - 2026-10-03

Requires `tcslog` 0.2.

### Changed

- `tcslog-dump --text` now displays payloads as ASCII rather than decoding
  them as UTF-8. A printable character prints as itself and everything else
  prints as an escape — `\n`, `\r`, `\t`, `\\`, or `\xNN`.

  UTF-8 was the wrong thing to ask for of telemetry that is not required to be
  text, and `from_utf8_lossy` answered badly in both directions: it replaced
  every byte it could not decode with one replacement character, losing which
  byte had been there, while passing control bytes straight through to the
  terminal — where an escape byte can start a sequence that swallows what
  follows and a newline breaks one record across two lines. An escape says
  which byte it was and disturbs nothing.

  Rendering without the flag is unchanged: each payload byte prints as the
  character of that value. The error-recovery suite exercises only that path
  and is unaffected.

### Added

- Unit tests for both renderings, covering the ends of the printable range,
  the escaped control bytes, bytes above the ASCII range, and a backslash in
  the payload — which has to be escaped too, or `\x41` in a payload would read
  as the escape for `A`.

## [0.1.2] - 2026-10-03

Requires `tcslog` 0.2.

### Fixed

- `--help` and `--version` now write to standard output and exit 0 in both
  tools. They had gone through the same arm as a usage error, writing to
  standard error and exiting 2, so `tcslog-dump --help | less` showed nothing
  and a script checking the status saw a failure. A usage error still exits 2,
  and now puts both the complaint and the help on standard error rather than
  splitting them across the two streams, which leaves standard output carrying
  nothing but what was asked for.

### Added

- A test that the options each tool offers and the options the documentation
  lists are the same set, in both directions, run by `make test`. Every option
  is described in three places — the `clap` help string, `README.md`, and
  `docs/tcslog-tools.rst` — and the `--text` drift fixed in 0.1.1 is what three
  copies produce. The *set* is what a test can hold: the help string is
  deliberately terse and the manual deliberately is not, so requiring them to
  match word for word would make one of them worse. An option added without
  being documented, or documented after being removed, now fails the build; a
  description that is merely wrong still does not, and only reading the code
  catches that.

## [0.1.1] - 2026-10-03

Requires `tcslog` 0.2.

### Fixed

- `tcslog-dump --help` described `--text` as choosing between hex bytes and
  text, with the default on the wrong half. There is no hex output in the tool:
  both paths print text, differing only in whether the payload is decoded as
  UTF-8 or each byte printed as the character of that value. The help string
  now says that, matching what `README.md` and `docs/tcslog-tools.rst` already
  said correctly. Behaviour is unchanged.

## [0.1.0] - 2026-10-03

First release of `tcslog-tools`, two command-line tools for looking at a
[tcslog](https://crates.io/crates/tcslog) log — written on board a vehicle that
cannot send its telemetry home as it is produced, and usually read somewhere
else entirely, after the segment files have been downlinked a piece at a time.

Requires `tcslog` 0.2.

```sh
cargo install tcslog-tools
```

### Added

- `tcslog-dump` reads a whole log and prints it, naming the directory, the
  segment file name prefix, and the suffix. `--text` decodes payloads as UTF-8,
  with invalid sequences replaced; without it each byte is printed as the
  character of that value. `--verbose` adds segment headers, session boundaries
  and a closing summary to the records themselves.
- Losses are printed rather than passed over. Where segment files are missing or
  damaged, the dump says how many went missing and where, and a record cut
  short is shown as a partial, marked so it cannot be read as a whole one.
  Running out of files is the only thing that ends the dump.
- `tcslog-dumphdr` prints one segment file's header — its identifiers, size,
  format and position in its session — and never consults the file's name, so
  it works on a file renamed or copied out of its log's directory. It reads the
  file named on the command line, or standard input when none is given, and
  reads only the header rather than the data section behind it.
- Installation from a registry, with `cargo install tcslog-tools`, or from a
  checkout with `make install`. `PREFIX` chooses somewhere other than your home
  directory and `DESTDIR` stages the install for packaging; `make uninstall`
  removes both binaries, honouring the same two variables.

### Notes

- Neither tool needs `TIMER_RESOLUTION`. That value is required only to create
  segment files, and neither of these creates one, so both take the library
  with its `write` feature off — which is why they are a crate of their own
  rather than part of the library's workspace, and why someone who only wants
  to read a log need not build the writing side to do it.
- The `tcslog` repository's error-recovery suite drives both tools; its
  `bin/tcslog-tool` locates them, expecting `../tcslog-tools` beside that
  checkout unless `TCSLOG_TOOLS` says otherwise.
- The log format, the record formats, and the recovery rules these tools report
  on are described in the library's documentation. These tools' own
  documentation is `docs/tcslog-tools.rst`.
- Requires Rust 1.75 or later. Dual licensed under MIT OR Apache-2.0.

[Unreleased]: https://github.com/vomlehn/tcslog-tools/compare/v0.3.1...HEAD
[0.3.1]: https://github.com/vomlehn/tcslog-tools/releases/tag/v0.3.1
[0.3.0]: https://github.com/vomlehn/tcslog-tools/releases/tag/v0.3.0
[0.2.0]: https://github.com/vomlehn/tcslog-tools/releases/tag/v0.2.0
[0.1.8]: https://github.com/vomlehn/tcslog-tools/releases/tag/v0.1.8
[0.1.7]: https://github.com/vomlehn/tcslog-tools/releases/tag/v0.1.7
[0.1.6]: https://github.com/vomlehn/tcslog-tools/releases/tag/v0.1.6
[0.1.5]: https://github.com/vomlehn/tcslog-tools/releases/tag/v0.1.5
[0.1.4]: https://github.com/vomlehn/tcslog-tools/releases/tag/v0.1.4
[0.1.3]: https://github.com/vomlehn/tcslog-tools/releases/tag/v0.1.3
[0.1.2]: https://github.com/vomlehn/tcslog-tools/releases/tag/v0.1.2
[0.1.1]: https://github.com/vomlehn/tcslog-tools/releases/tag/v0.1.1
[0.1.0]: https://github.com/vomlehn/tcslog-tools/releases/tag/v0.1.0
