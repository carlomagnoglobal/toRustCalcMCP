# mat

```text
mat name[size, ...] [= {values}]
```

Make a matrix.

## Example

```text
> mat M[2,2] = {1, 2, 3, 4}
> M[1,0]
3
> M * M

mat [2,2] (4 elements, 4 nonzero):
  [0,0] = 7
  [0,1] = 10
  [1,0] = 15
  [1,1] = 22

```

`rhelp mat` shows this in `rcalc`; `help mat` shows calc's own text.

[All of them](README.md)
