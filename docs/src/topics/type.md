# Types

```text
  null, number, complex, string, list, matrix, association, object, file,
  block, octet of a block, pointer, config state, hash state, random state,
  error value

  > print typeof(2), typeof("a"), typeof(list())
  number string list
  > print isnum(2), isstr("a"), islist(list()), ismat(3), isint(1/2)
  1 1 1 0 0
  > print size("four"), size(list(1, 2, 3)), size(12345)
  4 3 1

There are tests isassoc, isblk, isconfig, iserror, isfile, ishash, isident,
isnull, isobj, isptr, israndstate, isrand, isreal and issimple too.

calc's own types are described under: rhelp number, string, list, mat, assoc,
obj, file, block, pointer, error.
```
