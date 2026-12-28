# BodyMix Lite 2.7.8.7 — native wardrobe and Clean Body

This cumulative update supersedes Lite 2.6.7 on this branch. The default menu key is PageDown (existing settings may override it). Darner Native and Larp More Better support remains in the source; runtime behavior can vary by runner and build. The optional Mandy and Vicki voice packs remain external and are not part of this source update.

- Native wardrobe follows the game's existing appearance and save mechanisms, with per-category preservation, mission-outfit handling, live model swap and compatibility safeguards. Live Model Swap is experimental; switch in free roam outside unsafe gameplay states.
- Clean Body removes only validated original tattoo IDs for Mandy and Vicki. It never adds catalogue entries, changes inventory, or rewrites the save file directly. Purchased tattoos and unrelated appearance data are preserved.
- Vicki: both original tattoo IDs are recognized from all 15 native presets. The native visual removal is independently verified; native BASE storage is subtract-only and requires exact STORE readback. In-game test on 2026-12-28 confirmed both original tattoos removed, visual readback remaining_originals=0, and BASE STORE readback removed=2 kept=25. Save/load and across-restart durability still require explicit follow-up testing.
- Mandy's existing BASE-first clean path remains intact.
- Automated checks for this build: 127 Rust tests passed, 0 failed, 10 ignored; native clean-body, tattoo-probe, wardrobe and fixture checks passed.

Build from source: use the Rust Windows x64 toolchain and `cargo build --release` in `source` (the native bridge also needs the compatible ViceHook SDK and C++ toolchain as described below). Install only the matching plugin and dependencies. Back up saves and the previous plugin before testing. No DLL, game files, voice packs, model weights, logs or personal saves are included in this update.

## Historical documentation

# BodyMix for Protagonist Swap 3.0

This branch combines Darner compatibility, independent voice routing and experimental Own Body with Live Wardrobe for Mandy and Vicki. Reload your save after switching skeletons. In-game accessory and haircut compatibility still needs testing.

Choose Auto to follow the selected character or override the voice in the menu. The optional files mandy-voice.pack and vicki-fx.pack sit beside the plugin. Vicki dialogue can be embedded or supplied as vicki-voice.pack. Missing replacements keep the original audio. This source branch includes no new voice assets or model weights.

For the ignored startup check, set VV_PACK and VV_ARCHIVE to the matching pack and original archive. Dialogue uses story000.rpf and Vicki action sounds use audio.rpf.

## Upstream documentation

# Protagonist Swap Mod — 3.0

Play the game with **any story character in place of Lucia or Jason**: their own face, body, hair and outfits, with the protagonist's moves, phone, missions and cutscenes unchanged.

**New in 3.0: the wardrobe update.**
- **Instant wardrobe:** after you switch character in F5, the game's wardrobe, clothes shops, barber and body armour work on the new character right away. No more save and load.
- **Outfits per character:** every character keeps their own clothes, hair and saved outfits. Switch from Vicki to Mandy to Roxy and back, and each one comes back dressed as you left her, even after you save and load.

It is **one file you drop in**. It works with **VODKA** and **Larp More Better**, and has its own menu on **F5** (or a key of your choice).

![Lucia playing as Vicki in a story scene, with the F5 menu open](images/vicki-story-scene-with-menu-2.3.jpg)

**Works with:** the Xbox version of the game, **1.0.2.1** only. No game files are included; you need your own copy.

**VODKA** is a separate project; get it at https://github.com/skuza-oss/vodka

**Larp More Better** is a separate project too; get it at https://github.com/larp-more-better/larp-more-better

## Who you can play as

**Everyone.** All 312 of the game's story characters are in the list, for Lucia and for Jason alike. Lucia and Jason are set separately, and either can stay as themselves.

The list is in groups:

- **Main cast**: the tested characters.

  | In place of Lucia | In place of Jason |
  |---|---|
  | Vicki | Cal |
  | Mandy | Boobie Ike |
  | Bae-Luxe | Dre'Quan |
  | Roxy | Raul |
  | | Brian Heder |

  The other protagonist is at the end of this group (Jason for Lucia, Lucia for Jason), marked Experimental.

- **Women** (for Lucia) or **Men** (for Jason): everyone else of the protagonist's own kind.
- **Others**: characters whose name does not say which they are.
- **Experimental**: men for Lucia, women for Jason. The character goes on the protagonist's own skeleton, so some look wrong; men on Lucia have stretched hands.

Each character comes with their own outfits, from 9 for Mandy to 45 for Cal and Raul.

## Voice selection

While Lucia plays as Vicki, Lucia's lines are spoken in **Vicki's voice**, in gameplay and in the cutscenes (211 scenes). It is built into the mod file, which is why the file is about 800 MB. Choose **Voice** in Lucia's card in F5. Lucia's grunts and breaths are not in Vicki's voice yet.

**Auto** follows Vicki or Mandy when either replaces Lucia. **Lucia** keeps original dialogue. **Vicki** and **Mandy** select a voice independently of the model. Missing packs and lines without replacements keep the original dialogue. Changes apply to new reads, so cached dialogue may require a reload.

Mandy requires a compatible external `mandy-voice.pack` beside the DLL. No Mandy audio is included. Restart after installing or replacing a pack. Existing INI files default to Auto and the legacy `vicki_voice` switch still controls whether replacements are enabled.

The voice is for personal use only: do not extract it, share it on its own, or use it to train other voices.

## Screenshots

All taken in the game with the mod, in its own story scenes and gameplay.

