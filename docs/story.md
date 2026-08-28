# Story: The First Water

The protagonist is a curious young adult from Home Village, a settlement built
inside the ribs of an ancient machine. The residents know practical warnings—
never stand beneath the old lift, never wake the lower pumps—but nobody knows
who built the system or why it still hums.

## Opening

Mira, the village keeper, watches a fountain cough through a weakening channel.
She sends the protagonist beyond the east gate to the old maintenance station.
The player must walk there, approach Junction C, and inspect it. The panel
states the useful diagnosis in plain language: the junction is misaligned, it
currently feeds the Home Village overflow route, and it depends on the
filtration tower.

Repairing the junction clears the misalignment but does not start a new route.
The player must deliberately activate it. That action restores the machine's
original routing and sends water toward the Waterworks intake.

## Consequence

When the protagonist physically returns, the channel is drained and the
fountain is dry. Toma, the water steward, challenges them:

> You touched the junction, and now the village channel is dry. Was this your repair?

He gives the immediate objective: find where the water went, then bring a
reliable supply home. The lower route to Waterworks is not available before
this conversation.

## Waterworks

At the Waterworks, the player must speak with Sella before the Intake Cistern
can be inspected. She recognizes the newly restored incoming flow and explains
why Return Pump D matters. The pump's housing is damaged and starts disabled.
Repairing it alone does not produce water. Activating it as a separate action
starts a partial return supply toward the village. Speaking with Sella again
after activation acknowledges the new return pressure.

The slice ends with a visible animated return pipe, the village-water reaction
active again through the deterministic graph, and the objective:

> PARTIAL RETURN FLOW ACTIVE — the first circuit is stable.

The ending is hopeful rather than complete. The player has learned that every
repair is a choice in a living system; the wider World Machine remains ahead.

## State-reactive dialogue

Dialogue is concise and state-aware:

- Before the first repair, Mira describes the weakening supply.
- After the junction redirects the route, Mira describes the dry village and
  the flow toward Waterworks when the protagonist returns home.
- After first activation and the return home, Toma names the player's mistake
  and sends them to investigate.
- In Waterworks, Sella confirms that the route is now receiving water and
  explains why Return Pump D matters.
- After the second activation, Sella, the field notes, and the visible return
  line confirm that partial supply has begun.
- After the second activation, Mira also recognizes that the partial return has
  reached the village.

## Field log behavior

Saving is allowed while a dialogue panel is open. The conversation itself is a
transient presentation state, so loading that save resumes in the same room
with the story flags and world changes preserved but with dialogue closed.
