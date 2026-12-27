# Generated names and text

---

**Generated names and text** are names, descriptions and lines of dialogue that a program makes during play instead of a writer making each one by hand. Two methods are common in games. A Markov chain learns from a list of real words or names how often each letter follows the letters before it, and then strings letters together with the same frequencies, so its output sounds like the list without copying it. A text grammar, such as the Tracery tool by Kate Compton, expands a template by replacing symbols with phrases chosen at random from lists that an author writes.

Generated text can produce words that a game would not want to show. No Man's Sky names every planet that a player discovers and uses a filter against offensive names, which its developers did not expect to catch everything. Simple word filters have the opposite problem and block harmless words that contain a listed one.

**Contents**

- 1 Markov chains
  - 1.1 Shannon's approximations
  - 1.2 Order and copying
- 2 Text grammars
- 3 Filtering offensive output
- 4 See also
- 5 References

## Markov chains

### Shannon's approximations

Claude Shannon showed the method in his 1948 paper "A Mathematical Theory of Communication". He built a series of approximations to English with an alphabet of 26 letters and a space.[1] In the zero-order approximation, every symbol is independent and equally likely, and the result is a string of random letters. In the first-order approximation, the symbols are still independent but appear with the frequencies of English letters.[1]

In the second-order approximation, each letter depends on the one before it, with the frequencies of English letter pairs, and in the third-order approximation each letter depends on the two before it. Shannon produced these by hand: he opened a book at random, picked a letter, read forward until that letter appeared again and wrote down the letter that followed it, and repeated the process.[1] He noted that the samples became more like English at each step, and that they kept reasonable structure over about twice the span of letters used to build them.[1]

### Order and copying

Daniel Jurafsky and James H. Martin describe the same idea for words in their textbook on language processing. An n-gram model estimates the chance of the next item from the n minus one items before it, which is the Markov assumption, and it learns the chances by counting pairs or longer runs in a training text and dividing by the count of what came first.[2] To generate text, the model picks each next item at random with those chances and stops when it picks the end marker.[2]

A longer context gives more coherent output, but the model then starts to copy its training text. In the textbook's samples trained on Shakespeare, the sentences from single words have no coherence, those from pairs have some local sense, and those from runs of four look too much like Shakespeare: one phrase comes straight from King John.[2] The authors explain this by the small size of the corpus, about 885,000 words, which leaves so few known continuations that after "It cannot be" only six words are possible.[2]

## Text grammars

Kate Compton, Ben Kybartas and Michael Mateas presented Tracery in 2015 as a tool for authors who may not see themselves as programmers, such as writers of interactive fiction, makers of bots and game makers.[3] A Tracery grammar is a structure in the JSON format that maps each symbol to a set of rules. A symbol is written between hash marks, such as `#animal#`, and the engine replaces it with one of its rules, which may hold more symbols, until only plain text is left.[3] Because plain text is the default, an author can start from an ordinary sentence and replace its words with symbols one at a time.[3]

Modifiers change a symbol after it expands. The built-in ones add an article, make a word plural, add an "-ing" or "-ed" ending or capitalize it, and authors can write their own.[3] A rule can also write new rules into the grammar while it runs. Each symbol keeps a stack of rule sets, so a change applies only inside the part of the text being built, and in this way a character's name chosen once can stay the same through a whole story.[3]

The authors list limits of the tool. Tracery holds no knowledge of the world beyond the symbols and rules that the author writes, it does not handle cause and effect in a story, and one game built with it needed a separate layer to keep its world state consistent.[3] By the time of the paper, users of George Buckenham's site Cheap Bots Done Quick, which posts text from Tracery grammars to Twitter, had made at least 135 bots.[3]

## Filtering offensive output

No Man's Sky generates a name for each new planet that a player discovers. Most of the names sound like nonsense, but some can be rude.[4] During the game's live demonstration at Sony's press conference at E3 2015, Sean Murray of Hello Games feared that it would land on a planet with a vulgar name. Hello Games had added a filter against offensive names, but Destructoid reported that it was not perfect, and that Murray expected some names to get through at launch and planned to deal with them as they appeared.[4]

Filters that match words can also block innocent text. In Elite Dangerous, the filter on ship names turned "Hello, World!" into asterisks followed by "oWorld", because "hell" and "hello" had been put on its list, and a player had to rename a ship called "Moby Richard".[5] Frontier Developments said that the words had been added by a bug in an update of April 11, 2017, and removed them in an update on April 25, 2017; the filter stayed in place.[5]

## See also

- [[Seeded randomness|Background/Seeded randomness]]
- [[Seeded variety that stays good|Background/Seeded variety that stays good]]
- [[Gibberish voices|Background/Gibberish voices]]
- [[Text and fonts in games|Background/Text and fonts in games]]
- [[Constrained Markov models in music|Background/Constrained Markov models in music]]

## References

1. Shannon, C. E. (July 1948). ["A Mathematical Theory of Communication"](https://people.csail.mit.edu/dmoshkov/courses/codes/shannon1948.pdf). *The Bell System Technical Journal*. 27: 379–423, 623–656. Retrieved December 15, 2026.
2. Jurafsky, Daniel; Martin, James H. ["N-gram Language Models"](https://web.stanford.edu/~jurafsky/slp3/3.pdf). *Speech and Language Processing* (3rd edition draft). Stanford University. Retrieved December 15, 2026.
3. Compton, K.; Kybartas, B.; Mateas, M. (2015). ["Tracery: An Author-Focused Generative Text Tool"](https://doi.org/10.1007/978-3-319-27036-4_14). *Interactive Storytelling (ICIDS 2015)*. Lecture Notes in Computer Science. 9445: 154–161. doi:10.1007/978-3-319-27036-4_14.
4. Makedonski, Brett (June 17, 2015). ["No Man's Sky dev happy he didn't end up at 'Fuktown' at Sony conference"](https://destructoid.com/?p=190407). *Destructoid*. Retrieved December 15, 2026.
5. ["Elite: Dangerous' swear filter thought 'Hello' was a naughty word"](https://www.pcgamesn.com/elite-dangerous/elite-dangerous-ship-name-swear-filter). *PCGamesN*. June 22, 2017. Retrieved December 15, 2026.
