# rename

```text
rename(old,new)
```

Rename file.

## Example

```text
> f = fopen("notes.txt", "w"); fclose(f)
> rename("notes.txt", "old.txt")
0
> exists("old.txt")
1
> rm("old.txt")
```

`rhelp rename` shows this in `rcalc`.

[All of them](README.md)
