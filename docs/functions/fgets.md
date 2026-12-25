# fgets

```text
fgets(fd)
```

Read line from file.

## Example

```text
> f = fopen("notes.txt", "w"); fputs(f, "one\ntwo\n"); fclose(f)
> f = fopen("notes.txt", "r")
> fgets(f)
"one
"
> fclose(f)
```

`rhelp fgets` shows this in `rcalc`; `help fgets` shows calc's own text.

[All of them](README.md)
