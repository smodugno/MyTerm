# winget

`scripts/release/winget.py` writes the three winget manifests (version, installer, defaultLocale; schema 1.6) for one
release, pointing at the GitHub release zip and its SHA-256 from `SHA256SUMS`:

```bash
python3 scripts/release/winget.py --version 0.4.0 --tag v0.4.0 --sha256 <sha256 of MyTerm-windows-x86_64-v0.4.0.zip>
```

Submit the output (`packaging/winget/out/manifests/...`) as a pull request to `microsoft/winget-pkgs` (or with
`wingetcreate submit`) after a **real, signed release** only, never for CI previews. Users then install with
`winget install smodugno.MyTerm` (command alias `MyTerm`).
