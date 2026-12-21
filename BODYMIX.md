# BodyMix Test 2.5

Experimental branch based on Sweet-Victory/protagonist-swap-mod Alpha 2.3, GPL-3.0-or-later.
The upstream prebuilt binaries in the repository do not contain these changes. Build from source with cargo build --release --locked. Run cargo test --release --locked --lib.
Test 1 through 2.4 commits were reconstructed from saved source snapshots. Version tags refer to BodyMix only.
MetaPed category reference for title 1.0.2.1: https://github.com/ACDevkit/Kerosene/blob/main/src/metaped.cpp

Use the configured menu key. For Mandy, Vicki, Bae-Luxe or Roxy choose Body = Theirs and enable Live Wardrobe. Let the actor settle before opening the shop. Look for protected head/eyes/upper/lower in protagonist-swap.log. A missing category can prevent the wardrobe change. Mandy retains her existing shared-parts fallback.
Keep Outfit carries recognized tops, jackets, bottoms, shoes, socks, hats, shades and hair accessories on character/body switches. Unknown items, ambiguous layers and unidentified variants are skipped. Keep Outfit and Hair options are session-only.
Hair = Barber leaves hair selection to the game. Default restores the learned hair for the chosen face. Keep Current carries the current style across switches. A named style requires wearing that character with their own hair earlier in this session. Learn each style using Theirs before mixing. Try a separate save and avoid saving mid-transition.
A named alternate body is an experimental mixed preview, not full native wardrobe mode. Visual switching keeps the existing skeleton until the game rebuilds the player. Fitting, hair, persistence, and readback in game are not verified. A pass indicates an allowed request, not successful rendering.
