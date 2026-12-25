# Protection

```text
protect(x, status) limits what may be done with a variable, matrix element or
the like, and protect(x) returns the status. The bits, added together:

     1  nothing may be assigned to it      16  nothing may be copied into it
     2  its value may not change           32  its size may not change
     4  its type may not change            64  it may not be assigned from
     8  no error value may be stored      128  nothing may be copied from it

  > x = 5; protect(x, 1); y = (x = 6); print x, protect(x)
  5 1
  > protect(x, 0); x = 7; x
  7

A negative status removes its bits, and a third argument reaches that many levels
of elements down.
```
