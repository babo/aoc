#!/usr/bin/env python3
from collections import defaultdict
from functools import reduce


def t1(input) -> int:
    nums = defaultdict()
    with open(input) as fd:
        for x in fd.readlines():
            if x[0].isdigit():
                n = int(x)
                nums[n] = nums.get(n, 0) + 1
    top = sorted(nums.items(), key=lambda x: x[1], reverse=True)[:3]
    print(top)
    return reduce(lambda a, b: a * b, [x[0] for x in top], 1)


def t2(input) -> int:
    nums = defaultdict()
    with open(input) as fd:
        for x in fd.readlines():
            if x[0].isdigit():
                n = int(x)
                nums[n] = nums.get(n, 0) + 1
    top = sorted(nums.items(), key=lambda x: x[1], reverse=False)[:3]
    print(top)
    return reduce(lambda a, b: a * b, [x[0] for x in top], 1)


def main():
    for fn in ("simple.txt", "input"):
        v = t1(fn)
        print(fn, v)
        v = t2(fn)
        print(fn, v)


if __name__ == "__main__":
    main()
