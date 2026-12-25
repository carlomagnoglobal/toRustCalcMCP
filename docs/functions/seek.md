# seek

```text
seek(fd,offset)
```

Seek to position in file.

## Example

```text
> f = fopen("notes.txt", "w"); fputs(f, "abcdef"); fclose(f)
> f = fopen("notes.txt", "r")
> seek(f, 3); fgetc(f)
3
"d"
> fclose(f)
```

`rhelp seek` shows this in `rcalc`.

[All of them](README.md)
