===============================
Tcslog-tools User Documentation
===============================

.. contents:: Table of Contents
   :depth: 2
   :local:

Introduction
============
``tcslog-tools`` is two command-line programs that read Tcslog logs, the
telemetry a vehicle stores on board while it is out of contact:

``tcslog-dump``
    Walks a whole log -- a directory of segment files sharing a prefix
    and a suffix -- and prints the records it recovers, with the losses
    it found.
``tcslog-dumphdr``
    Prints one segment file's header. It reads the bytes it is handed
    and never the file's name, so it also serves a file that has been
    renamed or copied out of its log.

Both only read. A log written from Rust, C, C++ or Python is the same on
disk, so they read any Tcslog log, whatever its writer was written in.
This release is built with the ``tcslog`` library 0.7, which reads
stored formats 1.0 and 1.1; a log written by a release of the library
before 0.5.0, in format 0.1, is refused.

The log format, the record formats and the recovery rules the tools
report on belong to the library, and are described in the `Tcslog
manual <https://vomlehn.github.io/tcslog/docs/manual.html>`__.

Installing
==========
Choose one way. Both tools need nothing else installed to run: the
library is built into them.

From the packages
-----------------
The packages are for x86-64, and install on Ubuntu 22.04 or later,
Debian 12 or later, RHEL 9 or later and a current Fedora.

1. Download the package for your system from the latest release,
   https://github.com/vomlehn/tcslog-tools/releases: for 0.3.1, ::

      curl -LO https://github.com/vomlehn/tcslog-tools/releases/download/v0.3.1/tcslog-tools_0.3.1-1_amd64.deb
      curl -LO https://github.com/vomlehn/tcslog-tools/releases/download/v0.3.1/tcslog-tools-0.3.1-1.x86_64.rpm

   The ``.deb`` is for Debian and Ubuntu, the ``.rpm`` for Fedora and
   RHEL.

2. Install it. The ``./`` matters: without it, ``apt`` looks for a
   package of that name in its archive::

      sudo apt install ./tcslog-tools_0.3.1-1_amd64.deb
      sudo dnf install ./tcslog-tools-0.3.1-1.x86_64.rpm

3. Log out and in again, or run ``. /etc/profile.d/tcslog-tools.sh``, so
   that ``/opt/tcs/bin`` is on your ``PATH``.

4. Check it::

      tcslog-dump --version

   It prints ``tcslog-tools 0.3.1``. Releases after 0.3.1 print the
   tool's own name instead: ``tcslog-dump`` and the version.

To remove it: ``sudo apt remove tcslog-tools`` or ``sudo dnf remove
tcslog-tools``.

With cargo
----------
With Rust 1.75 or later::

   cargo install --locked tcslog-tools

This puts both tools in ``~/.cargo/bin``. ``--locked`` builds with the
dependency versions the crate was tested with, which support Rust 1.75;
without it, Cargo before 1.84 picks the newest versions of every
dependency, some of which need a newer Rust.

