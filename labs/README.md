# Viterbi decoding with exact weights

Each initial, transition, and emission distribution has denominator 4. State zero has the larger initial probability, each state tends to persist, and each emits its own observation three times as often as the alternative. For a fixed length n, every joint path score has denominator 4^(2n), so integer numerator comparison performs exact MAP path selection. This is not a sum over hidden paths or a model trained on language data.

The recurrence keeps the best prefix for each ending state; future transitions depend on that state, not the earlier path. Equal-weight paths choose the lexicographically smallest state sequence by comparing their fixed-length binary encoding. A length cap of 16 keeps all numerators at or below 3^32. Production models usually use log scores and backpointer arrays instead.

```sh
python3 labs/viterbi.py
python3 labs/viterbi.py --test
rustc --edition=2021 -D warnings labs/viterbi.rs -o /tmp/fs-viterbi
/tmp/fs-viterbi
/tmp/fs-viterbi --test
```

The oracle enumerates all hidden sequences for every observation string of lengths 1–8, scoring each directly rather than reusing the dynamic recurrence. Try changing the last observation: compare the chosen final state with its most likely emission and ask when persistence wins.
