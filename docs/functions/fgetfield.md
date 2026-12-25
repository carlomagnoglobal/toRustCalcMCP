# fgetfield

```text
fgetfield(fd)
```

Next whitespace-delimited token (null at EOF).

## Example

```text
> f = fopen("notes.txt", "w"); fputs(f, "one two\n"); fclose(f)
> f = fopen("notes.txt", "r")
> fgetfield(f)
"one"
> fclose(f)
```

`rhelp fgetfield` shows this in `rcalc`; `help fgetfield` shows calc's own text.

[All of them](README.md)
