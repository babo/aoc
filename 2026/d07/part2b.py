import re
import sys
from collections import defaultdict

with open("./input") as fp:
    lines = [line.strip() for line in fp if line]


coord = {}
re_coord = re.compile(r".+\s([+-]?\d+),([+-]?\d+)\b.*")
re_name = re.compile(r"([A-Z]+)")


def get_rules(lines):
    rules = {
        i: m
        for (i, line) in enumerate(lines)
        if (m := [w for w in line.split() if re_name.match(w)])
    }
    return rules


def reg1(line):
    name = [w for w in line.split() if re_name.match(w)]
    assert len(name) == 1
    m = re_coord.match(line)
    assert m is not None
    coord[name[0]] = (int(m.group(1)), int(m.group(2)))


def reg2(a, b, line):
    if a in coord and b not in coord:
        m = re_coord.match(line)
        assert m is not None
        x, y = coord[a]
        coord[b] = (x + int(m.group(1)), y + int(m.group(2)))
    elif a not in coord and b in coord:
        m = re_coord.match(line)
        assert m is not None
        x, y = coord[b]
        coord[a] = (x - int(m.group(1)), y - int(m.group(2)))
    else:
        assert False, "Nay"


def reg3(k, a, b, line):
    if not line.startswith(k):
        if line.startswith(a):
            k, a = a, k
        elif line.startswith(b):
            k, b = b, k
        else:
            assert False, "Heh?"
    if k not in coord and a in coord and b in coord:
        axy = coord[a]
        bxy = coord[b]
        coord[k] = ((axy[0] + bxy[0]) / 2, (axy[1] + bxy[1]) / 2)
    elif k in coord and a not in coord and b in coord:
        kxy = coord[k]
        bxy = coord[b]
        coord[a] = (2 * kxy[0] - bxy[0], 2 * kxy[1] - bxy[1])
    elif k in coord and a in coord and b not in coord:
        kxy = coord[k]
        axy = coord[a]
        coord[b] = (2 * kxy[0] - axy[0], 2 * kxy[1] - axy[1])
    else:
        assert False, "Yay"


def sortier(rules):
    dist = {}
    between = {}
    seen = set()
    for index, params in rules.items():
        if len(params) == 1:
            seen.add(index)
            reg1(lines[index])
    last = 0
    while last < len(coord):
        last = len(coord)
        for index, params in rules.items():
            if index not in seen and len(params) == 2:
                if params[1] in coord:
                    assert params[0] not in dist
                    dist[params[0]] = params[1]
                    reg2(params[0], params[1], lines[index])
                    seen.add(index)
                elif params[0] in coord:
                    assert params[1] not in dist
                    dist[params[1]] = params[0]
                    reg2(params[0], params[1], lines[index])
                    seen.add(index)
        for index, params in rules.items():
            if index not in seen and len(params) == 3:
                if params[1] in coord and params[2] in coord:
                    assert params[0] not in between
                    between[params[0]] = (params[1], params[2])
                    reg3(params[0], params[1], params[2], lines[index])
                    seen.add(index)
                elif params[0] in coord and params[2] in coord:
                    assert params[1] not in between
                    between[params[1]] = (params[0], params[2])
                    reg3(params[0], params[1], params[2], lines[index])
                    seen.add(index)
                elif params[0] in coord and params[1] in coord:
                    assert params[2] not in between
                    between[params[2]] = (params[0], params[1])
                    reg3(params[0], params[1], params[2], lines[index])
                    seen.add(index)


def main():
    dist = defaultdict(list)
    midp = defaultdict(list)
    known = set()

    rules = get_rules(lines)
    sortier(rules)

    for index, params in rules.items():
        match len(params):
            case 1:
                known.add(params[0])
            case 2:
                a, b = params
                dist[a].append((b, index))
                dist[b].append((a, index))
                if a in coord or b in coord:
                    known.add(a)
                    known.add(b)
            case 3:
                k, a, b = params
                midp[k].append((a, b, index))
                midp[a].append((k, b, index))
                midp[b].append((k, a, index))
                if sum([1 for x in params if x in coord]) >= 2:
                    known.add(k)
                    known.add(a)
                    known.add(b)

    print(f"midpoint: {len(midp)} move: {len(dist)} known: {len(known)}")

    def resolve(node: str, forbidden: set[str]) -> tuple[int, int] | None:
        if node in coord:
            print(node)
        if node in forbidden:
            return coord.get(node, None)

        if node in dist:
            if node not in known:
                for other, index in dist[node]:
                    if other not in known:
                        if c := resolve(other, forbidden.union({node})):
                            coord[other] = c
                            known.add(other)
                        else:
                            continue
                    known.add(node)
                    reg2(node, other, lines[index])
                    print(coord.get(node, "Oy"))
                    break
            if node in known:
                assert node in coord
                for other, index in dist[node]:
                    if other not in known:
                        known.add(other)
                        reg2(node, other, lines[index])
                        print(coord.get(other, "Oy"))
        if node in midp:
            if node not in known:
                for a, b, index in midp[node]:
                    if a not in known:
                        if c := resolve(a, forbidden.union({node, b})):
                            coord[a] = c
                            known.add(a)
                        else:
                            continue
                    if b not in known:
                        if c := resolve(b, forbidden.union({node, a})):
                            coord[b] = c
                            known.add(b)
                        else:
                            continue
                    known.add(node)
                    reg3(node, a, b, lines[index])
                    break
            if node in known:
                for a, b, index in midp[node]:
                    if a not in known and (c := resolve(a, forbidden.union({node, b}))):
                        coord[a] = c
                        known.add(a)
                    if b not in known and (c := resolve(b, forbidden.union({node, a}))):
                        coord[b] = c
                        known.add(b)
                    if (a in known) ^ (b in known):
                        known.add(a)
                        known.add(b)
                        reg3(node, a, b, lines[index])
        return coord.get(node, None)

    node = "X" if len(sys.argv) == 1 else sys.argv[1]
    print(node, resolve(node, set()))
    print(len(known), len(coord))


if __name__ == "__main__":
    main()
