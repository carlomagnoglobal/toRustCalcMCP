# fwrite

```text
fwrite(fd,data)
```

Write bytes to file.

## Example

```text
> f = fopen("notes.txt", "w")
> fwrite(f, "abc")
3
> fclose(f)
```

`rhelp fwrite` shows this in `rcalc`.

[All of them](README.md)
