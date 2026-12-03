# DTEK-V Sprite Packer

Rust CLI tool for packing sprite textures of any [supported format](https://docs.rs/image/latest/image/codecs/index.html#supported-formats) into a C file of 2D arrays in the native format of the DTEK-V's VGA output. The textures are converted to the right color format automatically. Optionally, the alpha channel may be converted to a specific color. **All pixels that were originally that color is then bumped 1 step in the red direction**. **If the alpha channel is left unconverted, it is ignored.** The arrays are named after the files, ignoring extensions, so the file names must be legal variable names in C.

It takes in the following mandatory arguments:

- Directory containing source images
- Target C file. The program will fail if this file already exists.
It also has the following optional flag:
- -a | --alpha \<INTEGER\>: which color should become alpha

Cargo is required to compile the program, and can be used to run it too. Example packing the directory `sprites` into a file named `sprites.c` (execute in the same directory as `Cargo.toml`):

```bash
cargo run sprites sprites.c
```