| | |
|---|---|
| ![Lucia as Vicki and Jason as Raul in a park, in gameplay](images/vicki-and-raul-park-gameplay.jpg) | ![Lucia as Vicki with Jason in a story scene](images/vicki-and-jason-story-scene.jpg) |
| Vicki and Raul in the open world | Vicki and Jason in a story scene |
| ![Lucia as Vicki with Jason, close up in a story scene](images/vicki-and-jason-close-up.jpg) | ![Vicki and Raul in a story scene](images/vicki-and-raul-story-scene.jpg) |
| Vicki and Jason, close up in a story scene | Vicki and Raul in a story scene |
| ![Raul in place of Jason, in gameplay](images/raul-gameplay.jpg) | ![Raul and Vicki in the open world](images/raul-and-vicki-open-world.jpg) |
| Raul in place of Jason, in gameplay | Raul and Vicki in the open world |

## Install

Download **`protagonist-swap.dll`** and the two installers from the **Releases** page. Close the game, then:

| Runtime | Put `protagonist-swap.dll` into |
|---|---|
| **VODKA** | `mods\` next to `vodka.exe` |
| **Larp More Better** | `mods\` in the main folder (the one with `bin\`), or `bin\mods\` |

Or put the DLL next to **`Install for VODKA.cmd`** / **`Install for Larp More Better.cmd`** and drag your runtime's folder onto the installer. It copies the file to the right place and keeps your old one as `protagonist-swap.dll.before-3.0`.

**Updating from an earlier version:** install the same way; your settings and saves carry over. If the F5 menu gets stuck, close the game, delete `protagonist-swap.ini` in your `mods` folder and start again.

Do **not** use it together with The Vicki Mod or with Menyoo's "Wear Appearance Mode": they change the protagonists' look in the same places.

## How to use it

1. **Start the game and load your save.**
2. **Press F5** (Xbox controller: RB + D-pad Right) and choose who **Lucia plays as** and who **Jason plays as**: Left/Right steps through the main cast, and **Enter** (or A) opens the pictures of everyone, with a search. They change at once.
3. **Dress them.** Use the game's wardrobe, clothes shops and barber right away, or pick one of the character's own outfits on the **Outfit** row in F5.
4. **Switch freely.** Every character keeps what they wore, also through a save and load. The outfits are kept in the `protagonist-swap-wardrobe` folder next to the mod file.

Good to know:

- **Continue loads the autosave.** A manual save made just before quitting is not what Continue opens; pick it under Load Game.
- **The pictures on the character switch screen (RB)** update by themselves a few seconds after a switch.
- **Going back to Lucia or Jason:** set them to herself or himself in F5.

## Their own body

Set **Body** to the character's own in F5, then **save and load**, and they play on their own skeleton: their own height and proportions. The game still treats them as Lucia or Jason. With their own body, use **Outfit** in F5. When Mandy replaces Lucia, **Live Wardrobe** also accepts complete Mandy outfits from the wardrobe and fitting room. If the game supplies an incomplete body or includes Lucia's body parts, the selected preset stays on. Turn Live Wardrobe off to keep the preset. Other characters still use Outfit only.

## Moves

The **Moves** row picks how the protagonist fights: their own moves, the other protagonist's, or, with their own body, the character's own. It applies after a load.

## Swap places

Set **Swap places** to **On** in F5 and the game's own copy of the character you play as is shown as Lucia (or Jason) instead, so nobody is doubled in scenes. It shows the next time the game brings that character in.

## The F5 menu

Lucia and Jason each have a card. Up/Down choose a row, Left/Right change it, F5 (or your menu key) closes it. The line at the bottom says what the row you are on does.

- **Lucia plays as** / **Jason plays as**: the character, or Herself / Himself. **Enter** (or A) opens the grid of everyone, with the game's own portraits for the main characters and initials for the rest.
- **Outfit**: that character's own outfit, from 0. Vicki has one more after her last, **Base skin**.
- **Wardrobe**: **On**, clothes from the game's wardrobe and shops go on the character; **Off**, the character stays in the outfit above.
- **Voice** (Lucia's card): Auto, Lucia, Vicki or Mandy.
- **Body**, **Moves**, **Swap places**, **Mod** and **Menu key**.

Your choices are kept in `protagonist-swap.ini` next to the mod file.

## Removing the mod

A save made as another character keeps that character's clothes as the protagonist's outfit. Before removing the mod: open the menu, set Lucia and Jason to themselves, save the game, load that save once, dress them at the wardrobe if anything looks off, **save again**, quit. Then delete the mod file. A one-press **Clean up for removal** is coming in the next update.

## Known issues

- **Larp More Better has had less play than VODKA.**
- **The saved-outfit list at the wardrobe** is shared between characters; what each one wears is kept per character.
- **Right after a switch,** the previous character's clothes can show for a moment before the right ones go back on.
- **Most of the 312 characters have not been tried.**
- **Jason's side is less tested than Lucia's.**

## Coming next

- **Every NPC in the game** in the character list, not just the story characters.
- **Clean up for removal:** one press in F5 puts Lucia and Jason back to normal in your save.

## Reporting a problem

Send `protagonist-swap.log` (next to the mod file): it says whether the mod found the game, placed its hooks, and every switch and dress.

## Licence, source and credits

The code is GPL-3.0-or-later (see `LICENSE`). The complete source is in `source\`. The licence covers the code only; it gives no rights to any game audio or voices.

- The hook mechanism is ported from Darner (`callhook`, by TrustNo1 and Darner's contributors).
- Everything else is this mod's own code.
