# cp

```text
cp(a, b)
```

Cross product of two matrices with 3 elements.

```text
cp("from", "to")
```

Copy a file; gives its size in octets.

## Example

```text
> mat A[3] = {1, 0, 0}; mat B[3] = {0, 1, 0}
> cp(A, B)

mat [3] (3 elements, 1 nonzero):
  [0] = 0
  [1] = 0
  [2] = 1

> f = fopen("notes.txt", "w"); fputs(f, "abc"); fclose(f)
> cp("notes.txt", "copy.txt")
3
> rm("copy.txt")
```

`rhelp cp` shows this in `rcalc`; `help cp` shows calc's own text.

[All of them](README.md)
