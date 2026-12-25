# blk

```text
blk([name,] [size [,chunk]])
```

Make a block of octets, or get one by its name.

## Example

```text
> B = blk(8)
> B[0] = 255
> B
chunksize = 256, maxsize = 256, datalen = 8
	ff00000000000000
```

`rhelp blk` shows this in `rcalc`; `help blk` shows calc's own text.

[All of them](README.md)
