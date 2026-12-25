# Associations

```text
An association finds a value by one or more keys of any type.

  > a = assoc(); a["pi"] = 3; a[2, "x"] = "two"
  > print a["pi"], a[2, "x"], size(a), isnull(a["none"])
  3 two 2 1
  > a
    assoc (2 elements):
    ["pi"] = 3
    [2,"x"] = "two"

a[[n]] is the element at position n, in calc's own order, and indices(a, n) its
keys. delete(a, key) removes one, and search(a, value) finds a position.
```
