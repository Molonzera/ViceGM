# Credits

ViceGM is a small layer on top of a lot of other people's work. All of it is free software under the GNU GPL
(GPL-3.0-or-later or GPL-3), and ViceGM stays under the same license. Where code was taken from a project, the code
comments say so at that place, often with the commit; this file gathers them. If you see your work here without a
credit, or credited wrong, please open an issue and it will be fixed.

## The base

| Who | What |
|---|---|
| **[Marvisak/VIctory](https://github.com/Marvisak/VIctory)**, Marvisak and contributors | The Xbox Series runtime ViceGM is: loader, system API, GPU and shader translation. |
| **Simo** (@Nharzallah) | Simo's fork of VIctory (SimLauncher Core), the runtime ViceGM's source comes from. The main work is Simo's. |
| **bymsec** ([bymsec/victory-rx580](https://github.com/bymsec/victory-rx580)) | The RX 580 work on top of Simo's fork: settings, skip groups, the mod menu ViceGM's menu is built from, and the Old Wolf launcher ViceGM runs with. |
| **[larpcity/larp](https://github.com/larpcity/larp)** (LarpCity), its maintainers and contributors; **CNF**, the original `larp` it started from | The game's graphics settings table and how to reach it: the settings block, the `frame_settings_mgr_apply` / `needs_update` hooks and the settings manager's offsets (ViceGM `crates/victory-hle/src/native_gfx.rs` and `native_gfx/table.rs`, from LarpCity 1.3.0), and the grouping of the options into pages. |

## Ported from other forks

| Project | What (see the code comments for the commits) |
|---|---|
| [ToLIManl/VIctory-Hydra](https://github.com/ToLIManl/VIctory-Hydra) | Quality patch ideas and addresses (`engine.rs`), the world LOD scale places |
| [Biskwit/VIctory-reloaded](https://github.com/Biskwit/VIctory-reloaded) | Submit-thread speedups |
| [Dathinel/victory-4gb](https://github.com/Dathinel/victory-4gb) | Skip lists (BVH skinning, light probes) |
| [vix0e0e/VIctory-LITE](https://github.com/vix0e0e/VIctory-LITE) | Skip lists (with trustno1-coder's) |
| [trustno1-coder/VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA) | Samplers and other renderer parts, skip lists |
| TrustNo1 / Darner | Commits that reached VIctory by way of LarpCity |
| [larpxiaohu/victory-xiaohu](https://github.com/larpxiaohu/victory-xiaohu) | Fast BC texture packing and its test goldens, `VICTORY_KEEP_REF_LOCAL` |
| [SandBar-developer/VIctory-SandBar](https://github.com/SandBar-developer/VIctory-SandBar) | Wave32 folding (`crate::fold`, `VICTORY_EXACT64`) |
| DoubleGhosty/cool_fox (DoubleGhosty, Dathinel, Davidjc13, ending3729 and contributors; miaohaixiang1-netizen) | Wave32 compute ports, in-place indirect ordering, copy-back coalescing, view-memory re-guard, VRAM switches (`VICTORY_TEXTURE_DROP_MIPS`, `VICTORY_TEXTURE_COMPACT`, ...) |
| [MTrv0/VIctory-AMD-UM](https://github.com/MTrv0/VIctory-AMD-UM) | AMD fixes |
| [avatarmanz/VIctory-7900XTX](https://github.com/avatarmanz/VIctory-7900XTX) | 720p adaptation (PR #295) and earlier PRs |
| [liam-mcelhaney122/VIctory-Drumroll](https://github.com/liam-mcelhaney122/VIctory-Drumroll) | Fixes after avatarmanz's PRs |
| [ReTerryDavis/ReVIctory](https://github.com/ReTerryDavis/ReVIctory) | PR #227 and commit 843b15e |
| [spoffer/larp-gtx-edition](https://github.com/spoffer/larp-gtx-edition) (Ozan Balci) | Commit e97fe39 |
| [iceboerg00/larp-amd](https://github.com/iceboerg00/larp-amd) (PotatoOfDoom) | PR #323, semaphore cap |
| [LilBigJP/ztrx-ps5-save-import](https://github.com/LilBigJP/ztrx-ps5-save-import) | Agility SDK exports and in-memory byte patches (`VICTORY_PATCH`) |
| [ItsMK1/VIctory-MnK-patches](https://github.com/ItsMK1/VIctory-MnK-patches) | `bindings.ini` parser and mouse look |
| [Keel62155/VIctoryTrainer](https://github.com/Keel62155/VIctoryTrainer) | Trainer host (ScriptHook VI by modpapi) |
| [caiocpl/victory-low-end](https://github.com/caiocpl/victory-low-end), [Lanza17/VIctory-GTX1060-ES](https://github.com/Lanza17/VIctory-GTX1060-ES), GabrieelDuart/GabeGTA6 | Low-end settings compared and mined |
| Nogsx | PRs #68 and #96 (descriptor slots, Larp-Fall ambient) |

## People who helped by testing and finding things

Wyrchik (RX 580 tips, RAM audit), sebyoso2, Kaz and the other players who sent logs; LuigiTheJokesterAlvarez for the
Linux guide, which uses [datingesp-hash/victory-proton](https://github.com/datingesp-hash/victory-proton).

## Third-party components

AMD FidelityFX (upscaler and frame generation), Microsoft's Agility SDK (`D3D12Core.dll`) and the other components
listed in the Old Wolf package's `THIRD_PARTY_NOTICES.txt` keep their own licenses. They are not part of this
repository.
