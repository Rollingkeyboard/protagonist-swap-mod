# BodyMix Lite 2.7.8.10 — early native scene handoff

Darner runtime logs from 2026-12-28 show that the game's DRESS request preceded the scene-slot tick by 441 ms for Vicki and 642 ms for Mandy. Vicki's 27-pair request was rejected by the ordinary identity guard; Mandy's 33-pair request took the tattoo-clean composer path while its substitute was not loaded.

- Consult the game's current scripted wardrobe slot at DRESS entry using memory-only reads and name flags previously validated on the game thread. Require exact pair-set equality, stable readback, the selected body, the actual player, and the same session.
- Keep the native descriptor unchanged when this proof succeeds. The Vicki-specific observed omission is allowed only in this path after verifying the remaining body identity; it is not treated as a known cosmetic or added back. All ordinary preview and wardrobe guards remain in force.
- Preserve the already-approved original tattoo ID checks and native worn-item removal, with a limited scene-scoped Mandy recheck. Do not write to current outfit slots, purchase inventory or save files.
- Pause explicit preset replay and personal backup/restore during the verified scene. No forced scene outfit or custom activity script. The game continues to manage the outfit on exit.
- Inspect `BodyMix 2.7.8.10 Native Scene` diagnostics and existing Clean Body readbacks. Native actor-bound scene-ready authorization remains an alternative to the exact current-slot path.

**Runtime validation (Darner, 2026-12-28):** Mandy's bathing scene appearance was confirmed visually by the tester. The log recorded `native scene outfit selected`, `personal restore suspended`, and `compatible native scene request passed ... native DRESS` at 21:21:07; the actor-bound path succeeded after an exact current-slot mismatch (30/31 pairs). Both original Mandy tattoos were absent in the startup visual readback, and neither appeared in the inspected scene outfit requests. Post-scene visual tattoo readback, returning personal outfit and Vicki/LMB behavior remain unverified.

## Previous release

# BodyMix Lite 2.7.8.9 — native temporary scene outfits

The existing native wardrobe operates on the game's BASE plus its primary current named outfit. Previously, the full-outfit coverage guard and the kind-4 same-model preset fallback could reject deliberate native costumes with different coverage (for example, a bathing activity). This update uses the existing engine wardrobe registry, scene-ready actor/collection event, composer, streaming and DRESS routines. It adds no special clothing assets or custom shower script.

- Existing compatible Mandy/Vicki native scene requests are passed to native DRESS when the primary scripted slot exactly matches or the completed native scene collection belongs to the actual player. Only if the request still contains Lucia's complete identity does the mod adapt it through the existing engine composer. Known target-body identity and approved Clean Body exclusions remain protected, as do current native BASE tattoo variants.
- A different coverage is accepted only with native provenance: the current scripted slot's confirmed garment pairs or an exact actor-bound completed collection. No blanket relaxation for partial previews, ordinary outfit changes, missing components, unknown scene state, or NPCs. The constructed descriptor must have exact component readback and finish native streaming before selection.
- The temporary scene cache is scoped to session, model, player, preset and native request. The usual personal look/preset restore remains suspended during an accepted scene request; the game controls the returning outfit, with a bounded suspension on the ready-only route. No direct registry, inventory, or save writes were introduced. Normal wardrobe and 2.7.8.8 Live Preset logic remain in place.
- Inspect `BodyMix 2.7.8.9 Native Scene` log entries for the native slot/scene-ready source, composer result, guarded request, and resume. The available game-session log did not contain the actual shower event, so runtime verification of the shower route (including whether the current game uses these known native entry points) remains pending on both runners.

## Previous release

# BodyMix Lite 2.7.8.8 — native live preset selection

An incremental fix on the 3.1.1 integration. In a 2.7.8.7 Darner session the game explicitly refused the raw Vicki outfit 5 and 7 DRESS calls, even though their selected indices changed. Model identity verification alone did not certify the outfit.

- In free roam with Own Body and Live Wardrobe on, select a numbered Mandy or Vicki Outfit with the usual arrows. The native wardrobe remains on. The same-model selection queues an exact composed appearance, streams it for the actual model, and verifies the worn component/variant pairs after the engine accepts it. No save reload or ped rebuild is requested.
- The one-shot transaction reconciles the existing Clean Body catalogue approval and carries existing purchased tattoo variants forward. It abandons stale requests when the model, player, selection, build epoch or native appearance changes. It waits at most ten seconds and attempts DRESS at most three times when refused, never repeatedly forcing an accepted appearance.
- The native shop, wardrobe and save paths remain authoritative. The explicit preset does not directly write native registry slots, inventory or saves. A later native outfit choice may legitimately replace it. With Live Wardrobe off, unsupported models, or the extra Base Skin option, upstream behavior is unchanged.
- Look for `BodyMix 2.7.8.8 Live Preset` in protagonist-swap.log. Only `verified model=...` reports success; queued, preloaded, accepted, cancelled, refused or expired do not prove the visible result. In-game validation on both runners remains required.

## Previous integrated release
\r\n# BodyMix Lite 2.7.8.7 — native wardrobe and Clean Body

This upstream integration merges BodyMix Lite 2.7.8.7 with Protagonist Swap 3.1.1. The optional native bridge uses the `bodymix` feature. The default menu key is PageDown with the feature enabled, PageUp without it (existing settings may override either). Darner Native and Larp More Better support remains in the source; runtime behavior can vary by runner and build. The optional Mandy and Vicki voice packs remain external and are not part of this source update.

- Native wardrobe follows the game's existing appearance and save mechanisms, with per-category preservation, mission-outfit handling, live model swap and compatibility safeguards. Live Model Swap is experimental; switch in free roam outside unsafe gameplay states.
- Clean Body removes only validated original tattoo IDs for Mandy and Vicki. It never adds catalogue entries, changes inventory, or rewrites the save file directly. Purchased tattoos and unrelated appearance data are preserved.
- Vicki: both original tattoo IDs are recognized from all 15 native presets. The native visual removal is independently verified; native BASE storage is subtract-only and requires exact STORE readback. In-game test of the pre-merge 2.7.8.7 build on 2026-12-28 confirmed both original tattoos removed, visual readback remaining_originals=0, and BASE STORE readback removed=2 kept=25. Save/load and across-restart durability still require explicit follow-up testing.
- Mandy's existing BASE-first clean path remains intact.
- Merged build validation: release compiles with and without `bodymix`; each Rust test run passed 137, failed 0, and ignored 10 archive/game-dependent tests. Six native C++ regression executables and four wardrobe fixtures passed. In-game validation of the merged build is pending.

Build from source: use the Windows x64 GNU Rust toolchain, MinGW-w64 C++17, and `VICEHOOK_SDK` pointing to ViceHook 0.29.2 SDK (containing `inc`); run `cargo build --release --features bodymix` in `source`. Install only the matching plugin and dependencies. Back up saves and the previous plugin before testing. No DLL, game files, voice packs, model weights, logs or personal saves are included in this update.

## Historical documentation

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