Where the package puts things
-----------------------------
Both tools go in ``/opt/tcs/bin``, under ``/opt/tcs``, the tree the TCS
packages share (FHS 3.0's ``/opt/<package>``). This manual, the README,
the licences and the changelog go in ``/opt/tcs/share/doc/tcslog-tools``.
``/etc/profile.d/tcslog-tools.sh`` adds ``/opt/tcs/bin`` to a login
shell's ``PATH`` unless it is there already.

``sudo``, cron and other minimal environments don't read
``/etc/profile.d``, so they don't find the tools. To make them available
everywhere, link them into ``/usr/local/bin``, which is on every one of
those paths, ``sudo``'s ``secure_path`` included::

   sudo /opt/tcs/sbin/tcslog-tools-links            # link them
   sudo /opt/tcs/sbin/tcslog-tools-links --remove   # undo it

``--dir`` names another directory, such as ``/opt/bin``. It links only
this package's programs, so it never touches another TCS package's; it
leaves anything already in the way alone, says so, and exits 1 once it
has linked the rest. Installing the package makes no links; removing it
removes them, from ``/usr/local/bin`` and ``/opt/bin``.

Checking the installation
-------------------------
The package installs a check of both tools, which anyone can run once
it is installed, with no ``sudo``, network or display::

   /opt/tcs/libexec/check/tcslog-tools

It has ``tcslog-dump`` read a small log of three files that the check
holds, and ``tcslog-dumphdr`` read a segment header and refuse a file
that is not one, in a temporary directory it removes. Each check prints
a line, ``ok: <program> <what>`` or ``FAIL: <program> <what>: <why>``
followed by the program's last lines of output; a summary ends it. It
exits 0 if every check passed, 1 if any failed, and 2 if a tool is
missing. A failure usually means the package was damaged: install it
again.

Getting Started
===============
This makes a small log and reads it with both tools. Making the log uses
the Python package of the ``tcslog`` library, which its own ``tcslog``
package installs (see the `Tcslog manual
<https://vomlehn.github.io/tcslog/docs/manual.html>`__); with a log of
your own, start at step 3.

1. Save this as ``make-log.py``. It writes ten text records, with
   segment files small enough that the ten fill three of them:

   .. code-block:: python

      import os

      import tcslog


      class Keep(tcslog.WriteCallbacks):
          """Keeps every filled segment file in the log."""


      os.makedirs("demo-log", exist_ok=True)
      with tcslog.LogWrite("demo-log", "tlm-", ".seg",
                           tcslog.segment_file_header_len() + 128,
                           tcslog.Format.VARIABLE_TS_RC, Keep()) as log:
          for i in range(1, 11):
              log.write_str(f"temp={20 + i}C")
      print("wrote 10 records in demo-log")

2. Run it::

      python3 make-log.py

   It prints ``wrote 10 records in demo-log``, and ``demo-log`` holds
   three segment files, named by their prefix, an ID and their suffix::

      $ ls demo-log
      tlm-18ef-d2c8-f387-ec7c.seg
      tlm-18ef-d2c8-f388-ea80.seg
      tlm-18ef-d2c8-f389-84cf.seg

   The IDs, and the times below, will be yours.

3. Read the log, naming its directory, prefix and suffix::

      tcslog-dump demo-log tlm- .seg

   It prints one line for each record: the payload, in hexadecimal, then
   its length, when it was written and its record count::

      74 65 6d 70 3d 32 31 43 (8 bytes, ts=2026-12-10T07:08:56.865218731Z, rc=1)
      74 65 6d 70 3d 32 32 43 (8 bytes, ts=2026-12-10T07:08:56.865228698Z, rc=2)
      ...

4. These payloads are text, so show them as text::

      tcslog-dump demo-log tlm- .seg --text

   ::

      temp=21C (8 bytes, ts=2026-12-10T07:08:56.865218731Z, rc=1)
      temp=22C (8 bytes, ts=2026-12-10T07:08:56.865228698Z, rc=2)
      ...

5. Add ``--verbose`` to see each segment file's header before its
   records, and totals at the end. A segment ID is the time its file
   was started: the file's name gives it in hexadecimal, and the header
   as a date and time::

      tcslog-dump demo-log tlm- .seg --text --verbose

   ::

      === segment file: tlm-18ef-d2c8-f387-ec7c.seg ===
          segment_id: 2026-12-10T07:08:56.865180796Z
          session_id: 2026-12-10T07:08:56.865180796Z
          max_size:   181
          remaining:  0
          format:     VariableTsRc
          sequence:   0
          temp=21C (8 bytes, ts=2026-12-10T07:08:56.865218731Z, rc=1)
          ...
      read 10 record(s) across 3 file(s)

6. Look at one file's header on its own::

      tcslog-dumphdr demo-log/tlm-18ef-d2c8-f387-ec7c.seg

   ::

      segment_id=2026-12-10T07:08:56.865180796Z, session_id=2026-12-10T07:08:56.865180796Z, max_size=181, remaining=0, format=VariableTsRc, sequence=0

If a step goes wrong, see `Troubleshooting`_.

tcslog-dump
===========

Synopsis
--------
::

   tcslog-dump [OPTIONS] <dir> <prefix> <suffix>

Description
-----------
Reads the log whose segment files are in ``<dir>``, named
``<prefix><id><suffix>``, in the order they were written, and prints
each record it recovers. Without options it prints one line per record
and nothing else, which is what to pipe into something else::

   <payload> (<n> bytes, ts=<time written>, rc=<record count>)

A payload prints as hexadecimal: two lower-case digits a byte, separated
by one space. That rendering assumes nothing: telemetry is bytes, and
most of it -- a fixed-format record of counters and flags -- says nothing
shown as characters. ``--text`` shows it as text instead.

Options
-------
``-v``, ``--verbose``
    Also print a block for every segment file the read passed through, a
    notice wherever telemetry was lost or a record did not fit, a marker
    at each session boundary, and totals at the end.

``-t``, ``--text``
    Display payloads as ASCII. A printable character prints as itself,
    and everything else as an escape: ``\n``, ``\r``, ``\t``, ``\\`` or
    ``\xNN``. So no byte of telemetry can move the cursor, start an
    escape sequence that swallows what follows, or break one record
    across two lines, and the escape says which byte was there.

``--rec-size <bytes>``
    The largest payload read without truncation, at least 1; 65536
    (64 KiB) unless given, the size tcslog's own record iterator reads
    into. A record with a longer payload prints cut short and marked,
    and ``--verbose`` says how many of its bytes were captured. The data
    header is read separately and does not count.

``-h``, ``--help``
    Print the options on standard output and exit 0, so that the help can
    be piped.

``-V``, ``--version``
    Print the version, as ``tcslog-dump 0.3.1``, the same way. 0.3.1
    itself prints ``tcslog-tools 0.3.1``.

Exit status
-----------
0
    The log was read to its end. Losses it found are reported, not
    failures.
1
    The log couldn't be read: no such directory, no file named with
    that prefix and suffix, no such file that is a segment file, or a
    read failed. A message on standard error, starting
    ``tcslog-dump:`` and the directory, says which. (0.3.1 and earlier
    exit 0 when no file is a segment file, having printed nothing.)
2
    The command line was wrong. The complaint and the help go to
    standard error, leaving standard output carrying nothing but what
    was asked for.

Examples
--------
::

   tcslog-dump /var/telemetry tlm- .seg                  # every record
   tcslog-dump /var/telemetry tlm- .seg --text --verbose # with headers
   tcslog-dump /var/telemetry tlm- .seg --rec-size 1024  # cut at 1 KiB

tcslog-dumphdr
==============

Synopsis
--------
::

   tcslog-dumphdr <file>
   tcslog-dumphdr < <file>

Description
-----------
Prints one segment file's header on a single line: its segment ID and
session ID, as the times they were made, its size, the bytes it had left
unwritten, its record format and its sequence number in the session. It
reads the file named on its command line, or standard input when none is
named, and never consults the file's name: that is what makes it useful
for a file that has been renamed or copied out of its log, the case in
which the name can't be trusted. It reads only the header, so the
standard-input form works on a pipe whose writer is still running.

Options
-------
``-h``, ``--help``
    Print the usage on standard output and exit 0.

``-V``, ``--version``
    Print the version, as ``tcslog-dumphdr 0.3.1``, and exit 0. 0.3.1
    itself prints ``tcslog-tools 0.3.1``.

Exit status
-----------
0
    The header was printed.
1
    The file couldn't be read, or doesn't start with a segment file
    header. A message on standard error says which.
2
    The command line was wrong.

Examples
--------
::

   tcslog-dumphdr /var/telemetry/tlm-18d9-eafc-543b-c443.seg
   tcslog-dumphdr < /var/telemetry/tlm-18d9-eafc-543b-c443.seg

Troubleshooting
===============
Each entry starts with what you see.

``Unable to locate package tcslog-tools_0.3.1-1_amd64.deb``
    ``apt`` was given the file's name without a path. Give the path:
    ``sudo apt install ./tcslog-tools_0.3.1-1_amd64.deb``.

``tcslog-dump: command not found``
    The shell was started before the package was installed, so
    ``/opt/tcs/bin`` isn't on its ``PATH``: log out and in again, or run
    ``. /etc/profile.d/tcslog-tools.sh``. Under ``sudo`` or cron, link the
    tools as `Where the package puts things`_ says. Installed with cargo,
    ``~/.cargo/bin`` must be on ``PATH``.

``tcslog-dump: <dir>: not a directory; ...``
    There is no directory of that name. Check the first argument. (0.3.1
    says only ``Error: InvalidPathname``.)

``tcslog-dump: <dir>: no file is named <prefix>XXXX...<suffix>; ...``
    The directory holds no file named with that prefix and suffix. Check
    the second and third arguments against the files' names: in
    ``tlm-18ef-d2c8-f387-ec7c.seg`` the prefix is ``tlm-`` and the
    suffix ``.seg``, each with its punctuation. (0.3.1 says only
    ``Error: NoSegmentFiles``.)

``tcslog-dump: <dir>: I/O error: Permission denied (os error 13)``
    You can't read the directory or a file in it. Run as a user who can.
    (0.3.1 says ``Error: IoError(... PermissionDenied ...)``.)

``tcslog-dump: <dir>: no file named <prefix>XXXX...<suffix> is a ...``
    Files matched the prefix and suffix, but none is a segment file of a
    log. Check that the directory is the log's, and the names its writer
    gave. (0.3.1 prints nothing and exits 0, or with ``--verbose``
    prints ``read 0 message(s) across 0 file(s)``.)

``error: the following required arguments were not provided``
    ``tcslog-dump`` takes all three of the directory, the prefix and the
    suffix, in that order.

``(payload larger than 4-byte buffer; 4 bytes captured, remainder discarded)``
    A record was longer than ``--rec-size``. Give a larger size.

``tcslog-dumphdr: <file>: not a tcslog segment file header``
    The file isn't a segment file, or is in a format this release of the
    library doesn't read: see `Introduction`_ for the formats it reads.

``ModuleNotFoundError: No module named 'tcslog'``, running ``make-log.py``
    The ``tcslog`` library's Python package isn't installed, or the shell
    was started before it was. Install the ``tcslog`` package, then log
    out and in again.

Building from the Source
========================
Build the tools yourself to work on them, or where no package serves.

Requirements
------------
- A Rust toolchain with ``clippy`` and ``rustfmt``: the newest stable,
  which ``rust-toolchain.toml`` asks rustup for and ``make check`` holds
  it to, through tcs-helpers' ``rust-current`` -- run
  ``rustup update stable`` where it says a newer one is out. The code
  itself needs 1.75 or later, which CI checks.
- ``rst2html`` (``python3-docutils``), for the manual's page, which
  ``make docs``, ``make install-files`` and the packages make.
- Python 3.11 or later, for ``make check``'s name check, and for
  installing and packaging.
- To package: ``dpkg-dev``, and ``rpm`` for the RPM.
- A checkout of tcs-helpers, the packaging scripts and make rules the TCS
  projects share, beside this one. It is used where it is, never
  installed; ``TCS_HELPERS=<path>`` names a checkout somewhere else, and
  ``make tcs-helpers`` checks that it is there and new enough.

tcslog's ``make install-tools``, run in a checkout of tcslog, installs
all but the checkout; this repository has no script of its own. The
``tcslog`` library itself comes from crates.io, so no checkout of it is
needed.

Building and testing
--------------------
::

   git clone https://github.com/vomlehn/tcs-helpers.git
   git clone https://github.com/vomlehn/tcslog-tools.git
   cd tcslog-tools
   cargo build       # both tools, into target/debug
   make test         # their tests: cargo test
   make check        # cargo check, clippy, rustfmt, and the name check
   make docs         # docs/tcslog-tools.html, from docs/tcslog-tools.rst
   make release      # test, then build optimised into target/release

Each ends without an error when all is well. ``make help`` lists every
target; plain ``make`` prints it.

Installing what you built
-------------------------
``make install`` builds both packages, as you, and then installs the one
this system takes with its own installer: the .deb with ``apt-get`` on
Debian and Ubuntu, the RPM with ``dnf``, or ``yum`` where there is no
dnf, on Fedora and Red Hat's, and with ``zypper`` on SUSE's, each of
which installs what the package depends on too. Only the installer runs
as root, under ``sudo``; ``SUDO=<command>`` names another, and nothing is
used when make runs as root::

   make install                # build the packages, install this system's
   make install DRY_RUN=1      # show what install would do; change nothing
   make uninstall              # remove the package
   make uninstall DRY_RUN=1    # show what uninstall would do

``DRY_RUN=1`` runs the installer's own mode for showing what it would do
-- ``apt-get -s``, ``dnf --assumeno``, ``zypper --dry-run`` -- without
``sudo``. Which system this is comes from the ``ID`` and ``ID_LIKE`` of
``/etc/os-release``. On a system it does not know, ``make install``
stops and says so; there, ``PACKAGE_FORMAT=deb`` or
``PACKAGE_FORMAT=rpm`` chooses the kind and ``INSTALLER=<command>`` the
installer, one of ``apt-get``, ``apt``, ``dpkg``, ``dnf``, ``yum``,
``zypper`` and ``rpm``. After ``make install``, ``sudo make links`` and
``sudo make unlinks`` run ``tcslog-tools-links``, with ``LINKDIR``
naming the directory.

``make install-files`` copies the same files into place without a
package, for development. ``PREFIX`` chooses somewhere else, ``DESTDIR``
stages the install, and ``make uninstall-files`` removes it again,
honouring the same variables; ``make install`` takes neither, and stops
if given one::

   sudo make install-files             # under /opt/tcs, nothing in /etc
   sudo make install-files HOOKS=1     # with /etc/profile.d/tcslog-tools.sh
   make install-files PREFIX=$HOME     # into $HOME/bin
   make install-files DESTDIR=/tmp/stage
   make uninstall-files PREFIX=$HOME

``HOOKS=1`` needs the default ``PREFIX``, since the file it installs names
``/opt/tcs``. ``cargo install --locked --path . --root /opt/tcs`` also
installs from a checkout, but leaves cargo's own record of what it
installed, ``.crates.toml`` and ``.crates2.json``, in that root, which is
why ``make install-files`` doesn't use it.

Under ``STRIP=1``, the default, ``install-files``, and so the packages,
strip both binaries with ``strip --strip-unneeded``, which takes about a
quarter off each; ``STRIP=0`` keeps them as cargo built them, for a
debugger.

Packages
--------
``make deb`` and ``make rpm`` build one each in ``build/packages``,
``tcslog-tools_<version>-1_<arch>.deb`` and
``tcslog-tools-<version>-1.<arch>.rpm``, and ``make packages`` builds
both, from one install into ``build/stage/tcslog-tools`` (``make
stage``), so the two hold the same files; the RPM is kept from stripping
on its own. The ``1`` is the package's release, for a package rebuilt
from the same source, which ``DEB_REVISION`` sets for both. ``make rpm``
needs ``rpmbuild``, which Debian has as ``sudo apt install rpm``; where
it is missing it says so and builds nothing, without failing, as ``make
deb`` does without ``dpkg-deb``, so that ``make packages`` builds what it
can. ``make portable-packages`` builds them in a Podman container on
Ubuntu 22.04, so that they install on systems as old as that.

The .deb also carries what Debian expects of every package, outside
``/opt/tcs`` as the hook is: ``/usr/share/doc/tcslog-tools/copyright``,
in Debian's machine-readable format, and ``changelog.Debian.gz``, both
made as the package is built, from ``LICENSE-MIT`` and the version, and
lintian's overrides, in ``/usr/share/lintian/overrides/tcslog-tools``.
The RPM says the same in its own ``License`` and ``%changelog``.

``make lint-packages`` checks the packages ``make packages`` built with
lintian and rpmlint, and the shell scripts they run or install with
shellcheck: the hook and ``tcslog-tools-links`` as the stage has them,
the .deb's ``prerm``, the packaging scripts and ``bin/make-releases``.
It skips, in a line, any of the three that is not installed, and fails
on any finding that is not overridden. What is overridden is intended,
and says why: for lintian in
``packaging/deb/tcslog-tools/lintian-overrides``, which the .deb
carries, and for rpmlint in ``packaging/rpm/rpmlint.toml``, which is not
shipped.

Releasing
---------
``make publish-release`` builds the packages and publishes them as a
GitHub release, with ``gh``; ``bin/make-releases``, with ``gh`` too,
gives each tag already pushed its GitHub release and notes. ``cargo
publish`` substitutes the registry version for the ``tcslog``
dependency, so a release doesn't depend on how checkouts are laid out.

Used by tcslog's tests
----------------------
The ``tcslog`` repository's error-recovery suite drives both tools, and
its ``bin/tcslog-tool`` is what finds them: it expects
``../tcslog-tools`` beside that repository, and ``TCSLOG_TOOLS`` points
it somewhere else. From a checkout of ``tcslog``, without installing::

   cargo run --example sample -- /tmp/demo demo- .seg --verbose
   ./bin/tcslog-tool tcslog-dump /tmp/demo demo- .seg --verbose

See Also
========
`Tcslog manual <https://vomlehn.github.io/tcslog/docs/manual.html>`__
    Tcslog is flight software that stores telemetry on board a vehicle that
    is often out of contact. The manual says how to write a log, read it
    back, and what each outcome of reading means.

`Tcslog design <https://vomlehn.github.io/tcslog/docs/design.html>`__
    The Tcslog specification: the on-disk format, the public interfaces,
    the status codes and their ABI numbers, and the behaviour the library
    is required to have.
