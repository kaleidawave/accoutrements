# Accoutrements

A collection of tools that are

- Opionated and specific
- Cross platform
- Existing common algorithms

## Features

- Strings: Split, Slice, [Cases](#change-case), [Frequency](#frequency), Debug, [Wrap](#wrap), Choose line, Templates, [Columns](#columns)
- Filesystem: Show, Move, Swap, Trash, Create if not exists, Size of
- Transform: Change CRLF, Zlib, Escape HTML, [Hash: md5, sha1, sha2, sha3](#hashing), [Base64](#base64), ANSI
- [Run](#run): Run with debug, known scripts
- Stores: Path aliases, Status
- Interactive: Port, Annotate, Replace

> TODO links for each

## Future

- Make faster
- Specific binaries for smaller parts

## Tools

### Hashing

Provides `md5`, `sha1`, `sha2` and `sha3` [in `src/hash.rs`](./src/hash.rs)

```bash
> echo 'Hello World' | accoutrements hash stdin md5
e59ff97941044f85df5297e1c302d260
> echo 'Hello World' | accoutrements hash stdin sha1
648a6a6ffffdaa0badb23b8baf90b6168dd16b3a
> echo 'Hello World' | accoutrements hash stdin sha2
d2a84f4b8b650937ec8f73cd8be2c74add5a911ba64df27458ed8229da804a26
> echo 'Hello World' | accoutrements hash stdin sha3
265a271f568a62eb8c64e5cbedbdfd41d996303de25868af9b1892bda0bbcdfa
```

### Base64

```bash
> accoutrements write private/text.txt 'hello world'
> accoutrements encode base64 private/text.txt
aGVsbG8gd29ybGQ=
> accoutrements decode base64 'aGVsbG8gd29ybGQ='
hello world
```

### Swap files

```bash
> accoutrements write private/a.txt a
> accoutrements write private/b.txt b
> accoutrements swap private/a.txt private/b.txt
> cat private/a.txt
b
> cat private/b.txt
a
```

### Make directory

> basically [`create_dir_all`](https://doc.rust-lang.org/stable/std/fs/fn.create_dir_all.html)

```bash
> accoutrements mkdir private/folder1/folder2/folder3
```

### Split

Returns the n<sup>th</sup> section of a file that is separated by `---`

```bash
> accoutrements lorem-ipsum sentences 1 > private/sentence.txt
> accoutrements split private/sentence.txt --splitter ' ' --nth 0
Lorem
> accoutrements split private/sentence.txt --splitter ' ' --nth 1
ipsum
> accoutrements split private/sentence.txt --splitter ' ' --nth 5
consectetur
```

### Slice

```bash
> accoutrements slice abcdef --from 1 --to 3
bc
```

### Change case

Using [string-cases](https://crates.io/crates/string-cases)

```bash
> accoutrements change-case pascal 'pascal case'
PascalCase
> accoutrements change-case camel 'camel case'
camelCase
> accoutrements change-case kebab 'kebab case'
kebab-case
> accoutrements change-case snake 'snake case'
snake_case
```

### Frequency

```bash
> accoutrements write private/freq.txt aaabbc
> accoutrements frequency private/freq.txt
a:       3  |  b:       2  |  c:       1  |
```

### Debug

Prints invisible characters

### Listen TCP

TODO Rust debug

### Show

Wip

### Move

Move + create directory all + replace confirmation

### Make symlink

Make symbolic links in one literal command

### Equal

```bash
> accoutrements write private/a.txt a
> accoutrements write private/b.txt b
> accoutrements equal private/a.txt private/a.txt
> accoutrements equal private/a.txt private/b.txt
Not equal
```

### From editor

1. Reads the `$EDITOR` variable
2. Opens a temporary file
3. Waits for the temporary file to be closed in the editor
4. Prints the contents of the temporary file
5. Deletes the temporary file

Can be used for input for a program `accoutrements from-editor | program ...`

### Difference

> Equivalent to `diff`

### Path aliases

This creates a new-line-key-value file `.accoutrements/path-aliases.nlkv` that contains names
to path mappings. 

> This can be used with the following for `a cd *name*` 
> 
> ```zsh skip
> a() {
>     if [ "$1" = "cd" ]; then
>         # Shift out "cd", pass remaining arguments to the binary to get the target path
>         local target_dir
>         target_dir=$(accoutrements pa "${@:2}")
> 
>         # If the binary returned a directory, cd into it
>         if [ -n "$target_dir" ] && [ -d "$target_dir" ]; then
>             cd "$target_dir"
>         else
>             echo "Error: Directory not found"
>             return 1
>         fi
>     else
>         # Otherwise, pass all arguments straight through to the binary
>         accoutrements "$@"
>     fi
> }
> ```

### Lorem ipsum

```bash
> accoutrements lorem-ipsum sentences 2
Lorem ipsum dolor sit amet, consectetur adipiscing elit. Mauris a lobortis nibh
```

There are also `words *N*` and `paragraphs *N*` options

### Wrap

```bash
> accoutrements lorem-ipsum sentences 3 | accoutrements wrap stdin --limit 32
Lorem ipsum dolor sit amet,
consectetur adipiscing elit.
Mauris a lobortis nibh.
Pellentesque habitant morbi
tristique senectus et netus et
malesuada fames ac turpis
egestas
```

There is also `--soft`

```bash
> accoutrements lorem-ipsum sentences 3 | accoutrements wrap stdin --limit 32 --soft
Lorem ipsum dolor sit amet, consectetur
adipiscing elit. Mauris a lobortis
nibh. Pellentesque habitant morbi
tristique senectus et netus et malesuada
fames ac turpis egestas
```

### Columns

```bash
> accoutrements lorem-ipsum paragraphs 2 > private/paragraphs.txt
> COL1="$(accoutrements split private/paragraphs.txt --splitter $'\n\n' --nth 0 | accoutrements wrap stdin --limit 32)"
> COL2="$(accoutrements split private/paragraphs.txt --splitter $'\n\n' --nth 1 | accoutrements wrap stdin --limit 32)"
> accoutrements columns "$COL1" "$COL2" --divider ' | '
Lorem ipsum dolor sit amet,     | Ut sit amet lacus et leo congue
consectetur adipiscing elit.    | pretium. Sed in sagittis ex.
Mauris a lobortis nibh.         | Aliquam posuere dui vel
Pellentesque habitant morbi     | tincidunt egestas. Aliquam erat
tristique senectus et netus et  | volutpat. Donec gravida enim
malesuada fames ac turpis       | nibh, non vulputate lorem
egestas. Praesent viverra lorem | blandit a. Etiam tortor tellus,
sagittis magna sagittis, nec    | blandit non ipsum faucibus,
tincidunt felis laoreet. Sed    | varius volutpat felis. Proin
suscipit accumsan lobortis.     | vulputate fermentum iaculis.
Nulla in elementum turpis.      | Cras et elit et quam lacinia
Fusce molestie at metus a       | rutrum. Donec placerat
cursus. Curabitur massa neque,  | consequat ipsum nec fermentum.
tincidunt nec libero quis,      | Mauris sollicitudin lorem at
bibendum egestas nulla.         | interdum lobortis. Aenean vitae
Vestibulum ut gravida leo, eu   | justo sagittis, vehicula nunc
fringilla enim. Nunc            | at, congue tellus. Aliquam
condimentum id quam ac          | rhoncus et eros id porta.
ultricies. Donec bibendum nibh  |
nec neque ultricies             |
sollicitudin. Nunc justo orci,  |
laoreet eu diam eget, interdum  |
porta nisi.                     |
```

> TODO tidy

### Status

WIP

### Port

Interactive line-to-line transformation of a file

### Replace

TODO

Interactive item replacement within a file

### Copy and paste

Clipboard operations

```bash skip
> accoutrements copy xyz
> accoutrements paste
xyz
```

> Equivalent to `pbcopy` and `pbpaste`. This command is cross platform

### Expand

WIP

```bash
> accoutrements write private/inner/nested/a.txt 'some text 1'
> accoutrements write private/inner/nested/b.txt 'some text 2'
> accoutrements expand private/inner/nested
```

TODO `--recursive` option

### Change CRLF

WIP

Changes the new-line sequence of a file

### Bin

Moves a file to `.trash`

### Size of

Returns the size of some file

```bash
> accoutrements write private/a.txt 'some text'
> accoutrements size-of private/a.txt
9b
```

### Choose line

Picks a random (non-empty) line from some file

### Sleep

Sleep for some time

```bash skip
> accoutrements sleep 3
Running for 3 seconds
```

### Compress

WIP

[src/deflate.rs](src/deflate.rs) contains a partial implementation of the encoding part of the deflate algorithm.

### Escape HTML

```bash
> accoutrements escape-html '5 < 2'
5 &lt; 2
```

### ANSI

WIP

Prints ANSI sequence escapes given some input

### List ASCII

WIP

```bash
> accoutrements list-ascii --from 61 --to 78
3d '='
3e '>'
3f '?'
40 '@'
41 'A'
42 'B'
43 'C'
44 'D'
45 'E'
46 'F'
47 'G'
48 'H'
49 'I'
4a 'J'
4b 'K'
4c 'L'
4d 'M'
```

### Run

WIP

Runs scripts

Either from

- `package.json` `.scripts.*name*` field
- `Cargo.toml` `.package.metadata.(scripts | commands).*name*` field
- `.scripts/*name*`

Other options

- `--timings`, `--loop`, `--exit-code`, `--discern_stdin_stdout`

Also `--parameters`

### Interpolate

WIP templates

### Range

```bash
> accoutrements range 1 10
1 2 3 4 5 6 7 8 9 10
```

### Binary dump

```bash
> accoutrements write private/a.txt abc
> accoutrements bin-dump private/a.txt
01100001 01100010 01100011
```

### Hex dump

```bash
> accoutrements write private/a.txt abc
> accoutrements hex-dump private/a.txt
61 62 63
```

### Lines of code

Counts lines of code

### Tasks

Lists lines containing `// TODO` etc

### Closest

Returns the closest string to the first argument

```bash
> accoutrements closest ben john ban seb
ban
```
