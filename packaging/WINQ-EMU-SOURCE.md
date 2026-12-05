# WINQ-EMU Alpha 10 corresponding source

The runtime archive contains the binaries, DLLs, ROMs and firmware from the customized WINQ-EMU portable artifact. FARO replaces the Windows Forms launcher and batch entry point. The existing `SDL2.dll` is the MSYS2 UCRT64 `sdl2-compat` wrapper, which loads `SDL3.dll` dynamically. The runtime includes the exact SDL3 version installed during the original build.

- WINQ-EMU source commit `23ff59c8abb54403d42933a7f45389be2db3a8a0`. [Repository](https://github.com/kianfotovat/winq-emu/tree/23ff59c8abb54403d42933a7f45389be2db3a8a0)
- Successful Windows build `47547670301`, portable artifact `15944274685`. The inner artifact ZIP has SHA-256 `782c19631731fd2624a2bcce820915ed48cd85a93adc79d8ece61ddb5b479884`. [Workflow run](https://github.com/kianfotovat/winq-emu/actions/runs/47547670301)
- QEMU 11.0.0 at base commit `596dd7dd79870ff9eedc260cc7c800243da0ee16`, with the bundled SDL clipboard patch applied by the original workflow. The resulting CI commit was `f69bd6b257806536ad8c834834c472de25e75f8b`. [QEMU base](https://github.com/cmspam/winq-emu-qemu/tree/596dd7dd79870ff9eedc260cc7c800243da0ee16)
- virglrenderer commit `e80354b8f5a0dedc62374b905a181874682659cc`, built with Venus and D3D11 video decoding enabled. [virglrenderer source](https://github.com/cmspam/winq-emu-virglrenderer/tree/e80354b8f5a0dedc62374b905a181874682659cc)
- Exact MSYS2 UCRT64 sources, build recipes and patches are in the source archive. See `msys2-runtime.json` for the version, shipped files, original locations and SHA-256 for each source archive.

Download `WINQ-EMU-Alpha10-corresponding-source.zip` from the same release as the backend. The archive contains the custom launcher source and workflow, QEMU base, virglrenderer source, platform firmware sources and the exact MSYS2 source packages for the redistributed runtime DLLs. The QEMU source's `pc-bios/README` and `roms/Makefile` document ROM origins and build recipes.

To reconstruct the patched QEMU tree, unpack the QEMU base, initialize a Git checkout of its contents or check out the base commit directly, and apply `patches/qemu/0001-ui-sdl2-add-clipboard-sharing-via-qemu-vdagent.patch` from the launcher repository. Use the UCRT64 commands from that snapshot's `.github/workflows/build-windows.yml` and `.github/scripts/stage-qemu.sh` to build virglrenderer and QEMU, and stage the firmware and dependent libraries. FARO's build reuses the published binaries.

The original WINQ-EMU license summary travels with the runtime in `LICENSE.txt`. Individual component notices are in `licenses/`. FARO is a separate executable distributed under GPL-3.0-only.

FARO 0.9.3 also stages the non-Secure-Boot EDK2 code and variable store template from the same QEMU source commit. The firmware binaries at that commit were built from `edk2-stable202408`, as recorded in QEMU's `roms/edk2-version`. `share/edk2-licenses.txt` contains the accompanying notices. [EDK2 source](https://github.com/tianocore/edk2/tree/b158dad150bf02879668f72ce306445250838201) · [QEMU firmware build scripts](https://github.com/cmspam/winq-emu-qemu/tree/596dd7dd79870ff9eedc260cc7c800243da0ee16/roms)

[WINQ-EMU runtime and corresponding source](https://github.com/kianfotovat/faro-qemu-manager/releases/tag/winq-emu-alpha10-47547670301)
