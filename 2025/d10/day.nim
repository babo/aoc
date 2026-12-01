import std/cmdline
import std/strutils
import std/strformat
import std/tables
import std/hashes

from std/assertions import assert
from std/algorithm import Descending, sorted
from std/math import sum
from std/sequtils import filter, foldl, map, toSeq, repeat, zip
from std/sets import contains, disjoint, HashSet, intersection, items, toHashSet, len

iterator dist(num: int, limits: seq[int]): seq[int] {.closure.} =
  var n = len(limits)
  if num == 0 or n == 0 or sum(limits) < num:
    return
  var
    m = num
    mul = 1
    curr: seq[int] = @[]

  for i in 1..9:
    if mini % i == 0:
    mul = i

  for x in limits:
    curr.add(min(m, x))
    m -= min(m, x)
  yield curr

  while true:
    var
      cont = n
      available = 0
    for i in countdown(n-1, 0):
      if curr[i] != 0:
        if available != 0:
          curr[i] -= 1
          cont = i
          break
        else:
          curr[i] = 0
      available += limits[i]
    if cont == n:
      break

    var ns = num
    for i in 0..n-1:
      if curr[i] != 0:
        ns -= curr[i]
      elif i > cont:
        curr[i] = min(ns, limits[i])
        ns -= curr[i]
    if sum(curr) == num:
      yield curr
    else:
      var seen = false
      for i in countdown(n-1, 0):
        if curr[i] != 0:
          if not seen:
            seen = true
            curr[i] = 0
          else:
            curr[i] -= 1
            break
      if sum(curr) == 0:
        break

let error_val = high(int)
var cache = initTable[seq[int], int]()

proc solve2(buttons: seq[HashSet[int]], joltage: seq[int]): int =
  let
    n = len(joltage)
    maxi = sorted(joltage, Descending)[0]
    # mini = sorted(filter(joltage, proc(x: int): bool = x != 0))[0]
    limits = buttons.map(proc(act: HashSet[int]): int =
      let
        m = toSeq(act).map(proc(b: int): int = joltage[b])
        v = filter(m, proc(x: int): bool = x > 0)
      if len(v) > 0: min(v) else: 0)
    applied = buttons.map(proc(b: HashSet[int]): seq[int] =
      toSeq(0..<n).map(proc(j: int): int =
        if b.contains(j): 1 else: 0))

  var
    rtv, d, m = error_val
    best: seq[int]

  for weights in dist(maxi, limits):
    var reduced = repeat(0, n)
    for i in 0..<len(weights):
      for j in 0..<n:
        reduced[j] += applied[i][j] * weights[i]
    d = sum(zip(joltage, reduced).map(proc(ab:(int, int)): int =
      if ab[1] > ab[0]: 10000 else: ab[0] - ab[1]))
    if d < m:
      m = d
      best = reduced
      rtv = sum(weights)
      echo fmt"    {d} {rtv} {weights} => {best}"
      if d == 0:
        return rtv

  if rtv != 0 and rtv != error_val:
    let
      nj = zip(joltage, best).map(proc(ab: (int, int)): int = ab[0] - ab[1])
    if min(nj) >= 0 and max(nj) > 0:
      echo fmt"    >>> {nj}"
      let r = solve2(buttons, nj)
      return if r != error_val: rtv + r else: rtv

  echo fmt"Failed {maxi} {limits} {joltage} {best}"
  error_val


proc solve(buttons: seq[HashSet[int]], joltage: seq[int], step: int=0, prev_min=error_val): int =
  assert(min(joltage) >= 0, "Must be over 0")
  if sum(joltage) == 0:
    cache[joltage] = 0
  if cache.contains(joltage):
    let c = cache.getOrDefault(joltage)
    return if c != error_val: step + c else: c

  let
    marked = zip(toSeq(0..<len(joltage)), joltage)
    avoid = toHashSet(filter(marked, proc(x: (int, int)): bool = x[1] == 0).map(proc(x: (int, int)): int = x[0]))
    valid = sorted(filter(marked, proc(x: (int, int)): bool = x[1] != 0), proc(a, b: (int, int)): int = cmp(a[1], b[1]))
    mpos = valid[0][0]
    mini = valid[0][1]
    active = filter(buttons, proc(act: HashSet[int]): bool = act.contains(mpos) and avoid.disjoint(act))
    limits = active.map(proc(act: HashSet[int]): int = min(toSeq(act).map(proc(b: int): int = joltage[b])))

  var rtv = error_val
  if step+mini < prev_min and len(active) != 0 and sum(limits) >= mini:
    for weights in dist(mini, limits):
      var reduced = toSeq(joltage)
      for wb in zip(weights, active):
        for b in wb[1]:
          reduced[b] -= wb[0]
      rtv = min(rtv, solve(buttons, reduced, step+mini, min(rtv, prev_min)))

  cache[joltage] = if rtv != error_val: rtv - step else: rtv
  return rtv

proc main(): void =
  let fname = if paramCount() > 0: paramStr(1) else: "input"

  var
    idx = 1
    total = 0
  for line in lines(fname):
    echo fmt"{idx} {line}"
    let parts = split(line)
    var jols = parts[^1]
    jols.removePrefix('{')
    jols.removeSuffix('}')
    let joltage = jols.split(',').map(parseInt)
    var buttons: seq[HashSet[int]] = newSeq[HashSet[int]](0)
    for p in parts[1 ..< ^1]:
      var b = p
      b.removePrefix('(')
      b.removeSuffix(')')
      buttons.add(toHashSet(b.split(',').map(parseInt)))
    cache.clear()
    let steps = solve(buttons, joltage)
    if steps != error_val:
      total += steps
    idx += 1
    echo fmt"-> {steps} ({total})"
  echo fmt"Total: {total}"

main()
