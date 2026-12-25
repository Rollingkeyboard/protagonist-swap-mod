# BodyMix Integrated 1

Local Windows x64 Darner test build based on b481ab7. ViceHook 0.29.2 provides the game script thread. No Kerosene dependency. The pickup and story workers share that thread and write to protagonist-swap.log. Voice diagnostics stay in vicki-voice.log.

## Lite 2 (recommended, one pack per character)

Use the Lite package to upgrade the tested stable Vicki build. Exit Darner and run .\Install.ps1 -Apply in BodyMixLite2. Keep mandy-voice.pack beside the DLL. The installer renames the old vicki-fx.pack to a rollback backup. The installer adds vicki-voice.pack, backs up the old DLL and disables known standalone pickup/story ASIs. Keep the existing INIs. Run .\Install.ps1 -Rollback from this same folder to reverse the upgrade. The contents of the old DLL include the original Vicki voice data.

Build the new pack with Python 3.11+ using an unused destination

    python merge_vicki.py story.pack vicki-fx.pack vicki-voice.pack

The combined file contains both unmodified VVPK payloads and a 16-byte footer. Use the matching Lite 2 DLL. The loader still supports legacy separate packs. Look for "VOICE Vicki FX from combined external pack" and "VOICE Vicki FX ready" in vicki-voice.log. To verify offline, set BM_VICKI to the new pack, VV_ARCHIVE to story000.rpf and BM_AUDIO to audio.rpf, then run the ignored verify_paired_vicki_archives test.

For subsequent code builds, use the Cargo output directly, without bundle_voices.py. Optionally run strip --strip-debug -o protagonist-swap.dll source/target/release/protagonist_swap.dll. Stage Install-Lite.ps1 as Install.ps1 with the DLL, its SHA-256 sidecar and the combined Vicki pack for this migration. The existing optional BodyMix/voices directory takes priority over flat paths. Verify external pack paths in vicki-voice.log. The embedded build instructions below are a separate distribution option.

## Installation (embedded edition only)

Keep an independent manual save. Exit Darner. Run .\Install.ps1 for preflight, then .\Install.ps1 -Apply. The script checks the stable DLL, ViceHook and known add-ons. It backs up the DLL and disables matching BodyMixPickup.asi, BodyMixStory.asi, mandy-voice.pack and vicki-fx.pack by renaming them. Leave backups in place. Use .\Install.ps1 -Rollback with Darner closed to restore them. Existing INI files remain in place.

## Checks

Look for "BodyMix Integrated 1" and "native only" in protagonist-swap.log and the inside DLL messages in vicki-voice.log. Verify F5, wardrobe, combat and voice Auto first. Test compatible NPC hats and glasses. Pickup uses the game's native prompts. No custom key, no guarantee that all items fit.

Live Model Swap is experimental, only between Mandy and Vicki. Start with one fully loaded on Lucia using Own Body. Keep Swap places off. Stand on foot outside missions, combat, vehicles and water. Select the other character in F5 and wait for streaming, then press Right on Live Model Swap. Left cancels pending requests. If Retry return appears, stand still and press Right again. Confirmed checks model, identity and proximity only. If control, inventory, clothing, camera, missions or health look wrong, exit without saving and reload the earlier manual save. Other model changes may require a save reload.

## Build

Use Rust x86_64-pc-windows-gnu, matching MinGW g++ and ViceHook 0.29.2 SDK. Set VICEHOOK_SDK to the directory containing inc. From the repository run

    cargo build --release --locked --features bodymix --manifest-path source/Cargo.toml
    cargo test --release --locked --features bodymix --manifest-path source/Cargo.toml -- --test-threads=1

Compile pickup_test.cpp and story_test.cpp separately using g++ -std=c++17 -static with the SDK include directory. Their simulations do not exercise the game.

Use Python 3.11+ with local VVPK inputs to stage the one-file build

    python bundle_voices.py source/target/release/protagonist_swap.dll mandy-voice.pack vicki-fx.pack vicki-voice.pack protagonist-swap.dll

The bundled packs take priority. Builds without a bundle retain legacy pack paths. Set BODYMIX_DLL to the staged DLL and run the ignored verify_local_combined_voices test. Install-Integrated.ps1 is a migration script specific to the tested local versions. Do not commit audio packs or bundled DLLs.
