# Clacktose

A 60 second typing test for the terminal, built in Rust with Ratatui.
A spinning wedge of ASCII Brie greets you. Each test shuffles a built-in
list of common English words. Clacktose works offline.

## Install

1. From the repository root, run `cargo install --path . --locked`.
2. Run `clacktose` in a terminal with at least 42 columns and 13 rows.

Run `clacktose --lactose-free` to keep the Brie still.

To try it without installing, run `cargo run --release --locked`.
You can also copy the executable from `target/release` to a directory on
your `PATH` after a release build. Use `clacktose.exe` on Windows.
The executable includes the word list.

## Take a test

1. Press Enter to show the words.
2. Type the highlighted character to start the clock.
3. Follow the cursor through the words. Include the space after each word,
   even at a line break.
4. Use Backspace to correct underlined mistakes.
5. Check your results after 60 seconds. Press Enter to try again.

Press Tab during a test to start over with fresh text.
Press Esc to quit or leave the history screen. Ctrl+C quits from any screen.

## Scoring

Five correct characters count as one word, including spaces.
For example, 250 correct characters in one minute gives you 50 WPM.

Accuracy measures the percentage of printable keystrokes that matched the
prompt. Backspace removes a character from your score. It leaves the
keystroke in your accuracy calculation.

The Swiss cheese keyboard shows the error rate for each expected letter.
A larger hole means more misses. Corrections still count.

| Mark | Result |
| --- | --- |
| Blank | No attempts |
| `·` | No misses |
| `◦` | Fewer than 10% missed |
| `○` | At least 10% missed |

Each completed test earns a cheese rank.

| Minimum WPM | Rank |
| ---: | --- |
| 0 | Babybel |
| 20 | Brie |
| 40 | Gouda |
| 60 | Gruyere |
| 80 | Cheddar |
| 100 | Mature Cheddar |

## History

Press H on the welcome or results screen. Use the arrow keys to scroll.
An asterisk marks each new personal best by WPM.

Clacktose saves the local time, WPM and accuracy for each completed test.
It keeps the text and individual key statistics in memory only.

| Platform | History file |
| --- | --- |
| Linux | `$XDG_DATA_HOME/clacktose/history.tsv`, usually `~/.local/share/clacktose/history.tsv` |
| macOS | `~/Library/Application Support/clacktose/history.tsv` |
| Windows | `%LOCALAPPDATA%\clacktose\history.tsv` |
