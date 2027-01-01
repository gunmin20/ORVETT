# Input

The native host installs Input before startup unless the game supplied it. For headless runs insert Input::default() in the world, then call press, release, move_to or scroll before stepping. Use physical KeyCode values (letters, digits, arrows, shift, space, enter and escape) and MouseButton. Text entry and gamepads are outside this version.

The held set drives pressed. Each transition is independently latched for Update and FixedUpdate. All systems in a stage see the same edges. The App clears that stage's changes after it runs. A tick-free frame retains pending fixed changes, and only the first catch-up tick sees them. Press and release within one interval can both be true. Repeated transitions coalesce. Inject before stepping to keep all observers consistent.

Mouse position and delta use physical pixels from the upper left. Wheel units are lines, with 40 physical pixels per line for pixel-based devices. Focus loss releases held buttons and forgets pointer history. Use Input::cursor_left when the cursor exits. This clears the absolute position and keeps motion and scroll queued for each stage. Re-entry starts a new baseline. Input::reset_pointer also clears queued motion and scroll. The host uses that reset when the window becomes occluded or zero-sized and again on restoration, because cursor events may arrive while hidden. Bind multiple buttons to a named ActionMap action and call active to test any held binding. Use unbind before replacing a mapping.

Run `cargo run -p orvett --features window --example keyboard_input` or `mouse_input` to inspect events. Run `cargo run -p orvett --features render --example interactive_shapes` to move with WASD or arrows, zoom with the wheel and exit with Escape.
