# BodyMix Character Identity (experimental)

This optional BodyMix-only overlay derives from the verified 2.7.8.10 integration branch and is not a new wardrobe or voice implementation. The existing protagonist-swap.ini, native wardrobe, motion, live swap, pickups, tattoos, save/profile logic, and Mandy/Vicki voice pack interfaces remain in place.

## Enable during a controlled game test

The DLL does **nothing** for identity when its adjacent bodymix-identity.ini is absent. To try a feature, copy bodymix-identity.ini.example as bodymix-identity.ini beside the single existing protagonist-swap.dll, set the desired features to on, then restart the game. Options are startup-only and default to off when absent or unrecognized. No second ReCast DLL or assets are required. Do not load two Protagonist Swap variants together.

For Darner, put the file beside the DLL in the active mods directory. Keep a backup of the known-good DLL and save files; leave both *.voice.pack / *-voice.pack files and their configuration untouched. Test names first, then phone, then map, enabling the next option on a fresh restart. To disable an individual feature set it off and restart; to revert completely use the previous DLL and remove only the identity INI. Switching to the original lead or disabling BodyMix clears active identity mappings in the current run; some displayed/cached game UI may need reopening.

## Scope

- Names: allowlisted non-dialogue text labels from the game, translated from the current language's lead name to the selected character's known display name. Mandy and Vicki use the actual localized name text. Miscellaneous characters use documented localized names where they exist. Original NPC names are not swapped back; the operation is a display alias, independent of Swap Places and Voice Mode. The source list excludes spoken dialogue/subtitle labels, and formatted speaker tokens are not changed. No global string or archive replacement occurs.
- Phone: maps the lead's existing native portrait/photo keys (including shared race portrait keys) to known in-game target keys. Both loading and drawing must verify their code, and a replacement is published only when both source and target textures are ready. Characters without known in-game pictures keep the original. No pictures are bundled or generated. Existing UI can cache pictures until reopened.
- Map: only the verified marker-dictionary lookup is hooked, using known native mission letters for the mission and lead-location icons. The corner overlays, dual-lead J+L / J/L and mission-card faces remain original in this version; no custom texture dictionaries are installed. Unknown identifiers keep the original. Already-built icons may need the game to create them again.
- The three features install separately and fail closed if the expected game code differs. Optional patch errors are logged and do not prevent the base BodyMix hook initialization. Runtime activity is gated by the base swap's known, READY, matching and non-busy selected lead. No tweaks to native wardrobe, physics/animation, voice splice, archive read or save handlers are included.
- Name pointer writes run under the game's text lock with a bounded text arena and a budget of 16 labels per game tick. Original texts are retained/restored only if the entry still belongs to this overlay. Phone texture handles are bounded and target mappings are retained only while the identity is active and both textures are ready.

## Darner test checklist

1. Baseline: use the new DLL with no new INI. Check normal loading, Mandy voice, wardrobe, changing shoes/outfits, hair and combat.
2. names=on: check menus, phone text and mission prompts in English and Simplified Chinese. Switch Mandy/Vicki/original Lucia and verify restoration; test saved-game reload. Confirm dialogue pack remains unchanged.
3. phone=on: open contact list, character portrait, race ranking twice and return to the original lead; check blank pictures or errors.
4. map=on: check mission letters/player location and reopen map after switching and reloading.
5. Re-test the features combined, then turn each one off. Inspect protagonist-swap.log for Identity names/phone/map ready or disabled and the independent Mandy voice ready line. Do not claim runtime compatibility until the game has been tested.

## Build

Existing Windows GNU Rust + MinGW/ViceHook SDK workflow: cargo test --locked --offline --features bodymix --lib -- --test-threads=1; cargo build --locked --offline --release --features bodymix. The non-BodyMix variant compiles without the new overlay.

## Credits and license

Identity implementation and metadata adapted from [Chaneklaus/ReCast](https://github.com/Chaneklaus/ReCast), source snapshot 62d34df63396dadb7bbc0eb99b1c8c4b6e8dab46, especially src/called.rs, src/letters.rs, src/people.rs, src/men.rs, src/who.rs, with original project credits retained in the upstream repository (ReCast originated from Sweet-Victory/Protagonist Swap Mod, with VISE and Darner research). Distributed as GPL-3.0-or-later under this repository's LICENSE. The new tables contain text IDs, display names and native texture IDs; no game text databases, audio recordings, game images or custom face assets are included.
