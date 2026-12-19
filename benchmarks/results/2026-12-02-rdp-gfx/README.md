# 2026-12-02 — RDP graphics pipeline vs legacy, xrdp 0.10.1 (PROTO-003)

- Method: `benchmarks/rdp-gfx/run.sh` + `engines/rdp-engine/tests/gfx_bench.rs` (see the file header there).
- Run: GitHub Actions workflow `rdp-bench`, run 46774880679, commit 844fb5d (branch `feature/rdp-tls-gfx`).
- Runner: ubuntu-24.04, 4 vCPU Intel Xeon 6975P-C, 15.3 GiB RAM, Docker 28.0.4.
- Server: Debian trixie container (`debian:trixie@sha256:3cda3ca4…`): xrdp 0.10.1-3.1+deb13u2, xorgxrdp 0.10.2-1,
  ffmpeg 7.1.5; on the same runner, loopback, through the benchmark's byte-counting relay.
- Client: `MyTerm-rdp-engine` release build, IronRDP 0.13 session / ironrdp-egfx 0.5.
- 3 rounds × {1920x1080, 3840x2160} × {gfx, legacy}, alternating which mode goes first.

Files: `results.md` (the test's own tables), `results.jsonl` (raw numbers per phase and per key press),
`xrdp-graphics.txt` (xrdp's own log lines about codecs and the graphics pipeline: GFX connections confirm caps
0x000a0701 and run "gfx rfx pro codec" = RemoteFX Progressive; legacy connections run "rfx codec" = RemoteFX
surface commands, not raw bitmaps). Analysis: `docs/performance/RDP_GFX_VS_LEGACY.md`.

An earlier run (46771716748, commit e5e566a, 2 rounds, 3 s settle) gave the same picture except that 3 of 4 GFX
connections drew one more full-desktop update a few seconds into the "idle" window; with a 5 s settle no
connection draws anything while idle.
