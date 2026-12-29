# Runs

Status: idea. Every game action starts with a real activity.

"Run" here means any recorded activity, not only running.

## Behaviour
- Before starting, the player picks two things:
  - **Run type:** Territory Run (capture hexes) or Trade Route Run (build a trade route instead).
  - **Activity:** running, walking, cycling, kick scooter, cross-country skiing, skateboard, inline skates. More can be added.
- The app records the GPS track, including offline.
- When the run ends, the track is uploaded and the server decides what it earned.

## Rules
- The server is authoritative. It checks that the data fits the chosen activity instead of guessing the activity from nothing. See [anti-cheat](anti-cheat.md).
- Harder activities earn more per kilometre.
- If the server isn't sure about the activity, the run earns the lower plausible rate. That is not a penalty.

## Proposed reward rates
Relative effort per kilometre. These are rough starting guesses, to be tuned with real test data.

| Activity | Rate per km |
|---|---|
| Running, cross-country skiing | 1.0 |
| Inline skates, kick scooter | 0.5 |
| Skateboard | 0.45 |
| Cycling | 0.35 |
| Walking | not decided |

Hexes need the same balance, because a cyclist crosses far more of them per hour. Proposal: a pass has a strength, so a run captures a hex at once and a bike ride needs about three passes.

## Rollout
1. Running, walking and cycling first.
2. Other activities can be selected, but earn a cautious rate until we have labelled recordings from test rides around Zlín.

## Open questions
- Minimum run length to count?
- What does walking earn?
- Are e-bikes and e-scooters banned, or a separate activity with a low rate?
- Which strategic role does each activity get? The board wants cyclists to do different things than runners.
