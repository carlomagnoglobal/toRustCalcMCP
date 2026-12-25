# blkcpy

```text
blkcpy(dst, src [,num [,dsi [,ssi]]])
```

Copy octets into a block.

## Example

```text
> A = blk(4) = {1, 2, 3, 4}; B = blk(4)
> blkcpy(B, A, 2)
> B
chunksize = 256, maxsize = 256, datalen = 6
	000000000102
```

`rhelp blkcpy` shows this in `rcalc`; `help blkcpy` shows calc's own text.

[All of them](README.md)
