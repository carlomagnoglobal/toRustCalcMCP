# Functions

499 in all, each with an example. [Commands](../commands/README.md).

Made by `tests/reference.rs`; do not edit.

| Usage | What it does |
|---|---|
| [`abs(x)`](abs.md) | absolute value |
| [`access(file [,mode])`](access.md) | null if a file exists and allows mode, else an error |
| [`acos(x [,eps])`](acos.md) | inverse cosine |
| [`acosh(x [,eps])`](acosh.md) | inverse hyperbolic cosine |
| [`acot(x [,eps])`](acot.md) | inverse cotangent |
| [`acoth(x [,eps])`](acoth.md) | inverse hyperbolic cotangent |
| [`acovercos(x [,eps])`](acovercos.md) | inverse covercosine: asin(x-1) |
| [`acoversin(x [,eps])`](acoversin.md) | inverse coversine: asin(1-x) |
| [`acrd(x [,eps])`](acrd.md) | inverse chord: 2*asin(x/2) |
| [`acsc(x [,eps])`](acsc.md) | inverse cosecant |
| [`acsch(x [,eps])`](acsch.md) | inverse hyperbolic cosecant |
| [`aexcsc(x [,eps])`](aexcsc.md) | inverse excosecant: acsc(x+1) |
| [`aexsec(x [,eps])`](aexsec.md) | inverse exsecant: asec(x+1) |
| [`agd(x [,eps])`](agd.md) | inverse Gudermannian function |
| [`ahacovercos(x [,eps])`](ahacovercos.md) | inverse hacovercosine: asin(2x-1) |
| [`ahacoversin(x [,eps])`](ahacoversin.md) | inverse hacoversine: asin(1-2x) |
| [`ahavercos(x [,eps])`](ahavercos.md) | inverse havercosine: acos(2x-1) |
| [`ahaversin(x [,eps])`](ahaversin.md) | inverse haversine: acos(1-2x) |
| [`and(x,y)`](and.md) | bitwise AND |
| [`append(list,x,...)`](append.md) | append items to list |
| [`appr(x[,eps[,mode]])`](appr.md) | multiple of eps near x, rounded per mode |
| [`arch()`](arch.md) | get CPU architecture |
| [`arg(z)`](arg.md) | argument (phase angle) of complex number |
| [`argv([n])`](argv.md) | argument n of the command line, or how many there are |
| [`asec(x [,eps])`](asec.md) | inverse secant |
| [`asech(x [,eps])`](asech.md) | inverse hyperbolic secant |
| [`asin(x [,eps])`](asin.md) | inverse sine |
| [`asinh(x [,eps])`](asinh.md) | inverse hyperbolic sine |
| [`assoc()`](assoc.md) | an empty association; its indices may be of any type |
| [`atan(x [,eps])`](atan.md) | inverse tangent |
| [`atan2(y,x [,eps])`](atan2.md) | two-argument inverse tangent |
| [`atanh(x [,eps])`](atanh.md) | inverse hyperbolic tangent |
| [`avercos(x [,eps])`](avercos.md) | inverse vercosine: acos(x-1) |
| [`aversin(x [,eps])`](aversin.md) | inverse versine: acos(1-x) |
| [`avg(x,...)`](avg.md) | average |
| [`base([ibase[,obase]])`](base.md) | get/set input and output base (2-36) |
| [`base2([b])`](base2.md) | read or set the second base that numbers are shown in, 0 for none |
| [`bernoulli(n)`](bernoulli.md) | Bernoulli number B_n |
| [`bin(x)`](bin.md) | format as binary |
| [`bit(x,n)`](bit.md) | is bit n set? (1 or 0) |
| [`blk([name,] [size [,chunk]])`](blk.md) | make a block of octets, or get one by its name |
| [`blkcpy(dst, src [,num [,dsi [,ssi]]])`](blkcpy.md) | copy octets into a block |
| [`blkfree(name)`](blkfree.md) | free the octets of a named block |
| [`blksize(b)`](blksize.md) | number of octets in a block |
| [`blocks([n])`](blocks.md) | number of named blocks, or the one with this number |
| [`bround(x[,places])`](bround.md) | round x to given number of binary places |
| [`btrunc(x[,places])`](btrunc.md) | truncate x to given number of binary places |
| [`calc_tty()`](calc_tty.md) | null on a terminal, else an error |
| [`calclevel()`](calclevel.md) | depth of running calculations |
| [`calcpath()`](calcpath.md) | search path of read |
| [`cas(x [,eps])`](cas.md) | cosine + sine |
| [`catalan(n)`](catalan.md) | Catalan number |
| [`cbrt(x)`](cbrt.md) | cube root |
| [`cd(path)`](cd.md) | change directory |
| [`ceil(x)`](ceil.md) | smallest integer >= x |
| [`cfappr(x[,maxd])`](cfappr.md) | continued fraction approximation |
| [`cfsim(x[,maxd])`](cfsim.md) | continued fraction simplification |
| [`char(x)`](char.md) | character for a code, or first char of string |
| [`chord(x [,eps])`](chord.md) | chord: 2 * sin(x/2) |
| [`chr(code)`](chr.md) | get character from ASCII code |
| [`cis(x [,eps])`](cis.md) | cos(x) + i*sin(x) (returns complex) |
| [`clz(x)`](clz.md) | count leading zeros of a 64-bit number |
| [`cmdbuf()`](cmdbuf.md) | the commands given on the command line |
| [`cmp(a,b)`](cmp.md) | compare values (-1/0/1) |
| [`cohaversin(x)`](cohaversin.md) | cohaversine: (1 - sin(x)) / 2 |
| [`comb(n,k)`](comb.md) | combinations |
| [`command(text)`](command.md) | run a command of the system |
| [`comp(x)`](comp.md) | bitwise complement |
| [`config(name[,val])`](config.md) | read or set a named config item |
| [`conj(x)`](conj.md) | complex conjugate |
| [`contains(list,value)`](contains.md) | check if list contains value |
| [`copy(src, dst [,ssi [,num [,dsi]]])`](copy.md) | copy elements, octets or characters into a list, matrix, block or string |
| [`cos(x [,eps])`](cos.md) | cosine (radians) |
| [`cosh(x [,eps])`](cosh.md) | hyperbolic cosine |
| [`cot(x [,eps])`](cot.md) | cotangent (radians) |
| [`coth(x [,eps])`](coth.md) | hyperbolic cotangent |
| [`count(h)`](count.md) | count key-value pairs in hash |
| [`count(list,value)`](count.md) | count occurrences of value |
| [`covercos(x [,eps])`](covercos.md) | covercosine: alias for covercosin |
| [`covercosin(x)`](covercosin.md) | covercosine: 1 + sin(x) |
| [`coversin(x [,eps])`](coversin.md) | coversine: 1 - sin(x) |
| [`cp(a, b)`](cp.md) | cross product of two matrices with 3 elements |
| [`cp("from", "to")`](cp.md) | copy a file; gives its size in octets |
| [`crc32(str)`](crc32.md) | CRC32 checksum (returns integer) |
| [`crd(x [,eps])`](crd.md) | chord: alias for chord |
| [`csc(x [,eps])`](csc.md) | cosecant (radians) |
| [`csch(x [,eps])`](csch.md) | hyperbolic cosecant |
| [`ctime()`](ctime.md) | the date and time as text |
| [`ctz(x)`](ctz.md) | count trailing zeros |
| [`cumsum(list)`](cumsum.md) | cumulative sum |
| [`custom([name [,args]])`](custom.md) | call a custom function (needs -C) |
| [`cvs(x)`](cvs.md) | coversine: alias for coversin |
| [`d2dm(x, d, m [,rnd])`](d2dm.md) | store x as degrees and minutes, and give x mod 360 |
| [`d2dms(x, d, m, s [,rnd])`](d2dms.md) | store x as degrees, minutes and seconds, and give x mod 360 |
| [`d2g(x)`](d2g.md) | degrees to gradians |
| [`d2r(x)`](d2r.md) | degrees to radians |
| [`debug(x)`](debug.md) | debug output to stderr |
| [`defined(name)`](defined.md) | check if variable exists |
| [`del(name)`](del.md) | delete a variable |
| [`delete(list, i)`](delete.md) | remove element i of a list and give it |
| [`den(x)`](den.md) | denominator |
| [`depth()`](depth.md) | how many values push(x) has put aside |
| [`det(m)`](det.md) | determinant of a square matrix |
| [`diff(list)`](diff.md) | consecutive differences |
| [`difference(set1,set2)`](difference.md) | set difference |
| [`digit(x,n[,base])`](digit.md) | digit of x at base^n place |
| [`digits(x[,base])`](digits.md) | number of digits (base 10 or specified) |
| [`display([n])`](display.md) | read or set displayed digits |
| [`dm2d(d,m)`](dm2d.md) | degrees+minutes to degrees |
| [`dms2d(d,m,s)`](dms2d.md) | degrees+minutes+seconds to degrees |
| [`dot(v1,v2)`](dot.md) | dot product of vectors |
| [`dp(a, b)`](dp.md) | dot product of two matrices |
| [`dump()`](dump.md) | dump all state (variables, config, stats) |
| [`e()`](e.md) | the number e |
| [`endswith(s,suffix)`](endswith.md) | check if string ends with suffix |
| [`env()`](env.md) | list environment variables as [name,value] pairs |
| [`eof(fd)`](eof.md) | check if at end-of-file |
| [`epsilon([e])`](epsilon.md) | read or set the largest error of results that are not exact |
| [`erf(x)`](erf.md) | error function |
| [`erfc(x)`](erfc.md) | complementary error function |
| [`errcount()`](errcount.md) | number of errors occurred |
| [`errmax([n])`](errmax.md) | read or set how many errors are allowed, -1 for no limit |
| [`errno([code])`](errno.md) | the last error number; with an argument, sets it |
| [`error([code])`](error.md) | an error value of this number |
| [`errsym(code)`](errsym.md) | symbol of an error number, or number of a symbol |
| [`estr(x)`](estr.md) | text that gives x when evaluated |
| [`euler(n)`](euler.md) | Euler number E_n |
| [`eval(str)`](eval.md) | evaluate string expression |
| [`excosec(x)`](excosec.md) | excosecant: csc(x) - 1 |
| [`excsc(x [,eps])`](excsc.md) | excosecant: alias for excosec |
| [`exists(filename)`](exists.md) | check if file exists (returns 1 or 0) |
| [`exp(x [,eps])`](exp.md) | e^x |
| [`exp10(x)`](exp10.md) | exponential base 10 (10^x) |
| [`exp2(x)`](exp2.md) | exponential base 2 (2^x) |
| [`expm1(x)`](expm1.md) | exp(x) - 1, accurate for small x |
| [`exsec(x [,eps])`](exsec.md) | exsecant: alias for exsecant |
| [`exsecant(x)`](exsecant.md) | exsecant: sec(x) - 1 |
| [`fact(n)`](fact.md) | factorial |
| [`factor(n[,limit[,err]])`](factor.md) | smallest prime factor up to limit, else 1 |
| [`factors(n)`](factors.md) | prime factorization (returns list) |
| [`fclose(fd)`](fclose.md) | close file |
| [`fcnt(x[,f])`](fcnt.md) | times f divides x, or count of set bits |
| [`feof(fd)`](feof.md) | 1 at end of file (alias for eof) |
| [`ferror(fd)`](ferror.md) | 1 if descriptor is in an error state |
| [`fflush(fd)`](fflush.md) | flush file buffer |
| [`fgetc(fd)`](fgetc.md) | read character from file |
| [`fgetfield(fd)`](fgetfield.md) | next whitespace-delimited token (null at EOF) |
| [`fgetfile(fd)`](fgetfile.md) | rest of the file from current position |
| [`fgetline(fd)`](fgetline.md) | read a line without its newline |
| [`fgets(fd)`](fgets.md) | read line from file |
| [`fgetstr(fd)`](fgetstr.md) | next line without newline (null at EOF) |
| [`fib(n)`](fib.md) | nth Fibonacci number |
| [`fileno(fd)`](fileno.md) | the number of an open file |
| [`files([fd])`](files.md) | open descriptors, or the filename of one |
| [`find(list,value)`](find.md) | find index of value (-1 if not found) |
| [`first(list)`](first.md) | get first item |
| [`flatten(list)`](flatten.md) | flatten nested lists |
| [`floor(x)`](floor.md) | largest integer <= x |
| [`fopen(filename,mode)`](fopen.md) | open file (mode: 'r', 'w', 'a') |
| [`forall(list, "f")`](forall.md) | call the function f on every element |
| [`format(fmt, x, ...)`](format.md) | text with each {} replaced by a value |
| [`fpathopen(name,mode[,path])`](fpathopen.md) | open searching a :-separated path list (default CALCPATH) |
| [`fprintf(fd,...)`](fprintf.md) | formatted write to file |
| [`fputc(fd,ch)`](fputc.md) | write character to file |
| [`fputs(fd,str)`](fputs.md) | write string to file |
| [`fputstr(fd,s,...)`](fputstr.md) | write strings, each ending in NUL |
| [`frac(x)`](frac.md) | fractional part |
| [`fread(fd,size)`](fread.md) | read bytes from file |
| [`free(x, ...)`](free.md) | make variables null |
| [`freebernoulli()`](freebernoulli.md) | forget the Bernoulli numbers kept |
| [`freeeuler()`](freeeuler.md) | accepted; no Euler numbers are kept |
| [`freeglobals()`](freeglobals.md) | free all global variables |
| [`freeredc()`](freeredc.md) | accepted; no REDC values are kept |
| [`freestatics()`](freestatics.md) | make the static variables of functions null |
| [`frem(x,y)`](frem.md) | x with all factors of y removed |
| [`freopen(fd,mode[,name])`](freopen.md) | reuse a descriptor for a file |
| [`fscan(fd, x, ...)`](fscan.md) | read a line of a file and store the values it holds |
| [`fscanf(fd, fmt, x, ...)`](fscanf.md) | read a file by a format and store what it finds |
| [`fseek(fd,offset,whence)`](fseek.md) | seek with whence (0=SET, 1=CUR, 2=END) |
| [`fsize(fd or name)`](fsize.md) | size of a file in octets |
| [`ftell(fd)`](ftell.md) | current file position (alias for tell) |
| [`fwrite(fd,data)`](fwrite.md) | write bytes to file |
| [`g2d(x)`](g2d.md) | gradians to degrees |
| [`g2gm(x, g, m [,rnd])`](g2gm.md) | store x as gradians and minutes, and give x mod 400 |
| [`g2gms(x, g, m, s [,rnd])`](g2gms.md) | store x as gradians, minutes and seconds, and give x mod 400 |
| [`g2r(x)`](g2r.md) | gradians to radians |
| [`gamma(x)`](gamma.md) | gamma function (generalized factorial) |
| [`gcd(x,y)`](gcd.md) | greatest common divisor |
| [`gcdrem(x,y)`](gcdrem.md) | remove from x all prime factors shared with y |
| [`gd(x [,eps])`](gd.md) | Gudermannian function |
| [`getenv(name)`](getenv.md) | get environment variable |
| [`getline()`](getline.md) | read line from stdin |
| [`getuid()`](getuid.md) | get user ID |
| [`gm2g(g,m)`](gm2g.md) | gradians+minutes to gradians |
| [`gmean(list)`](gmean.md) | geometric mean |
| [`gms2g(g,m,s)`](gms2g.md) | gradians+minutes+seconds to gradians |
| [`gray(x)`](gray.md) | convert to Gray code |
| [`h2hm(x, h, m [,rnd])`](h2hm.md) | store x as hours and minutes, and give x mod 24 |
| [`h2hms(x, h, m, s [,rnd])`](h2hms.md) | store x as hours, minutes and seconds, and give x mod 24 |
| [`hacovercos(x [,eps])`](hacovercos.md) | hacovercosine: (1 + sin(x)) / 2 |
| [`hacovercosin(x)`](hacovercosin.md) | hacovercosine: (1 + sin(x)) / 2 |
| [`hacoversin(x [,eps])`](hacoversin.md) | hacoversine: (1 - sin(x)) / 2 |
| [`hammingdist(x,y)`](hammingdist.md) | Hamming distance between two numbers |
| [`hash(x,...)`](hash.md) | stable hash of values |
| [`hav(x)`](hav.md) | haversine: alias for haversin |
| [`havercos(x [,eps])`](havercos.md) | havercosine: (1 + cos(x)) / 2 |
| [`haversin(x [,eps])`](haversin.md) | haversine: (1 - cos(x)) / 2 |
| [`head(list,n)`](head.md) | first n elements |
| [`hex(x)`](hex.md) | format as hexadecimal |
| [`highbit(x)`](highbit.md) | position of highest set bit |
| [`hm2h(h,m)`](hm2h.md) | hours+minutes to hours |
| [`hmean(x,...)`](hmean.md) | harmonic mean |
| [`hms2h(h,m,s)`](hms2h.md) | hours+minutes+seconds to hours |
| [`hnrmod(v, h, n, r)`](hnrmod.md) | v mod h*2^n+r, for r of -1, 0 or 1 |
| [`homedir()`](homedir.md) | get home directory path |
| [`hostname()`](hostname.md) | get system hostname |
| [`hypot(x,y [,eps])`](hypot.md) | sqrt(x^2 + y^2) |
| [`igray(x)`](igray.md) | convert from Gray code |
| [`ilog(x [,b])`](ilog.md) | integer log base b, or base e |
| [`ilog10(x)`](ilog10.md) | integer log base 10 |
| [`ilog2(x)`](ilog2.md) | integer log base 2 |
| [`ilogn(x,n)`](ilogn.md) | integer log base n |
| [`im(z)`](im.md) | imaginary part of complex number |
| [`index(haystack,needle)`](index.md) | find substring position (-1 if not found) |
| [`indices(x, n)`](indices.md) | list of the indices of the n-th element of a matrix or association |
| [`input(prompt)`](input.md) | read input with prompt |
| [`inputlevel()`](inputlevel.md) | depth of files and eval strings being read |
| [`insert(list, i, x, ...)`](insert.md) | insert values before element i of a list |
| [`int(x)`](int.md) | integer part |
| [`interp(xs,ys,x)`](interp.md) | linear interpolation |
| [`intersection(set1,set2)`](intersection.md) | set intersection |
| [`inverse(x)`](inverse.md) | inverse of a square matrix, or 1/x |
| [`iroot(x,n)`](iroot.md) | integer nth root |
| [`isalnum(s)`](isalnum.md) | is alphanumeric (1 or 0) |
| [`isalpha(s)`](isalpha.md) | is string all alphabetic? (1 or 0) |
| [`isascii(s)`](isascii.md) | 1 if s is all ASCII |
| [`isassoc(x)`](isassoc.md) | 1 if x is an associative array |
| [`isatty(fd)`](isatty.md) | 1 if descriptor is a terminal |
| [`isblk(x)`](isblk.md) | 1 if x is a block, 2 if it has a name, else 0 |
| [`iscntrl(s)`](iscntrl.md) | is control character (1 or 0) |
| [`isconfig(x)`](isconfig.md) | 1 if x is a saved configuration |
| [`isdefined(name)`](isdefined.md) | 1 builtin, 2 user function, 0 neither |
| [`isdigit(s)`](isdigit.md) | is string all digits? (1 or 0) |
| [`isdir(path)`](isdir.md) | check if path is directory (returns 1 or 0) |
| [`iserror(x)`](iserror.md) | the number of an error value, 0 for other values |
| [`iseven(x)`](iseven.md) | 1 if x is an even integer |
| [`isfile(x)`](isfile.md) | 1 if x is an open file descriptor |
| [`isgraph(s)`](isgraph.md) | is visible character (1 or 0) |
| [`ishash(x)`](ishash.md) | 2 for a SHA-1 state, else 0 |
| [`isident(m)`](isident.md) | 1 if m is an identity matrix |
| [`isinf(x)`](isinf.md) | is infinite? (always 0 for rationals) |
| [`isint(x)`](isint.md) | 1 if x is an integer |
| [`islist(x)`](islist.md) | 1 if x is a list |
| [`islower(s)`](islower.md) | is lowercase letter (1 or 0) |
| [`ismat(x)`](ismat.md) | 1 if x is a matrix |
| [`ismult(x,y)`](ismult.md) | 1 if x is an integer multiple of y |
| [`isnan(x)`](isnan.md) | is NaN? (always 0 for rationals) |
| [`isnull(x)`](isnull.md) | 1 if x is null |
| [`isnum(x)`](isnum.md) | 1 if x is a number (real or complex) |
| [`isobj(x)`](isobj.md) | 1 if x is an object made by obj |
| [`isobjtype(name)`](isobjtype.md) | 1 if there is an object type of this name |
| [`isoctet(x)`](isoctet.md) | 1 if x is an octet of a block |
| [`isodd(x)`](isodd.md) | 1 if x is an odd integer |
| [`ispow2(x)`](ispow2.md) | check if power of 2 |
| [`isprime(n)`](isprime.md) | is n prime? (1 or 0) |
| [`isprint(s)`](isprint.md) | is printable (1 or 0) |
| [`isptr(x)`](isptr.md) | 1 for an octet pointer, 2 for a value pointer, else 0 |
| [`ispunct(s)`](ispunct.md) | is punctuation (1 or 0) |
| [`isqrt(x)`](isqrt.md) | integer square root |
| [`isrand(x)`](isrand.md) | 1 if x is a state of rand() |
| [`israndom(x)`](israndom.md) | 1 if x is a state of random() |
| [`isreal(x)`](isreal.md) | 1 if x is a real number |
| [`isrel(x,y)`](isrel.md) | 1 if x and y are relatively prime |
| [`issimple(x)`](issimple.md) | 1 if x is a simple value (number/string/null) |
| [`isspace(s)`](isspace.md) | is string all whitespace? (1 or 0) |
| [`issq(x)`](issq.md) | 1 if x is a perfect square (rational) |
| [`isstr(x)`](isstr.md) | 1 if x is a string |
| [`istype(x,y)`](istype.md) | 1 if x and y have the same type |
| [`isupper(s)`](isupper.md) | is uppercase letter (1 or 0) |
| [`isxdigit(s)`](isxdigit.md) | is hex digit (1 or 0) |
| [`j0(x)`](j0.md) | Bessel function J0 |
| [`j1(x)`](j1.md) | Bessel function J1 |
| [`jacobi(a,n)`](jacobi.md) | Jacobi symbol (a\|n) |
| [`join(list, ...)`](join.md) | one list of the elements of several |
| [`join(assoc, sep)`](join.md) | the values of an association as text |
| [`last(list)`](last.md) | get last item |
| [`lcm(x,y)`](lcm.md) | least common multiple |
| [`lcmfact(n)`](lcmfact.md) | lcm of 1..n |
| [`lfactor(x[,count])`](lfactor.md) | small factor among count primes, or largest |
| [`lgamma(x)`](lgamma.md) | log-gamma function |
| [`links(name)`](links.md) | number of hard links to a file |
| [`list(x,...)`](list.md) | create a list from items |
| [`ln(x [,eps])`](ln.md) | natural logarithm |
| [`log(x [,eps])`](log.md) | base-10 logarithm |
| [`log1p(x)`](log1p.md) | log(1 + x), accurate for small x |
| [`log2(x [,eps])`](log2.md) | base-2 logarithm |
| [`logn(x,n [,eps])`](logn.md) | logarithm base n |
| [`lowbit(x)`](lowbit.md) | position of lowest set bit |
| [`lpad(s,width[,fill])`](lpad.md) | left pad string to width |
| [`lshift(x,n)`](lshift.md) | left shift by n bits |
| [`ltol(a[,eps])`](ltol.md) | leg-to-leg: sqrt(1 - a^2) |
| [`ltrim(s)`](ltrim.md) | trim whitespace from left |
| [`makelist(n)`](makelist.md) | list of n nulls |
| [`matdim(m)`](matdim.md) | number of dimensions of a matrix |
| [`matfill(m, v [,d])`](matfill.md) | fill a matrix with v, and its diagonal with d |
| [`matmax(m, d)`](matmax.md) | largest index of dimension d (1 is the first) |
| [`matmin(m, d)`](matmin.md) | smallest index of dimension d (1 is the first) |
| [`matmul(m1,m2)`](matmul.md) | matrix multiplication |
| [`matsum(m)`](matsum.md) | sum of the numbers in a matrix |
| [`mattrace(m)`](mattrace.md) | matrix trace (sum of diagonal) |
| [`mattrans(m)`](mattrans.md) | matrix transpose |
| [`max(x,...)`](max.md) | maximum |
| [`max(list)`](max.md) | find maximum value in list |
| [`md5(str)`](md5.md) | MD5 hash (returns hex string) |
| [`mean(list)`](mean.md) | arithmetic mean (average) |
| [`median(list)`](median.md) | median value |
| [`memread(b,offset,size)`](memread.md) | octets of a block as a string |
| [`memsize(x)`](memsize.md) | memory used to hold x |
| [`meq(a, b, m)`](meq.md) | 1 if a and b are equal mod m |
| [`min(x,...)`](min.md) | minimum |
| [`min(list)`](min.md) | find minimum value in list |
| [`minv(a,m)`](minv.md) | modular inverse of a mod m |
| [`mkdir(path)`](mkdir.md) | create directory (returns 0 on success) |
| [`mmin(x,m)`](mmin.md) | residue of x mod m with minimal absolute value |
| [`mne(a, b, m)`](mne.md) | 1 if a and b differ mod m |
| [`mod(x,y)`](mod.md) | modulus |
| [`mode(list)`](mode.md) | most common value |
| [`modify(list, "f")`](modify.md) | replace each element by f(element) |
| [`name(x)`](name.md) | name of a named block or open file |
| [`near(x, y [,eps])`](near.md) | -1, 0 or 1 as \|x-y\| is less than, equal to or greater than eps |
| [`newerror([text])`](newerror.md) | an error value with a number of its own for this text |
| [`nextcand(n[,count[,skip[,residue[,modulus]]]])`](nextcand.md) | next probable prime after n (optional residue mod modulus) |
| [`nextpow2(x)`](nextpow2.md) | next power of 2 |
| [`nextprime(n)`](nextprime.md) | next prime after n |
| [`norm(v)`](norm.md) | vector norm (magnitude) |
| [`null()`](null.md) | the null value |
| [`num(x)`](num.md) | numerator |
| [`oct(x)`](oct.md) | format as octal |
| [`or(x,y)`](or.md) | bitwise OR |
| [`ord(c)`](ord.md) | get ASCII code of character |
| [`param(n)`](param.md) | n-th argument of a function; param(0) counts them |
| [`peek(b,offset)`](peek.md) | one octet of a block |
| [`perm(n,k)`](perm.md) | permutations |
| [`pfact(n)`](pfact.md) | product of primes <= n (primorial) |
| [`pi([eps])`](pi.md) | the number pi |
| [`pid()`](pid.md) | get process ID |
| [`pix(n)`](pix.md) | number of primes <= n |
| [`places(x[,base])`](places.md) | digits after the point, -1 if infinite |
| [`platform()`](platform.md) | get OS platform name |
| [`pmod(x,n[,m])`](pmod.md) | x^n mod m; or x mod n in [0,n) |
| [`poke(b,offset,val)`](poke.md) | change one octet of a block |
| [`polar(r,theta[,eps])`](polar.md) | complex from polar coordinates |
| [`poly(a_n,...,a_0,x)`](poly.md) | polynomial evaluation (or poly(list,x)) |
| [`polyderiv(coeffs)`](polyderiv.md) | derivative of a polynomial, its constant term first |
| [`polygamma(n,x)`](polygamma.md) | polygamma function (nth derivative of log-gamma) |
| [`polyval(coeffs, x)`](polyval.md) | value of a polynomial, its constant term first |
| [`pop(list)`](pop.md) | remove the first element of a list and give it |
| [`popcnt(x)`](popcnt.md) | count set bits (alias for popcount) |
| [`popcount(x)`](popcount.md) | population count (set bits) |
| [`pow10(x)`](pow10.md) | alias for exp10 |
| [`power(x,y[,eps])`](power.md) | x^y computed to epsilon |
| [`prevcand(n[,count[,skip[,residue[,modulus]]]])`](prevcand.md) | previous probable prime before n (optional residue mod modulus) |
| [`prevpow2(x)`](prevpow2.md) | previous power of 2 |
| [`prevprime(n)`](prevprime.md) | previous prime before n |
| [`printf(fmt,...)`](printf.md) | formatted print |
| [`println(x,...)`](println.md) | print with newline |
| [`product(list)`](product.md) | multiply all numeric elements |
| [`prompt(x)`](prompt.md) | show x and read a line from the terminal |
| [`protect(x [,status [,depth]])`](protect.md) | the protection status of a variable, or change it |
| [`ptest(n [,count [,skip]])`](ptest.md) | 1 if n passes count tests for being prime, else 0 |
| [`push(list, x, ...)`](push.md) | insert values at the front of a list |
| [`putenv(name[,value])`](putenv.md) | set environment variable |
| [`puts(s)`](puts.md) | put string with newline |
| [`pwd()`](pwd.md) | get current working directory |
| [`quo(x,y)`](quo.md) | quotient (floor(x/y)) |
| [`quomod(x, y, q, r [,rnd])`](quomod.md) | store quotient and remainder; gives whether there is a remainder |
| [`r2d(x)`](r2d.md) | radians to degrees |
| [`r2g(x)`](r2g.md) | radians to gradians |
| [`rand([[min,] beyond])`](rand.md) | random integer, 64 bits unless limited |
| [`randbit([n])`](randbit.md) | n random bits, or 1 |
| [`randint(a,b)`](randint.md) | random integer in [a,b] |
| [`random([[min,] beyond])`](random.md) | random integer of a cryptographic generator, 64 bits unless limited |
| [`randombit([n])`](randombit.md) | integer of n random bits |
| [`randperm(n)`](randperm.md) | random permutation of 0..n-1 (returns list) |
| [`range(start,end[,step])`](range.md) | list of the numbers from start to end, both included |
| [`rc(n,m)`](rc.md) | residue class: reduce n modulo m |
| [`rcadd(a,b,m)`](rcadd.md) | residue addition: (a+b) mod m |
| [`rcdiv(a,b,m)`](rcdiv.md) | residue division: (a/b) mod m |
| [`rceq(a,b,m)`](rceq.md) | residue equality: check if a≡b (mod m) |
| [`rcin(x,m)`](rcin.md) | convert into REDC form: x*R mod m |
| [`rcinv(a,m)`](rcinv.md) | modular inverse of a mod m |
| [`rcmul(a,b,m)`](rcmul.md) | residue multiplication: (a*b) mod m |
| [`rcneg(a,m)`](rcneg.md) | residue negation: (-a) mod m |
| [`rcout(x,m)`](rcout.md) | convert out of REDC form: x/R mod m |
| [`rcpow(x,k,m)`](rcpow.md) | x^k within the REDC domain |
| [`rcsq(x,m)`](rcsq.md) | x^2 within the REDC domain |
| [`rcsub(a,b,m)`](rcsub.md) | residue subtraction: (a-b) mod m |
| [`re(z)`](re.md) | real part of complex number |
| [`rem(x,y)`](rem.md) | remainder (x - y*floor(x/y)) |
| [`remove(filename)`](remove.md) | delete file |
| [`rename(old,new)`](rename.md) | rename file |
| [`repeat(s,n)`](repeat.md) | repeat string n times |
| [`replace(s,old,new)`](replace.md) | replace all occurrences in string |
| [`reverse(list)`](reverse.md) | reverse list order |
| [`rewind(fd)`](rewind.md) | rewind file to beginning |
| [`rm(["-f",] name, ...)`](rm.md) | delete files; -f ignores missing ones |
| [`rms(list)`](rms.md) | root mean square |
| [`root(x,n)`](root.md) | nth root |
| [`round(x)`](round.md) | round to nearest integer |
| [`round(x[,places])`](round.md) | round to decimal places |
| [`rpad(s,width[,fill])`](rpad.md) | right pad string to width |
| [`rsearch(list,value[,start])`](rsearch.md) | index of last match, or null |
| [`rshift(x,n)`](rshift.md) | right shift by n bits |
| [`rsort(list)`](rsort.md) | sort list in descending order |
| [`rtrim(s)`](rtrim.md) | trim whitespace from right |
| [`runtime()`](runtime.md) | CPU time used, in seconds |
| [`saveval(x)`](saveval.md) | set whether values become . |
| [`scale(x, n)`](scale.md) | x * 2^n |
| [`scan(x, ...)`](scan.md) | read a line of standard input and store the values it holds |
| [`scanf(fmt, x, ...)`](scanf.md) | read standard input by a format and store what it finds |
| [`search(list,value[,start])`](search.md) | index of first match, or null |
| [`sec(x [,eps])`](sec.md) | secant (radians) |
| [`sech(x [,eps])`](sech.md) | hyperbolic secant |
| [`seed(s)`](seed.md) | set random seed |
| [`seek(fd,offset)`](seek.md) | seek to position in file |
| [`segment(list,start[,end])`](segment.md) | elements start..end inclusive (0-based) |
| [`select(list, "f")`](select.md) | the elements for which the function f is true |
| [`semiversin(x)`](semiversin.md) | semiversine: alias for haversin |
| [`setbit(s, n [,v])`](setbit.md) | set bit n of a string, or clear it when v is 0 |
| [`sgn(x)`](sgn.md) | sign: -1, 0, or 1 |
| [`sha1([h,] x...)`](sha1.md) | SHA-1 state; sha1(h) gives the number |
| [`sin(x [,eps])`](sin.md) | sine (radians) |
| [`sinh(x [,eps])`](sinh.md) | hyperbolic sine |
| [`size(list)`](size.md) | number of items in list |
| [`sizeof(x)`](sizeof.md) | get approximate size in bytes |
| [`sleep(s)`](sleep.md) | sleep for s seconds |
| [`slice(list,start[,end])`](slice.md) | the elements from start up to, not including, end |
| [`sort(list)`](sort.md) | sort list in ascending order |
| [`split(s,sep)`](split.md) | split string by separator into list |
| [`sprintf(fmt, x, ...)`](sprintf.md) | the text that printf would print |
| [`sqrt(x)`](sqrt.md) | square root (returns complex for negative x) |
| [`srand([seed\|table\|state])`](srand.md) | seed rand(), returning the state before |
| [`srandom([s])`](srandom.md) | get or set the generator state |
| [`ssq(x,...)`](ssq.md) | sum of squares (lists included) |
| [`startswith(s,prefix)`](startswith.md) | check if string starts with prefix |
| [`stdev(list)`](stdev.md) | standard deviation: square root of variance(list) |
| [`stoponerror([n])`](stoponerror.md) | set whether errors end the program |
| [`str(x)`](str.md) | convert value to string |
| [`strcasecmp(s1,s2)`](strcasecmp.md) | case-insensitive compare |
| [`strcat(s1,s2,...)`](strcat.md) | concatenate strings |
| [`strcmp(s1,s2)`](strcmp.md) | compare strings (-1/0/1) |
| [`strcpy(dst, src)`](strcpy.md) | copy a string into another, which keeps its length |
| [`strerror([code])`](strerror.md) | message for an error code |
| [`strlen(s)`](strlen.md) | length of string |
| [`strncasecmp(s1,s2,n)`](strncasecmp.md) | case-insensitive compare of first n chars |
| [`strncmp(s1,s2,n)`](strncmp.md) | compare first n characters |
| [`strncpy(dst, src, n)`](strncpy.md) | copy at most n characters of a string into another |
| [`strpos(haystack,needle)`](strpos.md) | 1-based position of needle, 0 if absent |
| [`strprintf(fmt,...)`](strprintf.md) | formatted string (alias for sprintf) |
| [`strrev(s)`](strrev.md) | reverse string |
| [`strscan(s, x, ...)`](strscan.md) | store the values that a string holds; gives how many |
| [`strscanf(s, fmt, x, ...)`](strscanf.md) | read a string by a format and store what it finds |
| [`strtolower(s)`](strtolower.md) | lowercase (alias for tolower) |
| [`strtoupper(s)`](strtoupper.md) | uppercase (alias for toupper) |
| [`subset(set1,set2)`](subset.md) | check if subset |
| [`substr(s,start[,len])`](substr.md) | extract substring from position |
| [`sum(list)`](sum.md) | sum all numeric elements |
| [`swap(a,b)`](swap.md) | exchange the values of two variables |
| [`swapcase(s)`](swapcase.md) | swap case of all characters |
| [`system(cmd)`](system.md) | execute shell command (returns exit code) |
| [`systime()`](systime.md) | CPU time used by the system for this program, in seconds |
| [`tail(list,n)`](tail.md) | last n elements |
| [`tan(x [,eps])`](tan.md) | tangent (radians) |
| [`tanh(x [,eps])`](tanh.md) | hyperbolic tangent |
| [`tell(fd)`](tell.md) | get current position in file |
| [`test(x)`](test.md) | 1 if x is true (nonzero/nonempty) |
| [`time()`](time.md) | current Unix timestamp (seconds since epoch) |
| [`title(s)`](title.md) | convert string to title case |
| [`tmpdir()`](tmpdir.md) | get temp directory path |
| [`tolower(s)`](tolower.md) | convert to lowercase |
| [`toupper(s)`](toupper.md) | convert to uppercase |
| [`trim(s)`](trim.md) | trim whitespace from both sides |
| [`trunc(x)`](trunc.md) | truncate to integer |
| [`type(x)`](type.md) | get type name of value |
| [`typeof(x)`](typeof.md) | name of the type of x |
| [`uname()`](uname.md) | get system info (os-arch) |
| [`undefine(name)`](undefine.md) | delete a variable; in rcalc undefine is a command, so use del |
| [`ungetc(fd)`](ungetc.md) | push last-read byte back |
| [`union(set1,set2)`](union.md) | set union |
| [`unique(list)`](unique.md) | remove duplicates from list |
| [`username()`](username.md) | get current username |
| [`usertime()`](usertime.md) | CPU time used by this program itself, in seconds |
| [`variance(list)`](variance.md) | mean of the squared distances from the mean |
| [`vars()`](vars.md) | list all global variables |
| [`vercos(x [,eps])`](vercos.md) | vercosine: alias for vercosin |
| [`vercosin(x)`](vercosin.md) | vercosine: 1 + cos(x) |
| [`vers(x)`](vers.md) | versed sine: alias for versin |
| [`versin(x [,eps])`](versin.md) | versine: 1 - cos(x) |
| [`version()`](version.md) | get version string |
| [`warn(msg)`](warn.md) | issue a warning (not counted as error) |
| [`xor(x,...)`](xor.md) | bitwise XOR |
| [`y0(x)`](y0.md) | Bessel function Y0 (second kind) |
| [`y1(x)`](y1.md) | Bessel function Y1 (second kind) |
| [`zeta(s)`](zeta.md) | Riemann zeta function |
| [`zip(list1,list2)`](zip.md) | combine two lists into pairs |
