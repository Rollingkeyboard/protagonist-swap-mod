# Story Interaction Guard v1 (experimental)

Based on the wardrobe-slots branch. The observed bank mission accepts the
native Mandy wardrobe (35 worn pieces). A first focus action succeeds; the
next focus prompt does not respond. The available logs do not identify the
script task responsible for this, and a successful focus fix is not proven.

## Narrow changes

- The game-thread pickup loop previously called
  `_SET_PLAYER_CAN_PICKUP_HAT(..., TRUE)` even during a scripted activity.
  Suspend the optional write and nearby pickup scanning during a detected
  activity, unknown activity state, and the first two seconds after a return
  to free roam. Never write FALSE just to clear a script-owned permission.
- The existing one-second locomotion worker may briefly retain an active
  private group on a mission transition. A separate game-thread guard
  overrides that worker immediately; any private group is released via the
  existing callback, not by clearing a task or modifying a script state.
  The no-ViceHook worker fallback is unchanged.
- The focus diagnostic is read-only. It samples the SDK free-focus,
  scenario, item-task, still and player-playing queries if available;
  raw left/right trigger threshold readings are not a mapped focus input.
  Optional native watchers count the local player's script target queries,
  successful target queries, and interactive-focus-preset disables (if
  installed). Counters are cumulative; they do not identify the mission
  target or prove whether a script-specific focus task succeeded.
- Each state-change/heartbeat log also reads the current donor record,
  identity/brawl and the five existing combat/interaction compatibility
  fields against the original lead, plus the locomotion applied/restored
  counters. No new memory offsets have been inferred.

Activity codes: 0 unknown, 1 settling, 2 scripted, 3 stable free roam.
A native state of -1 means unavailable. Watch mask 1 = target query,
2 = preset disable. No forced focus, native task reset, or identity writes.
Mandy Voice, own-body configuration, existing wardrobe and dialogue paths,
and save data are unchanged.

## Test plan

1. Exit the game, back up the current DLL, and load the experimental DLL.
2. Keep Own Body on, Mandy selected and the same voice. Restart the bank
   checkpoint before the first focus target. Do the first and second targets.
3. Check `Story Interaction:` in protagonist-swap.log around both attempts.
   Verify activity=2 and hatOverride=suspended; verify locomotion block=true.
   Compare script counters, focus/scenario/item-task and record reads.
4. If still blocked, disable only native_locomotion in the INI while the game
   is closed; retry from the checkpoint. If necessary, test the original
   Lucia model as a control. Do not simultaneously change both variables.

The unit tests exercise unknown/mission/settling transitions and the
private movement group's guard. In-game native behavior needs a live test.