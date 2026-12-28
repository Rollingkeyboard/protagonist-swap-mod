# Protagonist Swap Mod — 3.1.1

## BodyMix Lite 2.7.8.7 (optional native bridge)

This integration retains Protagonist Swap 3.1.1's upstream compatibility fixes and adds BodyMix's Darner Native / LMB appearance, independent voice routing, guarded live model swap, mission outfit handling, and Clean Body for Mandy and Vicki. The optional C++ game-thread bridge is built with the Cargo feature `bodymix`; the default build does not require ViceHook or a C++ toolchain. With the feature on, the default menu key is PageDown; existing explicit key choices are preserved. Without it, the upstream default remains PageUp.

Build the full bridge from `source` with Windows x64 GNU Rust, MinGW-w64 C++17 and `VICEHOOK_SDK` pointing to the compatible ViceHook 0.29.2 SDK folder (containing `inc`):

```powershell
cargo build --release --features bodymix
```

The DLL and optional external voice packs are not included. For installation, caveats, original tattoo removal and test results, see [BODYMIX-INTEGRATED.md](BODYMIX-INTEGRATED.md). The merged build has been compiled and tested offline; live testing of this merged build, other runners, and cross-restart tattoo persistence is still pending. Keep a separate manual save.

Play the game with **any story character in place of Lucia or Jason**: their own face, body, hair and outfits, with the protagonist's moves, phone, missions and cutscenes unchanged.

**New in 3.1.1: fixes for the reports since 3.0.**
- **The mod no longer stays off at random on VODKA 0.9.2.** The game now keeps extra copies of itself in memory, and the mod sometimes picked one of those. It now skips them and finds the real game.
- **Vicki's voice finds your game folder by itself**, also on a launcher install and on Larp More Better. No more hand-made `vicki-voice.ini`.
- **The menu key is now Page Up.** F5 is also the on-foot key on VODKA and Hustler. Your old F5 moves over once; any key can still be picked on the **Menu key** row, and RB + D-pad Right still works on a pad.
- **An old copy can no longer take over.** If two copies of the mod are found, only one runs, and the menu says which file to delete. The installers turn old copies off for you.
- **Other voice mods:** if a separate voice mod (`vicki-voice.dll`, `mandy-voice.dll`) is in the mods folder, the built-in voice stays off so the two never collide.

