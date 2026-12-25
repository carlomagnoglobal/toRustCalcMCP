# remove

```text
remove(filename)
```

Delete file.

## Example

```text
> f = fopen("notes.txt", "w"); fclose(f)
> remove("notes.txt")
0
> exists("notes.txt")
0
```

`rhelp remove` shows this in `rcalc`; `help remove` shows calc's own text.

[All of them](README.md)
