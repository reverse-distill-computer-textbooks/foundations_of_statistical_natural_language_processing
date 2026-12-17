"""Two-state, binary HMM with exact integer products (length <= 16)."""
from itertools import product
import sys

INIT = [3, 1]
TRANS = [[3, 1], [1, 3]]
EMIT = [[3, 1], [1, 3]]


def decode(obs):
    if not 1 <= len(obs) <= 16 or any(o not in (0, 1) for o in obs):
        raise ValueError("expected 1–16 binary observations")
    row = [(INIT[s] * EMIT[s][obs[0]], s) for s in range(2)]
    for o in obs[1:]:
        row = [
            min((-score * TRANS[p][s] * EMIT[s][o], code * 2 + s)
                for p, (score, code) in enumerate(row))
            for s in range(2)
        ]
        row = [(-score, code) for score, code in row]
    return min(row, key=lambda it: (-it[0], it[1]))


def oracle(obs):
    best = None
    for states in product(range(2), repeat=len(obs)):
        score, code = (3 if states[0] == 0 else 1), 0
        for i, (s, o) in enumerate(zip(states, obs)):
            score *= 3 if s == o else 1
            if i:
                score *= 3 if s == states[i - 1] else 1
            code = 2 * code + s
        candidate = (-score, code)
        best = candidate if best is None else min(best, candidate)
    return (-best[0], best[1])


if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        count = 0
        for n in range(1, 9):
            for obs in product(range(2), repeat=n):
                assert decode(obs) == oracle(obs)
                count += 1
        print(f"passed {count} oracle cases")
    else:
        obs = [0, 0, 1, 1, 1, 0]
        score, code = decode(obs)
        print(f"path={code:0{len(obs)}b} numerator={score}")