**From 3.1: Hustler support.** The same one file also works in **Hustler**. Use **`Install for Hustler.cmd`**: it puts the mod in `bin\mods\` and turns mods on in Hustler's `START.cmd`, which has them off by default.

**From 3.0: the wardrobe update.**
- **Instant wardrobe:** after you switch character in the menu, the game's wardrobe, clothes shops, barber and body armour work on the new character right away. No more save and load.
- **Outfits per character:** every character keeps their own clothes, hair and saved outfits. Switch from Vicki to Mandy to Roxy and back, and each one comes back dressed as you left her, even after you save and load.

It is **one file you drop in**. It works with **VODKA**, **Larp More Better** and **Hustler**, and has its own menu on **Page Up** (or a key of your choice).

![Lucia playing as Vicki in a story scene, with the menu open](images/vicki-story-scene-with-menu-2.3.jpg)

**Works with:** the Xbox version of the game, **1.0.2.1** only. No game files are included; you need your own copy.

**VODKA** is a separate project; get it at https://github.com/skuza-oss/vodka

**Larp More Better** is a separate project too; get it at https://github.com/larp-more-better/larp-more-better

**Hustler** is a separate project too, by CoinTosser.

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

## Vicki's voice

While Lucia plays as Vicki, Lucia's lines are spoken in **Vicki's voice**, in gameplay and in the cutscenes (211 scenes). It is built into the mod file, which is why the file is about 800 MB. Turn it on or off with **Vicki voice** in Lucia's card in the menu. Lucia's grunts and breaths are not in Vicki's voice yet, and some cutscene lines are still in Lucia's voice.

The voice finds your game folder by itself. If it ever can't (the log then says `GAMEDIR not found`), set `game_dir` in `protagonist-swap.ini` to the folder that holds `pack\story000\story000.rpf`.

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

Download **`protagonist-swap.dll`** and the three installers from the **Releases** page. Close the game, then:

| Runtime | Put `protagonist-swap.dll` into |
|---|---|
| **VODKA** | `mods\` next to `vodka.exe` |
| **Larp More Better** | `mods\` in the main folder (the one with `bin\`), or `bin\mods\` |
| **Hustler** | `bin\mods\` next to `hustler.exe`, and take the line `set "LARP_NO_MODS=1"` out of `START.cmd` |

Or put the DLL next to **`Install for VODKA.cmd`** / **`Install for Larp More Better.cmd`** / **`Install for Hustler.cmd`** and drag your runtime's folder onto the installer. It copies the file to the right place and keeps your old one as `protagonist-swap.dll.before-3.1.1`. It also turns off any other copy of the mod it finds there (renamed to `.old-copy`). The Hustler installer also turns mods on in `START.cmd` and keeps the original as `START.cmd.before-protagonist-swap`.

**Updating from an earlier version:** install the same way; your settings and saves carry over. Keep only one `protagonist-swap.dll`. If you picked an extra mods folder in the VODKA launcher (Mods tab), VODKA loads mods from there **first**, so delete any old copy there too. If the menu gets stuck, close the game, delete `protagonist-swap.ini` in your `mods` folder and start again.

Do **not** use it together with The Vicki Mod or with Menyoo's "Wear Appearance Mode": they change the protagonists' look in the same places.

## How to use it

1. **Start the game and load your save.**
2. **Press Page Up** (Xbox controller: RB + D-pad Right) and choose who **Lucia plays as** and who **Jason plays as**: Left/Right steps through the main cast, and **Enter** (or A) opens the pictures of everyone, with a search. They change at once.
3. **Dress them.** Use the game's wardrobe, clothes shops and barber right away, or pick one of the character's own outfits on the **Outfit** row in the menu.
4. **Switch freely.** Every character keeps what they wore, also through a save and load. The outfits are kept in the `protagonist-swap-wardrobe` folder next to the mod file.

Good to know:

- **Continue loads the autosave.** A manual save made just before quitting is not what Continue opens; pick it under Load Game.
- **The pictures on the character switch screen (RB)** update by themselves a few seconds after a switch.
- **Going back to Lucia or Jason:** set them to herself or himself in the menu.

## Their own body

Set **Body** to the character's own in the menu, then **save and load**, and they play on their own skeleton: their own height and proportions. The game still treats them as Lucia or Jason. With their own body, dress them from the **Outfit** row in the menu; the game's wardrobe is not used. This is still very experimental.

## Moves

The **Moves** row picks how the protagonist fights: their own moves, the other protagonist's, or, with their own body, the character's own. It applies after a load.

## Swap places

Set **Swap places** to **On** in the menu and the game's own copy of the character you play as is shown as Lucia (or Jason) instead, so nobody is doubled in scenes. It shows the next time the game brings that character in.

## The menu

Lucia and Jason each have a card. Up/Down choose a row, Left/Right change it, Page Up (or your menu key) closes it. The line at the bottom says what the row you are on does.

- **Lucia plays as** / **Jason plays as**: the character, or Herself / Himself. **Enter** (or A) opens the grid of everyone, with the game's own portraits for the main characters and initials for the rest.
- **Outfit**: that character's own outfit, from 0. Vicki has one more after her last, **Base skin**.
- **Wardrobe**: **On**, clothes from the game's wardrobe and shops go on the character; **Off**, the character stays in the outfit above.
- **Vicki voice** (Lucia's card, when she plays as Vicki): On or Off.
- **Body**, **Moves**, **Swap places**, **Mod** and **Menu key**.

Your choices are kept in `protagonist-swap.ini` next to the mod file.

## Removing the mod

A save made as another character keeps that character's clothes as the protagonist's outfit. Before removing the mod: open the menu, set Lucia and Jason to themselves, save the game, load that save once, dress them at the wardrobe if anything looks off, **save again**, quit. Then delete the mod file. A one-press **Clean up for removal** is coming.

## Known issues

- **Clothes the swapped character wears from the start are not "owned"**, so saving an outfit made of them at the wardrobe says "Not all clothes are owned".
- **Larp More Better has had less play than VODKA, and Hustler the least.**
- **The saved-outfit list at the wardrobe** is shared between characters; what each one wears is kept per character.
- **Right after a switch,** the previous character's clothes can show for a moment before the right ones go back on.
- **Most of the 312 characters have not been tried.**
- **Jason's side is less tested than Lucia's.**

## Coming next

- **Every NPC in the game** in the character list, not just the story characters.
- **Clean up for removal:** one press in the menu puts Lucia and Jason back to normal in your save.

## Reporting a problem

Send `protagonist-swap.log` (next to the mod file): it says which version loaded and from where, whether the mod found the game and placed its hooks, and every switch and dress. For the voice, also send `vicki-voice.log`.

## Licence, source and credits

The code is GPL-3.0-or-later (see `LICENSE`). The complete source is in `source\`. The licence covers the code only; it gives no rights to any game audio or voices.

- The hook mechanism is ported from Darner (`callhook`, by TrustNo1 and Darner's contributors).
- Everything else is this mod's own code.
