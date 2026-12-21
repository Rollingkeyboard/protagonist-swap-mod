# BodyMix 2.6 for Darner

Experimental source branch based on upstream 92f82f3. Earlier four-character mixing and hairstyle transfer remain on the bodymix branch. No audio, trained models or binaries are included in this change.

- Choose Mandy for Lucia, enable Own body and Live Wardrobe, and select Lucia's Moves. Save in a separate slot and reload for body and move changes. The game must supply a complete Mandy component set. Incomplete player or fitting-room requests fall back to the preset. Garment fit and combat need in-game verification.
- Voice selection is independent of appearance. Auto keeps the upstream Vicki rule. Lucia uses original lines. Vicki needs a compatible embedded or external pack. Mandy needs a separate compatible mandy-voice.pack beside the DLL. Restart Darner when switching pack sources. Cached lines may require a reload.
- The Darner mapping check rejects data-only views before initialization. Build from source/ with cargo build --release --locked on Windows. The build supports GNU and MSVC linkers.
- Release tests on Windows: 70 passed, 5 ignored, one upstream Windows code-page path test failed. The new wardrobe, voice selection and mapping tests passed.

## BodyMix 2.6.1 - Kerosene coexistence for Darner

This update adds an optional installer and checks. The BodyMix 2.6 DLL is unchanged.
The installer targets the tested private DLL hash and an existing Kerosene 0.14.1 profile with ViceHook present and Kerosene.asi moved out. Other builds should apply the settings manually.

1. Close Darner. Keep a separate save. From tools/Coexist26 run .\Coexist.ps1 -PrepareOnly to download and verify the pinned Kerosene 0.14.2-alpha Darner archive. Run .\Test.ps1 to test the cached archive on a temporary profile.
2. Run .\Coexist.ps1 to install Kerosene with ViceHook 0.28.1. Keep this directory with its local snapshots and active.txt for rollback.
3. Launch Darner and run .\Coexist.ps1 -Check. In Kerosene (F6), confirm Repair Automatically and Keep Changes in Save are off and Hold Saves While a Model is on. Leave model and wardrobe changes to BodyMix (F7). Avoid saving if the character is missing parts.
4. To restore the previous Kerosene files and ViceHook, exit Darner and run .\Coexist.ps1 -Restore. Game saves are separate.

In one session both menus initialized, Mandy retained her own model with Lucia's moves, and hats, glasses, masks and basic melee worked. Save reloads, extended play and other models still need testing.
