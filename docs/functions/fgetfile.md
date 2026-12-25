# fgetfile

```text
fgetfile(fd)
```

Rest of the file from current position.

## Example

```text
> f = fopen("notes.txt", "w"); fputs(f, "one\ntwo\n"); fclose(f)
> f = fopen("notes.txt", "r")
> fgetfile(f)
"one
two
"
> fclose(f)
```

`rhelp fgetfile` shows this in `rcalc`; `help fgetfile` shows calc's own text.

[All of them](README.md)
