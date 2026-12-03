# Third-party licenses

MetalMPV's own source code is licensed under the MIT License (see [LICENSE](LICENSE)).

## libmpv

The installer and the portable archive include `libmpv-2.dll`, the library of the [mpv](https://mpv.io) media player, which decodes and renders every file the program plays. The program loads it from its own folder at run time; the DLL can be replaced with another build of libmpv (client API 2.3 or later, mpv 0.38 or later).

The included build comes from [zhongfly/mpv-winbuild](https://github.com/zhongfly/mpv-winbuild), release [2026-12-03-6a98198312](https://github.com/zhongfly/mpv-winbuild/releases/tag/2026-12-03-6a98198312), file `mpv-dev-x86_64-20261203-git-6a98198312.7z` (mpv commit [`6a98198312`](https://github.com/mpv-player/mpv/commit/6a981983120a7008d206bfd754837749ab8ea128), version `v0.42.0-239-g6a9819831`), made with the build scripts of [shinchiro/mpv-winbuild-cmake](https://github.com/shinchiro/mpv-winbuild-cmake). It is built with mpv's GPL features and with FFmpeg configured as `--enable-gpl --enable-version3`, so the DLL as distributed is licensed under the **GNU General Public License, version 3** (see [licenses/GPL-3.0.txt](licenses/GPL-3.0.txt)). Consequently, the program as distributed together with this DLL is subject to the terms of the GPL version 3; the MIT-licensed source code of MetalMPV is compatible with them.

The complete corresponding source code of the DLL is available from:

- mpv: <https://github.com/mpv-player/mpv> (commit `6a981983120a7008d206bfd754837749ab8ea128`);
- FFmpeg: <https://github.com/FFmpeg/FFmpeg> (commit `979c397ce`, version `N-129473-g979c397ce` as the DLL reports it);
- the build scripts, which fetch the other libraries it includes: <https://github.com/shinchiro/mpv-winbuild-cmake>, commit [`75033c1e5b207aee88d0c44a5839331ba64dfb5d`](https://github.com/shinchiro/mpv-winbuild-cmake/tree/75033c1e5b207aee88d0c44a5839331ba64dfb5d), its `packages/` folder naming every library and its source;
- the workflow that ran them and the patches it applied: <https://github.com/zhongfly/mpv-winbuild>, commit [`d42a89e52ddd4034cc6a9be57d72d3053c007f55`](https://github.com/zhongfly/mpv-winbuild/tree/d42a89e52ddd4034cc6a9be57d72d3053c007f55) (its `patch/` folder; [workflow run 47101407637](https://github.com/zhongfly/mpv-winbuild/actions/runs/47101407637)).

The archive is also kept unchanged in this repository's pre-release [libmpv-20261203](https://github.com/Fan4Metal/metalmpv/releases/tag/libmpv-20261203), since the original release page keeps only its latest builds. `tools/get_libmpv.py` downloads exactly this build (from that copy, else from the original) and checks its SHA-256 (`6d1d1b7c2cc6620735cd486ece0f217517bc20b18bcd0b93a4af339f8333ce05`).

## egui / eframe

The user interface uses [egui and eframe](https://github.com/emilk/egui), licensed under the MIT License or the Apache License 2.0, and further Rust crates under permissive licenses (MIT, Apache 2.0, BSD, ISC, Zlib, BSL, Unicode), compiled into `metalmpv.exe`, together with the fonts egui embeds (Ubuntu Font Licence, SIL Open Font License 1.1, MIT). Their licence texts and copyright notices are in [licenses/THIRD_PARTY_NOTICES.txt](licenses/THIRD_PARTY_NOTICES.txt), written by `tools/notices.py` from `Cargo.lock`; the program also shows them in its About window (**Licenses…**).
