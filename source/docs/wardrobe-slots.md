# BodyMix wardrobe slots and scene outfits (experimental)

This branch is based on the stable integration branch, independent of the optional character-identity branch. The native wardrobe, own-body, save/profile, voice and non-BodyMix settings remain unchanged. No game files or voice packs are included.

## Clothing/footwear

- Retain the existing verified clothing slot list; compare only confirmed slots (two unknown slots never match). The 884 retail shoe IDs are classified independently of upper/lower coverage, with parent-chain resolution for native registry repair. A generic unproven scene composition retains existing known footwear if no replacement footwear is requested; an authenticated scene uses its exact clothes instead.
- On a direct local-player, nonscripted full native request missing footwear, recover the exact shoe ID/variant only from the independently verified current personal named registry slot. The non-footwear garment pairs and upper/lower coverage must match; unknown extra pieces, ambiguous identity, preview copies, scripted scenes, explicit shoe choices and an actually barefoot registry slot are not repaired. No fallback arbitrary shoe, no registry write, no persistence change. The resulting composer state must read back exactly and pass the existing identity/tattoo guards. Six separately tagged repair states are allowed per process, then normal behavior remains in place.
- The 2027-01-01 log and retail catalogue independently confirm 0x31b30392 is footwear; 0xbb95f5cb is not established as footwear. The latter is not forcibly inserted. If the trunk path never publishes a matching identifiable personal registry slot, this conservative recovery will not trigger. This is a real-game test requirement, not a proven fix.

## Scene adaptation

A verified current scripted slot or actor-bound scene-ready ticket can authorize exact full as well as reduced scene clothing. Full ready-only tickets additionally require active scripting, and a full named slot must have the known scripted flag. Exact scenes retain target identity and existing tattoo checks while respecting the requested garments, including deliberate barefoot/full-body costumes. Unproven requests keep the ordinary guards. Scope includes actor, session, model and preset; no new asset or scene script is included.

## Darner test checklist

1. Back up the current DLL; exit the game before manually testing a replacement. Keep the existing INI and Mandy voice pack intact.
2. Equip a flat-shoe outfit normally, then re-equip the same outfit at the trunk. Repeat for heels and a deliberately barefoot outfit. Compare visual shoes, not merely count of pairs. Test returning to the current outfit and loading a save.
3. Test a normal store preview and at least one full story outfit plus a reduced/bathing scene. Confirm no forced footwear or clothing, accurate body and hair, and no tattoo/voice changes.
4. Look for `verified personal footwear recovery` and `footwear recovery not proven`; these are request diagnostics, not proof the game rendered the shoes. A refusal or missing registry proof is expected to leave the native request unchanged.

## Attribution

ReCast's catalogue lookup, slot and scene design informed the existing and updated code (Chaneklaus, GPL-3.0-or-later; credits in scene_wardrobe.rs). Retail footwear IDs are selected from Kerosene's generated wardrobe catalog (category and game type 15), ACDevkit and contributors, MIT. See the MIT notice below. No artwork, voice, audio, textures, models, or game data files are copied.

MIT License

Copyright (c) 2026 ACDevkit and the Kerosene contributors (https://github.com/ACDevkit/Kerosene, https://kerosene.gg)

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
