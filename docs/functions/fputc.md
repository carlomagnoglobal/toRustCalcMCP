# fputc

```text
fputc(fd,ch)
```

Write character to file.

## Example

```text
> f = fopen("notes.txt", "w")
> fputc(f, "A")
> fclose(f)
> fsize("notes.txt")
1
```

`rhelp fputc` shows this in `rcalc`; `help fputc` shows calc's own text.

[All of them](README.md)
