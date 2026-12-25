# matfill

```text
matfill(m, v [,d])
```

Fill a matrix with v, and its diagonal with d.

## Example

```text
> mat M[2,2]
> matfill(M, 7),;
> M

mat [2,2] (4 elements, 4 nonzero):
  [0,0] = 7
  [0,1] = 7
  [1,0] = 7
  [1,1] = 7

```

`rhelp matfill` shows this in `rcalc`; `help matfill` shows calc's own text.

[All of them](README.md)
