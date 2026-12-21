# BodyMix 2.6 for Darner

Experimental source branch based on upstream 92f82f3. Earlier four-character mixing and hairstyle transfer remain on the bodymix branch. No audio, trained models or binaries are included in this change.

- Choose Mandy for Lucia, enable Own body and Live Wardrobe, and select Lucia's Moves. Save in a separate slot and reload for body and move changes. The game must supply a complete Mandy component set. Incomplete player or fitting-room requests fall back to the preset. Garment fit and combat need in-game verification.
- Voice selection is independent of appearance. Auto keeps the upstream Vicki rule. Lucia uses original lines. Vicki needs a compatible embedded or external pack. Mandy needs a separate compatible mandy-voice.pack beside the DLL. Restart Darner when switching pack sources. Cached lines may require a reload.
- The Darner mapping check rejects data-only views before initialization. Build from source/ with cargo build --release --locked on Windows. The build supports GNU and MSVC linkers.
- Release tests on Windows: 70 passed, 5 ignored, one upstream Windows code-page path test failed. The new wardrobe, voice selection and mapping tests passed.
