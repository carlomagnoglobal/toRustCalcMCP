# Matrices

```text
  > mat A[2,2] = {1, 2, 3, 4}
  > print det(A), A[1,0], A[[3]]
  -2 3 4
  > A * A
  mat [2,2] (4 elements, 4 nonzero):
    [0,0] = 7
    [0,1] = 10
    [1,0] = 15
    [1,1] = 22
  > A^-1 * A == (mat[2,2] = {1, 0, 0, 1})
  1

There are up to four dimensions, and an index range may start anywhere:

  > mat v[-1:1] = {5, 6, 7}; print v[-1], matmin(v, 1), matmax(v, 1), size(v)
  5 -1 1 3

  matdim(m)  matmin(m, d)  matmax(m, d)    dimensions and index bounds
  matsum(m)  mattrace(m)  mattrans(m)  inverse(m)
  matfill(m, value [, diagonal])           fill a variable in place
  dp(v, w)  cp(v, w)                       dot and cross products

A matrix may hold any values, matrices included: m[2][3].
```
