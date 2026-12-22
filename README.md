# BodyMix 2.6.1 for Darner

BodyMix is an experimental Windows fork of [Protagonist Swap Mod](https://github.com/Sweet-Victory/protagonist-swap-mod). Play as Mandy in Lucia’s slot, keep Mandy’s build, use Lucia’s moves and choose a voice separately. Version 2.6.1 adds optional Kerosene setup and rollback tools. The BodyMix DLL code is unchanged from 2.6.

## Build and install on Windows

Use Git and stable Rust with a Windows linker (MSVC or MinGW-w64). From PowerShell, clone the active branch into a new directory.

```powershell
git clone --branch bodymix-2.6 --single-branch https://github.com/Rollingkeyboard/protagonist-swap-mod.git BodyMix26
Set-Location BodyMix26\source
cargo build --release --locked
```

1. Close Darner. Back up your save, existing DLL and INI. Use a separate save slot for testing.
2. Rename `source\target\release\protagonist_swap.dll` to `protagonist-swap.dll` and place it in Darner’s active mods folder, typically `%LOCALAPPDATA%\darner\mods`. Check the startup log if your installation uses a custom path.
3. Keep only one protagonist replacement loaded. Move older swap DLLs and standalone Mandy or Vicki replacements out of the mods folder.
4. Start Darner and load a save. Open the menu with **F5** by default or **RB + D-pad Right**. If you changed the key, check `menu_key` in `protagonist-swap.ini` or the `menu ready` entry in `protagonist-swap.log`.

## Mandy with Lucia’s moves

| Menu setting | Choose |
| --- | --- |
| Lucia plays as | Mandy |
| Jason plays as | Jason, if you want him unchanged |
| Own body | On |
| Live Wardrobe | On |
| Moves for Lucia | Lucia’s |
| Voice | Lucia for original dialogue, or a pack option below |

Save in the separate slot and reload after changing body or moves. Then try a hat, glasses or a mask at the wardrobe or in a shop. Accessory changes can appear without another reload. If the game supplies an incomplete outfit, the mod may return to Mandy’s preset. Avoid saving while parts are missing.

On this branch **Live Wardrobe** appears for Mandy in Lucia’s slot with **Own body** enabled. Other replacements can show **Wardrobe — Not used** in own-body mode. For four-character mixing, see [BodyMix Test 2.5](https://github.com/Rollingkeyboard/protagonist-swap-mod/blob/bodymix/BODYMIX.md).

For per-character outfits, set `wardrobe_profiles = on` in `protagonist-swap.ini`. The default `capture` mode records outfits without restoring them. To return to the original protagonists, select Lucia and Jason in their own slots.

## Voice packs

Choose **Voice** in the menu or set `voice_mode` in `protagonist-swap.ini`. The source checkout does not supply voice packs or trained models.

| Mode | Behaviour in the published 2.6.1 code |
| --- | --- |
| `auto` | Uses Vicki’s voice for Vicki when available. Other appearances use Lucia’s lines. |
| `lucia` | Keeps the original dialogue. |
| `vicki` | Requests Vicki’s pack independently of appearance. Use a compatible embedded pack or external `vicki-voice.pack`. |
| `mandy` | Requests a separate compatible `mandy-voice.pack` next to the DLL, independently of appearance. |

Restart Darner after installing a pack or switching between Mandy and Vicki pack sources. Cached lines may require a reload. For missing dialogue replacements, check `vicki-voice.log` and the archive paths in `vicki-voice.ini`.

## Using Kerosene alongside BodyMix

The tested combination was **Kerosene 0.14.2-alpha** and **ViceHook 0.28.1**. Use **F6** for Kerosene and set BodyMix’s **Menu key** to **F7** to match the tested setup. Let BodyMix handle character and wardrobe changes.

| Kerosene setting | Value |
| --- | --- |
| Repair Automatically | Off |
| Keep Changes in Save | Off |
| Hold Saves While a Model | On |

The [optional setup script](tools/Coexist26/Coexist.ps1) checks a specific private DLL hash and an existing Kerosene 0.14.1 profile. For a local build, use the manual settings above. See [setup, verification and rollback](BODYMIX-2.6.md) before using the script. Keep its snapshots and `active.txt` if you need to undo the installation.

## Testing and troubleshooting

- Hats, glasses, masks and basic melee worked in a limited gameplay test. Long sessions, other models and save persistence still need more testing.
- Run `cargo test --release --locked --lib` from `source`. The [2.6 test notes](BODYMIX-2.6.md) record a Windows path-encoding failure.
- For a missing menu, confirm the DLL filename and look for initialization errors in `protagonist-swap.log`. For an outfit issue, include the selected body, moves, garment and relevant log lines. Redact personal paths before posting logs.
- To uninstall, close Darner and restore your backed-up DLL and INI, or remove the BodyMix DLL if this was a fresh installation. Restore your separate save if needed.

## Licence and credits

[GPL-3.0-or-later](LICENSE) covers the code. Game assets, audio and voices are separate. BodyMix builds on [Sweet-Victory’s Protagonist Swap Mod](https://github.com/Sweet-Victory/protagonist-swap-mod) at [92f82f3](https://github.com/Sweet-Victory/protagonist-swap-mod/commit/92f82f3). The hook mechanism comes from Darner’s `callhook` by TrustNo1 and contributors. [Kerosene](https://github.com/ACDevkit/Kerosene) is a separate project.

## Choose a branch

| Branch | What you get |
| --- | --- |
| [bodymix-2.6](https://github.com/Rollingkeyboard/protagonist-swap-mod/tree/bodymix-2.6) | **BodyMix 2.6.1** for Darner. Mandy’s Live Wardrobe, independent voice selection and Kerosene 0.14.2-alpha setup. |
| [bodymix](https://github.com/Rollingkeyboard/protagonist-swap-mod/tree/bodymix) | **BodyMix Test 2.5** for experimenting with faces, bodies, outfit transfer and hairstyles across Mandy, Vicki, Bae-Luxe and Roxy. |
| [main](https://github.com/Rollingkeyboard/protagonist-swap-mod/tree/main) | Original Alpha 2.3 snapshot, screenshots and historical instructions. |

Build the branch you intend to play. The Alpha 2.3 binaries on `main` do not contain BodyMix.
