# Lists

```text
  > x = list(10, 20, 30); x
  list (3 elements, 3 nonzero):
  	[[0]] = 10
  	[[1]] = 20
  	[[2]] = 30
  > print x[[0]], x[2], size(x)
  10 30 3
  > append(x, 40); push(x, 5); print x[0], x[4]
  5 40
  > print pop(x), remove(x), size(x)
  5 40 3

append and remove work at the end, push and pop at the start. insert and delete
work in the middle, and search finds a position:

  > insert(x, 1, 15); print x[1], search(x, 20), delete(x, 1), size(x)
  15 2 15 3

  head(x, n)  tail(x, n)  segment(x, from, to)
  join(x, y)  reverse(x)  sort(x)  makelist(n)
  select(x, "f")  count(x, "f")     elements for which f is true

  > print sum(sort(list(3, 1, 2))), avg(1, 2, 3, 6), max(4, 9, 2)
  6 3 9

Lists may hold any values, other lists included. This port also reads x[-1] as
the last element.
```
