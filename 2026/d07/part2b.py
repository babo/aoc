import re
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
    if a not in coord and b in coord:
        m = re_coord.match(line)
        assert m is not None
        x, y = coord[b]
        coord[a] = (x + int(m.group(1)), y + int(m.group(2)))


def reg3(k, a, b):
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


def sortier(rules):
    dist = {}
    between = {}
    seen = set()
    for index, params in rules.items():
        if len(params) == 1:
            seen.add(index)
            reg1(lines[index])
    last = len(coord)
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
                    reg3(*params)
                    seen.add(index)
                elif params[0] in coord and params[2] in coord:
                    assert params[1] not in between
                    between[params[1]] = (params[0], params[2])
                    reg3(*params)
                    seen.add(index)
                elif params[0] in coord and params[1] in coord:
                    assert params[2] not in between
                    between[params[2]] = (params[0], params[1])
                    reg3(*params)
                    seen.add(index)


def main():
    tk = {}
    tab = {}
    move = {}

    rules = get_rules(lines)
    sortier(rules)
    print(len(coord))

    for index, params in rules.items():
        match len(params):
            case 1:
                reg1(lines[index])
            case 2:
                a, b = params
                move[a] = [b] + move.get(a, [])
                move[b] = [a] + move.get(b, [])
                reg2(a, b, lines[index])
            case 3:
                k, a, b = params
                if k in tk:
                    tk[k].append((a, b))
                else:
                    tk[k] = [(a, b)]
                if a in tab:
                    tab[a].append(k)
                else:
                    tab[a] = [k]
                if b in tab:
                    tab[b].append(k)
                else:
                    tab[b] = [k]
                reg3(k, a, b)
    print(len(coord))


def triple2():
    midp = defaultdict(list)
    tab = defaultdict(list)
    dist = defaultdict(list)
    known = set()

    rules = get_rules(lines)
    sortier(rules)
    print(len(coord))

    for index, params in rules.items():
        match len(params):
            case 2:
                a, b = params
                dist[a].append(b)
                # dist[b].append(a)
            case 3:
                k, a, b = params
                midp[k].append((a, b))
                tab[a].append(k)
                tab[b].append(k)

    print(f"midpoint: {len(midp)} move: {len(dist)}, tab: {len(tab)}")

    def resolve(node: str, forbidden: set[str]) -> bool:
        if node in known:
            return True
        if node in forbidden:
            return False

        if node in dist:
            for x in dist[node]:
                if x not in known:
                    if resolve(x, forbidden.union({node})):
                        known.add(x)
                    else:
                        continue
                known.add(node)
                return True
        if node in tab:
            for a in tab[node]:
                if a not in known:
                    if not resolve(a, forbidden.union({node})):
                        known.add(a)
                    else:
                        continue
                known.add(node)
                return True
        if node in midp:
            for a, b in midp[node]:
                if a not in known:
                    if resolve(a, forbidden.union({node, b})):
                        known.add(a)
                    else:
                        continue
                if b not in known:
                    if resolve(b, forbidden.union({node, a})):
                        known.add(b)
                    else:
                        continue
                known.add(node)
                return True
        return False

    print(resolve("X", set()))
    print(len(known))


def triple():
    tk = {}
    tab = {}
    move = {}
    rindex = defaultdict(list)

    rules = get_rules(lines)
    sortier(rules)

    for index, params in rules.items():
        match len(params):
            case 1:
                reg1(lines[index])
                rindex[tuple(params)].append(index)
            case 2:
                rindex[tuple(params)].append(index)
                a, b = params
                move[a] = [b] + move.get(a, [])
                move[b] = [a] + move.get(b, [])
                reg2(a, b, lines[index])
            case 3:
                rindex[tuple(params)].append(index)
                k, a, b = params
                if k in tk:
                    tk[k].append((a, b))
                else:
                    tk[k] = [(a, b)]
                if a in tab:
                    tab[a].append(k)
                else:
                    tab[a] = [k]
                if b in tab:
                    tab[b].append(k)
                else:
                    tab[b] = [k]
                reg3(k, a, b)

    known = set()

    def resolve(node: str, forbidden: set[str]) -> bool:
        if node in known:
            return True
        if node in forbidden:
            return False

        if node in move:
            for x in move[node]:
                if x not in known:
                    if resolve(x, forbidden.union({node})):
                        known.add(x)
                    else:
                        continue
                # reg2(node, x)
                key = (node, x) if (node, x) in rindex else (x, node)
                for line in rindex[key]:
                    reg2(key[0], key[1], lines[line])
                known.add(node)
                return True
        if node in tab:
            for a in tab[node]:
                if a not in known:
                    if not resolve(a, forbidden.union({node})):
                        pass  # known.add(a)
                    else:
                        continue
                # known.add(node)
                return True
        if node in tk:
            for a, b in tk[node]:
                if a not in known:
                    if resolve(a, forbidden.union({node, b})):
                        known.add(a)
                    else:
                        continue
                if b not in known:
                    if resolve(b, forbidden.union({node, a})):
                        known.add(b)
                    else:
                        continue
                c1 = len(coord)
                print(c1)
                reg3(node, a, b)
                assert len(coord) > c1
                known.add(node)
                return True
        return False

    print(resolve("X", set()))
    print(len(coord), len(known), coord.get("X", "almas"))


if __name__ == "__main__":
    triple2()
