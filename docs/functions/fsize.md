# fsize

```text
fsize(fd or name)
```

Size of a file in octets.

## Example

```text
> f = fopen("notes.txt", "w"); fputs(f, "abc"); fclose(f)
> fsize("notes.txt")
3
```

`rhelp fsize` shows this in `rcalc`; `help fsize` shows calc's own text.

[All of them](README.md)
