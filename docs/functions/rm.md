# rm

```text
rm(["-f",] name, ...)
```

Delete files; -f ignores missing ones.

## Example

```text
> f = fopen("notes.txt", "w"); fclose(f)
> rm("notes.txt")
> exists("notes.txt")
0
```

`rhelp rm` shows this in `rcalc`; `help rm` shows calc's own text.

[All of them](README.md)
