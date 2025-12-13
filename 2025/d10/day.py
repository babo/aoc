#!/usr/bin/env python3
import itertools
import math
import re
import sys

import numpy as np


def procy(maxi, limits):
    if sum(limits) < maxi:
        return
    n = len(limits)
    curr = []
    m = maxi
    for x in limits:
        c = min(m, x)
        m -= c
        curr.append(c)
    yield list(curr)
    while True:
        lr = 0
        ra = 0
        for p in range(n - 1, -1, -1):
            if curr[p] != 0:
                if lr != 0:
                    curr[p] -= 1
                    # print(f"-> {curr}")
                    ra = p
                    break
                else:
                    curr[p] = 0
            lr += limits[p]
        else:
            break

        m = maxi
        for p in range(n):
            if curr[p] != 0:
                m -= curr[p]
                continue
            if p > ra:
                c = min(m, limits[p])
                m -= c
                curr[p] = c
        if sum(curr) == maxi:
            yield list(curr)
        else:
            seen = False
            for p in range(n - 1, -1, -1):
                if curr[p] != 0:
                    if not seen:
                        curr[p] = 0
                        seen = True
                    else:
                        curr[p] -= 1
                        break
            if sum(curr) == 0:
                break


def isolve(buttons, joltage):
    b = np.asarray(buttons)
    # if np.linalg.det(b) == 0:
    j = np.array(joltage)
    x = np.linalg.solve(b, j)
    w = [int(y) if y >= 0 and math.floor(y) == y else sys.maxsize for y in x.tolist()]
    return w


count = {}


def display(buttons, joltage):
    for i, jv in enumerate(joltage):
        b = ", ".join([f"{x:3}" for x in buttons[i]])
        print(f"{b} => {jv}")


def solve4(buttons, joltage):
    origb = list(buttons)
    nj = len(joltage)
    nb = len(buttons)

    buttons = [[1 if j in b else 0 for b in buttons] for j in range(nj)]

    print(f"Kind: {nb - nj}")
    display(buttons, joltage)

    match nb - nj:
        case -2:
            return solve1(origb, joltage)
        case -1:
            return solve1(origb, joltage)
        case 0:
            try:
                w = isolve(buttons, joltage)
                if max(w) != sys.maxsize:
                    return sum(w)
            except np.linalg.LinAlgError as e:
                print(e)
        case 1:
            fb = None
            mini = None
            m = sys.maxsize
            for bi in range(nb):
                fb = [[x[1] for x in enumerate(b) if x[0] != bi] for b in buttons]
                order = sorted(
                    [([x[0] for x in enumerate(fb[j]) if x[1]], j) for j in range(nj)],
                    key=lambda x: x[0][0] if x[0] else 100,
                    reverse=False,
                )
                order = [x[1] for x in order]
                a = np.asarray([fb[x] for x in order])
                if np.linalg.det(a) != 0:
                    mini = min(
                        [
                            (joltage[j], j) if buttons[j][bi] else (sys.maxsize, j)
                            for j in range(nj)
                        ]
                    )[0]
                    print(f"Mini: {mini} {bi}")
                    display(fb, joltage)

                    for bv in range(mini + 1):
                        subs = [
                            jv - buttons[j][bi] * bv for j, jv in enumerate(joltage)
                        ]
                        b = np.array([subs[x] for x in order])
                        x = np.linalg.solve(a, b)
                        v = [
                            int(y) if y >= 0 and math.floor(y) == y else sys.maxsize
                            for y in x.tolist()
                        ]
                        m = min(m, bv + sum(v))
            if m != sys.maxsize:
                return m
        case 2:
            m = sys.maxsize
            for omit in itertools.combinations(range(nb), 2):
                fb = [[x[1] for x in enumerate(b) if x[0] not in omit] for b in buttons]
                order = sorted(
                    [([x[0] for x in enumerate(fb[j]) if x[1]], j) for j in range(nj)],
                    key=lambda x: x[0][0] if x[0] else 400,
                    reverse=False,
                )
                order = [x[1] for x in order]
                a = np.asarray([fb[x] for x in order])
                if abs(np.linalg.det(a)) > 1e-3:
                    m1 = min(
                        [
                            (joltage[j], j) if buttons[j][omit[0]] else (sys.maxsize, j)
                            for j in range(nj)
                        ]
                    )[0]
                    m2 = min(
                        [
                            (joltage[j], j) if buttons[j][omit[1]] else (sys.maxsize, j)
                            for j in range(nj)
                        ]
                    )[0]

                    for b1 in range(m1 + 1):
                        for b2 in range(m2 + 1):
                            subs = [
                                jv - buttons[j][omit[0]] * b1 - buttons[j][omit[1]] * b2
                                for j, jv in enumerate(joltage)
                            ]
                            b = np.array([subs[x] for x in order])
                            x = np.linalg.solve(a, b)
                            v = [
                                int(y) if y >= 0 and math.floor(y) == y else sys.maxsize
                                for y in x.tolist()
                            ]
                            m = min(m, b1 + b2 + sum(v))
            if m != sys.maxsize:
                return m
        case 3:
            m = sys.maxsize
            for omit in itertools.combinations(range(nb), 3):
                fb = [[x[1] for x in enumerate(b) if x[0] not in omit] for b in buttons]
                order = sorted(
                    [([x[0] for x in enumerate(fb[j]) if x[1]], j) for j in range(nj)],
                    key=lambda x: x[0][0] if x[0] else 400,
                    reverse=False,
                )
                order = [x[1] for x in order]
                a = np.asarray([fb[x] for x in order])
                if abs(np.linalg.det(a)) > 1e-3:
                    m1 = min(
                        [
                            (joltage[j], j) if buttons[j][omit[0]] else (sys.maxsize, j)
                            for j in range(nj)
                        ]
                    )[0]
                    m2 = min(
                        [
                            (joltage[j], j) if buttons[j][omit[1]] else (sys.maxsize, j)
                            for j in range(nj)
                        ]
                    )[0]
                    m3 = min(
                        [
                            (joltage[j], j) if buttons[j][omit[2]] else (sys.maxsize, j)
                            for j in range(nj)
                        ]
                    )[0]

                    for b1 in range(m1 + 1):
                        for b2 in range(m2 + 1):
                            for b3 in range(m3 + 1):
                                subs = [
                                    jv
                                    - buttons[j][omit[0]] * b1
                                    - buttons[j][omit[1]] * b2
                                    - buttons[j][omit[2]] * b3
                                    for j, jv in enumerate(joltage)
                                ]
                                b = np.array([subs[x] for x in order])
                                x = np.linalg.solve(a, b)
                                v = [
                                    int(y)
                                    if y >= 0 and math.floor(y) == y
                                    else sys.maxsize
                                    for y in x.tolist()
                                ]
                                m = min(m, b1 + b2 + b3 + sum(v))
            if m != sys.maxsize:
                return m

    print("--------!!!!------")
    return solve1(origb, joltage)


