# Clack

Measure your typing speed in a 60 second terminal test. Each test shuffles
a built-in list of common English words. Clack runs offline and saves
no typing history.

## Install

Use Rust and Cargo to build Clack for your system.

1. From the repository root, run `cargo install --path . --locked`.
2. Run `clack` in a terminal with at least 42 columns and 13 rows.

To try it without installing, run `cargo run --release --locked`.

You can also copy the executable from `target/release` to a directory on
your `PATH` after a release build. Use `clack.exe` on Windows.
The executable includes the word list.

## Take a test

1. Type the highlighted character to start the clock.
2. Follow the cursor through the words. Include the space after each word,
   even at a line break.
3. Use Backspace to correct underlined mistakes.
4. Check your speed and accuracy after 60 seconds.
5. Press Enter to try again.

Press Tab for fresh text and a new timer. Press Esc or Ctrl+C to quit.

## Scoring

Five correct characters count as one word, including spaces.
For example, 250 correct characters in one minute gives you 50 WPM.

Accuracy measures the percentage of printable keystrokes that matched the
prompt. Backspace removes a character from your score. It leaves the
keystroke in your accuracy calculation.
