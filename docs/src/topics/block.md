# Blocks

```text
A block is a row of octets that can grow.

  > b = blk(8); b[0] = 255; b[1] = 65; print size(b), b[0], b[1]
  8 255 65
  > copy("xyz", b, 0, 3, 4); print char(b[4]), char(b[6])
  x z
  > n = blk("store", 4); n[2] = 7; blk("store")[2]
  7

  blk([name,] length, chunk)    a new block, or a named one
  copy(from, to, from_at, count, to_at)
  blkcpy(to, from, count, to_at, from_at)
  blkfree(b)  blocks([n])  sizeof(b)
  config("blkbase"), config("blkfmt"), config("blkverbose"), config("blkmaxprint")
                                how a block shows
```
