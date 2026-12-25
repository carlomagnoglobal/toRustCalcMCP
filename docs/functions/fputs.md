# fputs

```text
fputs(fd,str)
```

Write string to file.

## Example

```text
> f = fopen("notes.txt", "w")
> fputs(f, "one\n", "two\n")
> fclose(f)
> fsize("notes.txt")
8
```

`rhelp fputs` shows this in `rcalc`; `help fputs` shows calc's own text.

[All of them](README.md)
