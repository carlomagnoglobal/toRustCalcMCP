# freopen

```text
freopen(fd,mode[,name])
```

Reuse a descriptor for a file.

## Example

```text
> f = fopen("notes.txt", "w"); fputs(f, "one\n")
> f = freopen(f, "r", "notes.txt")
> fgetline(f)
Error E_FGETLINE_1
> fclose(f)
Error E_FCLOSE_1
```

`rhelp freopen` shows this in `rcalc`; `help freopen` shows calc's own text.

[All of them](README.md)
