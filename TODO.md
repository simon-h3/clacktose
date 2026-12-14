

---

## Next

- [ ] Verify installation, terminal resizing and history on Linux.
- [ ] Verify installation, terminal resizing and history on Windows.

## Distribution

Start with a downloadable `.deb` on GitHub Releases. Users can install the
file with `sudo apt install ./clacktose_0.1.0-1_amd64.deb` on amd64.
A signed APT repository would let users get updates through `apt upgrade`.

### First Debian build

- [ ] Choose a public maintainer address for the Debian package.
- [ ] Collect the licence notices for the dependencies in each binary.
- [ ] Build on Debian for amd64 and arm64 with Rust and `dpkg-dev` installed.
- [ ] Check the package contents and dependencies with `dpkg-deb --info`
      and `dpkg-deb --contents`.
- [ ] Test installation, a full typing session and removal on Debian and Ubuntu.
- [ ] Attach the tested packages and SHA256 checksums to a GitHub release.

Set `DEBFULLNAME` and `DEBEMAIL` to the public maintainer details.
Run these commands on each target architecture from the repository root.

```sh
cargo install cargo-deb --locked
cargo deb --locked --maintainer "${DEBFULLNAME:?} <${DEBEMAIL:?}>"
```

Find the package in `target/debian/`. See the [cargo-deb guide](https://github.com/kornelski/cargo-deb#readme).

### Arch Linux

- [ ] Write a `PKGBUILD` for the first tagged release and verify its checksum.
- [ ] Test the local package on Arch with `yay -Bi .` from the package directory.
- [ ] Generate `.SRCINFO` with `makepkg --printsrcinfo > .SRCINFO`.
- [ ] Submit both files to the [AUR](https://wiki.archlinux.org/title/AUR_submission_guidelines).
- [ ] Check that `yay -S clacktose` installs the expected version.

### Later

- [ ] Test a [signed APT repository](https://wiki.debian.org/DebianRepository/UseThirdParty)
      for `apt install clacktose` and upgrades.

## Completed

- [x] Choose 0BSD for Clacktose and include the licence in the source package.
- [x] Check the Cargo archive and install it on Apple Silicon.
- [x] Add `clacktose --version` to check the installed build.
- [x] Underline the next character, including spaces.
- [x] Move the typing test to Ratatui.
- [x] End each test after the first three lines and score by elapsed time.
- [x] Add a spinning ASCII Brie and a still version with `--lactose-free`.
- [x] Show missed letters on a Swiss cheese keyboard after each test.
- [x] Award six speed ranks from Babybel to Mature Cheddar.
- [x] Save scores locally and mark personal bests in history.
- [x] Verify the release build and a full timed test on macOS.
