#!/usr/bin/env python3


def main():
    with open("input") as fd:
        m1, m2 = 0, 0
        for line in fd.readlines():
            m1 = max(m1, len(line.split()[0]) - 2)
            m2 = len(line.split()) - 2
        print(m1, m2)


if __name__ == "__main__":
    main()