def stats():
    for k in sorted(count):
        print(k, count[k])


cache = dict()


def solve1(buttons, joltage, step=0, prev_min=sys.maxsize):
    # print(joltage)
    assert min(joltage) >= 0
    ck = ",".join([str(j) for j in joltage])
    if sum(joltage) == 0:
        cache[ck] = 0
        return step
    if ck in cache:
        c = cache[ck]
        return step + c if c != sys.maxsize else c

    avoid = set([x[0] for x in enumerate(joltage) if x[1] == 0])
    mpos, mini = min([x for x in enumerate(joltage) if x[1] > 0], key=lambda x: x[1])
    active = [b for b in buttons if mpos in b and len(avoid.intersection(b)) == 0]
    limits = [min([joltage[x] for x in a]) for a in active]

    rtv = sys.maxsize
    if len(active) != 0 and sum(limits) >= mini and step + mini < prev_min:
        for w in procy(mini, limits):
            reduced = list(joltage)
            for wb in zip(w, active):
                for b in wb[1]:
                    reduced[b] -= wb[0]
            r = solve1(buttons, reduced, step + mini, min(rtv, prev_min))
            rtv = min(rtv, r)

    cache[ck] = rtv - step if rtv != sys.maxsize else rtv
    return rtv


def fproc(fname):
    joltage_r = re.compile(r"^.+\s\{([\,0-9]+)\}$")
    rtv = 0
    with open(fname) as fd:
        for i, line in enumerate(fd.readlines()):
            buttons = [[int(n) for n in x[1:-1].split(",")] for x in line.split()[1:-1]]
            buttons.sort(key=lambda b: min(b), reverse=True)
            m = joltage_r.match(line)
            assert m
            joltage = [int(x) for x in m.group(1).split(",")]
            print(i + 1, line.strip())
            # r = solve1(buttons, joltage)
            r = solve4(buttons, joltage)
            cache.clear()
            rtv += r
            print(f"{r} -> ({rtv})")
    print(rtv)
    # stats()


def main():
    fproc(sys.argv[1] if len(sys.argv) > 1 else "input")


if __name__ == "__main__":
    main()
