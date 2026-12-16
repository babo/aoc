import re
from functools import cmp_to_key

with open("./input") as fp:
    lines = [line.strip() for line in fp if line]

re_coord = re.compile(r".+\s([+-]\d+),([+-]\d+)\s.+")


def get_rules():
    re_name = re.compile(r"([A-Z]+)")
    rules = {
        i: m
        for (i, line) in enumerate(lines)
        if (m := [w for w in line.split() if re_name.match(w)])
    }
    return rules


rules = get_rules()


def sortier():
    points = {}
    dist = {}
    between = {}
    seen = set()
    for index, params in rules.items():
        if len(params) == 1:
            assert params[0] not in points
            points[params[0]] = index
            seen.add(index)
    known = set(points.keys())
    last = 0
    while last < len(known):
        last = len(known)
        for index, params in rules.items():
            if index not in seen and len(params) == 2:
                if params[1] in known:
                    assert params[0] not in dist
                    dist[params[0]] = params[1]
                    known.add(params[0])
                    seen.add(index)
                elif params[0] in known:
                    assert params[1] not in dist
                    dist[params[1]] = params[0]
                    known.add(params[1])
                    seen.add(index)
        for index, params in rules.items():
            if index not in seen and len(params) == 3:
                if params[1] in known and params[2] in known:
                    assert params[0] not in between
                    between[params[0]] = (params[1], params[2])
                    known.add(params[0])
                    seen.add(index)
                elif params[0] in known and params[2] in known:
                    assert params[1] not in between
                    between[params[1]] = (params[0], params[2])
                    known.add(params[1])
                    seen.add(index)
                elif params[0] in known and params[1] in known:
                    assert params[2] not in between
                    between[params[2]] = (params[0], params[1])
                    known.add(params[2])
                    seen.add(index)
    print(len(known))
    return known


known = sortier()


def triple():
    tk = {}
    tab = {}
    move = {}
    for params in rules.values():
        match len(params):
            case 2:
                a, b = params
                move[a] = [b] + move.get(a, [])
                move[b] = [a] + move.get(b, [])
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

    print(f"tk: {len(tk)} move: {len(move)}, tab: {len(tab)}")

    def resolve(node: str, forbidden: set[str]) -> bool:
        if node in known:
            return True
        if node in forbidden:
            return False

        if node in move:
            if sum([1 for x in move[node] if x in known]) != 0:
                known.add(node)
                return True
            for x in move[node]:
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
                known.add(node)
                return True
        return False

    print(resolve("X", set()))
    print(len(known))


if __name__ == "__main__":
    triple()
