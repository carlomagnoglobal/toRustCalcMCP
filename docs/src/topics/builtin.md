# Builtin functions

```text
Every builtin of calc is here, together with this port's own. show builtin lists
them, and help NAME describes one. Some by subject:

  Rounding         appr round bround trunc btrunc int frac ceil floor cfappr cfsim
  Whole numbers    gcd lcm mod quo quomod pmod minv fact comb perm fib factor
                   isprime ptest nextprime prevprime nextcand prevcand jacobi
  Roots and logs   sqrt root isqrt iroot exp ln log log2 logn ilog ilog2 ilog10
  Trigonometry     sin cos tan cot sec csc and their inverses with a in front;
                   the same with h at the end; versin haversin exsec crd cas cis gd
  Angles           d2r r2d g2r r2g d2g g2d d2dms dms2d h2hms hms2h
  Complex          re im conj arg abs norm polar
  Bits             and or xor comp bit setbit highbit lowbit popcnt
  Strings          size strlen substr strcat strpos strscan strtoupper char ord
  Lists            list append push pop insert delete remove head tail segment
                   join sort reverse search rsearch makelist select count
  Matrices         mat det inverse mattrans mattrace matfill matsum dp cp
  Associations     assoc indices delete search
  Blocks           blk blkcpy blkfree blocks copy
  Files            fopen fclose fgets fgetline fprintf fputs fseek ftell files
  Random numbers   rand randbit srand random randombit srandom seed
  Hashing          sha1 hash
  Session          config display epsilon base errcount errmax eval protect

This port adds, among others:

  Statistics       mean median mode variance stdev cumsum
  Special          gamma lgamma erf erfc zeta j0 j1 y0 y1
  Strings          trim split replace lpad rpad title
  Lists            range unique zip flatten union intersection
  Hashing          md5 crc32
  System           hostname pid pwd platform exists mkdir
```
