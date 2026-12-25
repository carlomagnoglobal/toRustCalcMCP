# fscanf

```text
fscanf(fd, fmt, x, ...)
```

Read a file by a format and store what it finds.

## Example

```text
> n = 0
> f = fopen("notes.txt", "w"); fputs(f, "age 42\n"); fclose(f)
> f = fopen("notes.txt", "r")
> fscanf(f, "age %d", n)
0
> n
0
> fclose(f)
```

`rhelp fscanf` shows this in `rcalc`; `help fscanf` shows calc's own text.

[All of them](README.md)
