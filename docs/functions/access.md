# access

```text
access(file [,mode])
```

Null if a file exists and allows mode, else an error.

## Example

```text
> f = fopen("notes.txt", "w"); fclose(f)
> isnull(access("notes.txt", "r"))
1
> iserror(access("missing.txt")) > 0
1
```

`rhelp access` shows this in `rcalc`; `help access` shows calc's own text.

[All of them](README.md)
