# Objects

```text
An object type has named elements, and functions named after it say what
operators do.

  > obj point {x, y}
  > define point_add(a, b) { local obj point r; r.x = a.x + b.x; r.y = a.y + b.y; return r; }
  point_add(a,b) defined
  > define point_print(a) { print "(" : a.x : "," : a.y : ")" :; }
  point_print(a) defined
  > obj point p = {1, 2}; obj point q = {3, 4}
  > p + q
  (4,6)
  > s = p + q; print s.y
  6

Among the functions looked for are: _add _sub _neg _mul _div _mod _quo _pow _inv
_abs _norm _conj _scale _shift _round _int _frac _cmp _rel _test _sgn _print.
```
