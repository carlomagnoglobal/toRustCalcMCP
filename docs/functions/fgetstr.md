# fgetstr

```text
fgetstr(fd)
```

Next line without newline (null at EOF).

## Example

```text
> f = fopen("notes.txt", "w"); fputstr(f, "one", "two"); fclose(f)
> f = fopen("notes.txt", "r")
> fgetstr(f)
"one"
> fclose(f)
```

`rhelp fgetstr` shows this in `rcalc`; `help fgetstr` shows calc's own text.

[All of them](README.md)
