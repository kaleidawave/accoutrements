# Accoutrements

A collection of tools that are

- Opionated and specific
- Cross platform
- Existing common algorithms

## Features

- Strings: Split, Slice, Cases, Frequency, Debug, Wrap, Choose line, Templates
- Filesystem: Show, Move, Swap, Trash, Create if not exists, Size of
- Transform: Change CRLF, Zlib, Escape HTML, Hash: md5, sha1, sha2, sha3, Base64, ANSI
- Run: Run with debug, known scripts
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

### Slice

```bash
> accoutrements slice 1 3 abcdef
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

### Wrap

Wraps input

TODO test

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

This can be used with the following for `a cd *name*` 

```zsh skip
a() {
    if [ "$1" = "cd" ]; then
        # Shift out "cd", pass remaining arguments to the binary to get the target path
        local target_dir
        target_dir=$(accoutrements pa "${@:2}")

        # If the binary returned a directory, cd into it
        if [ -n "$target_dir" ] && [ -d "$target_dir" ]; then
            cd "$target_dir"
        else
            echo "Error: Directory not found"
            return 1
        fi
    else
        # Otherwise, pass all arguments straight through to the binary
        accoutrements "$@"
    fi
}
```

### Status

WIP

### Port

Interactive line-to-line transformation of a file

### Replace

TODO

Interactive item replacement within a file

### Copy and paste

Clipboard operations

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
