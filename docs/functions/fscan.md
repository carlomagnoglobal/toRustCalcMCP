# fscan

```text
fscan(fd, x, ...)
```

Read a line of a file and store the values it holds.

## Example

```text
> a = b = 0
> f = fopen("notes.txt", "w"); fputs(f, "3 4+5\n"); fclose(f)
> f = fopen("notes.txt", "r")
> fscan(f, a, b)
2
> print a, b
3 9
> fclose(f)
```

`rhelp fscan` shows this in `rcalc`; `help fscan` shows calc's own text.

[All of them](README.md)
