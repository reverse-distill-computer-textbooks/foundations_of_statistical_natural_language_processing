# Start here

An independent guide to Christopher D. Manning and Hinrich Schütze’s [*Foundations of Statistical Natural Language Processing*](https://mitpress.mit.edu/9780262133609/foundations-of-statistical-natural-language-processing/), MIT Press, 1999. The contents order follows the corrected fifth printing of the 1999 edition. Read alongside the [authors’ companion site](https://nlp.stanford.edu/fsnlp/).

## Competing explanations for the same words

A tagger must choose a sequence, not just a separate winner at each position. A locally plausible tag can make its neighbors less plausible. Track candidate scores by sentence position, and keep the predecessor that explains each best score.

![A Viterbi trellis considers multiple paths between two tags at each token position](../assets/trellis.svg)

## Viterbi lab

Recover the best state sequence for a two-state hidden Markov model and check it against complete path enumeration. The exact integer comparison in this small fixture is for teaching, not a large-model scoring strategy.

- [Python implementation](../labs/viterbi.py)
- [Rust implementation](../labs/viterbi.rs)
- [Lab instructions](../labs/README.md)
