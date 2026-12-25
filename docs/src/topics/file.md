# Files

```text
  > f = fopen("/dev/null", "w"); print isfile(f), fputs(f, "text"), fclose(f)
  1  

  fopen(name, mode)       r w a, with + for both ways and b
  fclose(f ...)           close; without a file, all of them
  fgetline(f)             a line without its end; fgets keeps it
  fgetc fgetstr fgetfield fgetfile fscan fscanf
  fputs fputc fputstr fprintf fflush
  fseek(f, n [, whence])  ftell rewind fsize feof ferror ftruncate
  freopen(f, mode [, name])
  files(n)                the open files; 0 to 2 are the standard ones

A failure gives an error value; test it with iserror. This port adds exists,
isdir, mkdir, rename, remove(name), rm and cp for file names. -m on the command
line can forbid all of this.
```
