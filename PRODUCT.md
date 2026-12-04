# Pit Wall

What it is: an F1 strategy game where you are the strategist and only see the timing screen. Laps tick by live (2s each). You call the car in and choose soft, medium, hard or inter tyres. Races have rain with a radar warning, safety cars that make stops cheap, and rivals that cover undercuts and pick tyres by working out the fastest stint. Setup screen: race length, rival difficulty, starting tyre.

Code: `src/race.rs` is the whole simulation with no input or drawing, so it moves to the Miyoo unchanged. `src/main.rs` is the terminal front end (crossterm), with keys mapped to Flip buttons: arrows = D-pad, Enter/Space = A, Backspace/Esc = B, P = Start, Q = quit.

Where it is headed: a Miyoo Flip port (spruceOS Ports, aarch64 static binary, 640x480 screen) that swaps main.rs for an SDL2 front end, once SDL2 is agreed.
