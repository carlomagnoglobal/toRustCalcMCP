# fseek

```text
fseek(fd,offset,whence)
```

Seek with whence (0=SET, 1=CUR, 2=END).

## Example

```text
> f = fopen("notes.txt", "w"); fputs(f, "abcdef"); fclose(f)
> f = fopen("notes.txt", "r")
> fseek(f, -2, 2); fgetc(f)
"e"
> fclose(f)
```

`rhelp fseek` shows this in `rcalc`; `help fseek` shows calc's own text.

[All of them](README.md)
