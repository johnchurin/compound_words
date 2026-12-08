## Compound Words
A compound word is composed of two small (stem) words. All three words must be valid American English words.
For this game, only closed compound words are used: no words with spaces or hyphens.
"Ice cream" is an open compound word and is not included in this game. Likewise, "mother-in-law" is not included 
because it uses hyphens and because it is composed of three stem words.
"Notebook" is a good compound word in this game: "note", "book", and "notebook" are the three words involved.
All words, stems and compound, are taken from the 50,000 most commone American English words,
### Objective
The game will hide one of the stem words leaving the player to guess the hidden stem word.
In many cases, there will be more than one compound word that can be made from a single stem word. 
For example, "bank-, con-, foot-, key-, -book, -books, -pad, -pads, -paper, -worthy" all use the stewm word "note" 
to make compound words: "banknote, connote, footnote, etc" The player must guess the hidden stem word that makes a 
valid compound word from all of the visible stem words.
As seen in the example, stem words can be either a prefix or a suffix. The dash is where the hidden stem word goes to 
make a compound word.
### Play
When the user presses the play button, a random entry is selected and the visible prefixes/suffixes are displayed. 
Also displayed is a list of the hidden stem word(s) with underscores in place of the actual letters. A "hint" button is also
displayed next to each hidden stem word.

Each time the hint button is pressed during play, one letter of the corresponding hidden stem word is revealed.

The player can type into a separate "guess" field with a corresponding "Guess" button. 
If the player's guess matches one of the hidden stem words, that stem word is revealed and it's corresponding 
compound words are displayed next to the newly revealed hidden stem word.

If the guess does not match a hidden stem word, then it is added to a list of misses. In either case, the guess field 
is cleared when the Guess button is pressed.

The player can hover over any displayed word (a guess, a visible stem word or a visible compound word), to get a brief 
definition of that word.

### Layout

#### Player presses play button
`[Play]`

#### A random entry is displayed along with hidden stems
`[Play] -CASE, -CASES`


| Stem   | Hint   | Compound Words        |
|------  | -----  | --------------        |
 | _ _ _ _ _ | [Hint] | -- |
| _ _ _ _ _ _  | [Hint]  | --          |

`Guess: _ _ _ _ _ _ _ _ _ [Guess]`

| Missed Word(s) |
| ------------|
|  |

#### Player types "IMAGE" into guess field and presses guess
`[Play] -CASE, -CASES`


| Stem   | Hint   | Compound Words        |
|------  | -----  | --------------        |
| _ _ _ _ _ | [Hint] | -- |
| _ _ _ _ _ _  | [Hint]  | --          |

`Guess: I M A G E _ _ [Guess]`

| Missed Word(s) |
| ------------|
| IMAGE |

#### Hint button pressed on the first hidden stem word

`[Play] -CASE, -CASES`

| Stem   | Hint   | Compound Words        |
|------  | -----  | --------------        |
| B _ _ _ _ | [Hint] | --|
| _ _ _ _ _ _  | [Hint]  | --           |

`Guess: _ _ _ _ _ _ _ _ _ [Guess]`

| Missed Word(s) |
| ------------|
| IMAGE |

#### Player types "BRIEF" into guess field and presses guess
`[Play] -CASE, -CASES`


| Stem   | Hint   | Compound Words        |
|------  | -----  | --------------        |
| B R I E F | [Hint] | BRIEFCASE, BRIEFCASES|
| _ _ _ _ _ _  | [Hint]  |           |

`Guess: B R I E F _ _ _ _ [Guess]`

| Missed Word(s) |
| ------------|
| IMAGE |
