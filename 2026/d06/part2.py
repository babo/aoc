def read_input(data: str) -> dict[int, list[int]]:
    rtv = {}
    for line in data.splitlines():
        if not line.strip():
            continue
        parts = line.strip().split("-")
        head = int(parts[0])
        neighbours = [int(x) for x in parts[1].split(",")]
        if not head in rtv:
            rtv[head] = neighbours
        else:
            rtv[head] += neighbours
        for x in neighbours:
            if x in rtv:
                rtv[x].append(head)
            else:
                rtv[x] = [head]
    return rtv


def solve(input: str, goal: int, base: list[tuple[int, int]], osi: int) -> str | None:
    points = read_input(input)
    cat = (set(), set(), set())
    for k, v in points.items():
        cat[len(v) - 2].add(k)
    width = 1 + len(cat[1]) // 4
    w = width

    def walk(p: int, width: int, member: set[int], seen: set[int], accu: list[int]):
        if p in seen:
            return
        seen.add(p)
        for x in points[p]:
            if x not in seen and x in member:
                accu.append(x)
                if len(accu) >= width:
                    break
                walk(x, w, member, seen, accu)

    origo = sorted(cat[0])[osi]
    s = {origo}
    m1 = cat[1]
    m2 = cat[1]
    m1.update(cat[0])
    m2.update(cat[0])

    coord = {origo: (0, 0)}
    print(f"O: {origo}")
    while True:
        s.add(origo)
        offset = width - w
        coord[origo] = (offset, offset)
        candidates = [x for x in points[origo] if not x in s]
        if len(candidates) < 2:
            print("*" * 28)
            break
        if candidates[0] in m1:
            ph, pv = candidates[0], candidates[1]
        else:
            pv, ph = candidates[0], candidates[1]

        h, v = [], []
        walk(ph, w, m1, s, h)
        walk(pv, w, m2, s, v)

        for i, p in enumerate(h):
            coord[p] = (offset + i + 2, offset)
        for i, p in enumerate(v):
            coord[p] = (offset, offset + i + 2)
        coord[ph] = (offset + 1, offset)
        coord[pv] = (offset, offset + 1)

        nh = [x for x in points[ph] if x not in s]
        if len(nh) == 0:
            break
        origo = nh[0]
        h = set(h)
        v = set(v)
        m1, m2 = set(), set()
        for k in points:
            if k not in s:
                if set(points[k]).intersection(h):
                    m1.add(k)
                if set(points[k]).intersection(v):
                    m2.add(k)

        if origo in m1:
            m1.remove(origo)
        if origo in m2:
            m2.remove(origo)
        w -= 1

    assert len(points) == len(s)

    for x in [1, 2, 3]:
        print(x, coord[x], base[x - 1])
    print(coord[goal])
    solution = set()
    for i, b in enumerate(base):
        x = b[0] - coord[i + 1][0] + coord[goal][0]
        y = b[1] - coord[i + 1][1] + coord[goal][1]
        print(f"{i + 1} => {x},{y}")
        solution.add((x, y))
    if len(solution) == 1:
        return solution.pop()


def main():
    mini = """7-8
    6-9,8
    1-4,6
    5-7,6,2
    9-2,4
    3-1
    8-3"""

    with open("./input") as fd:
        data = fd.read()

    ref1 = [(11, 20), (10, 22), (12, 20)]
    for i in range(4):
        if r := solve(mini, 7, ref1, i):
            print(f"Solution: {r}")
            break

    ref2 = [(47, 30), (29, 59), (56, 35)]
    for i in range(4):
        if r := solve(data, 2026, ref2, i):
            print(f"Solution: {r}")
            break


if __name__ == "__main__":
    main()
