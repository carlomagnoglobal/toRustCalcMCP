# Pointers

```text
& gives the address of a variable, an element or an octet, and * follows it:

  > x = 5; p = &x; *p = 6; x
  6
  > mat m[3] = {1, 2, 3}; q = &m[1]; print *q, isptr(q)
  2 2

A pointer to an octet can be moved, and two of them subtracted or compared:

  > b = blk(4); b[2] = 9; r = &b[0]; print *(r + 2) == 9, &b[3] - r
  1 3

Other addresses take no arithmetic: that gives the error E_INVALID_ADDR_OP, as in
calc after version 2.15.1.
```
