# eof

```text
eof(fd)
```

Check if at end-of-file.

## Example

```text
> f = fopen("notes.txt", "w"); fclose(f)
> f = fopen("notes.txt", "r")
> fgetc(f); eof(f)
1
> fclose(f)
```

`rhelp eof` shows this in `rcalc`.

[All of them](README.md)
