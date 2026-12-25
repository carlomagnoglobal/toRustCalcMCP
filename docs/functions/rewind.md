# rewind

```text
rewind(fd)
```

Rewind file to beginning.

## Example

```text
> f = fopen("notes.txt", "w"); fputs(f, "abc"); fclose(f)
> f = fopen("notes.txt", "r"); c = fgetc(f)
> rewind(f); fgetc(f)
"a"
> fclose(f)
```

`rhelp rewind` shows this in `rcalc`; `help rewind` shows calc's own text.

[All of them](README.md)
