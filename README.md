# Clacktose

Type three lines of random English words and see how fast you are.
Take as long as you like. The clock starts with your first keystroke and
stops on the last letter.

Clacktose runs offline in your terminal. It's written in Rust with Ratatui.

## Run it

From the repository root, run `cargo run --release --locked`.
You'll need at least 42 columns and 13 rows.

To install it, run `cargo install --path . --locked`. Then run `clacktose`
from anywhere. The word list lives inside the executable.
Run `clacktose --version` to check which version you have.

If the spinning Brie makes you dizzy, try `clacktose --lactose-free`.

## Take a test

1. Press Enter to see your page.
2. Follow the underline. A line under a blank means it's time to press Space.
3. Use Backspace to fix highlighted mistakes.
4. Type the last letter to see your results.
5. Press Enter for another go.

The bar tracks how much you've typed. If you resize the terminal,
the words stay the same. Press Tab for a fresh page.

Esc closes history or quits the app. Ctrl+C quits from any screen.

## Scoring

Every five correct characters count as one word. Spaces count too.
If you type 150 correct characters in 30 seconds, that's 60 WPM.

Fixing a typo restores your speed score. The original mistake still
counts towards your accuracy.

The Swiss cheese keyboard shows which letters gave you trouble.
If you hit T when the page said R, the hole goes on R.

| Mark | Result |
| --- | --- |
| Blank | No attempts |
| `·` | No misses |
| `◦` | Fewer than 10% missed |
| `○` | At least 10% missed |

You start at Babybel. Hit 100 WPM to earn Mature Cheddar.

| Minimum WPM | Rank |
| ---: | --- |
| 0 | Babybel |
| 20 | Brie |
| 40 | Gouda |
| 60 | Gruyere |
| 80 | Cheddar |
| 100 | Mature Cheddar |

## History

Press H on the welcome or results screen to see past scores.
Use the arrow keys to scroll. A star marks each time you beat your best WPM.

Clacktose saves the date, time, WPM and accuracy on your machine.
Your typing and the keyboard heatmap stay out of the history file.

| Platform | History file |
| --- | --- |
| Linux | `$XDG_DATA_HOME/clacktose/history.tsv`, usually `~/.local/share/clacktose/history.tsv` |
| macOS | `~/Library/Application Support/clacktose/history.tsv` |
| Windows | `%LOCALAPPDATA%\clacktose\history.tsv` |

## Licence

Clacktose uses the [Zero-Clause BSD licence](LICENSE). Its dependencies
keep their own licences.
