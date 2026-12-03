use std::{
    fs::{File, read_dir},
    io::Write,
    path::PathBuf,
};

use image::ImageReader;

use clap::{Parser, command};

#[derive(Parser)]
#[command(version, about = "Convert images into C RGB332 pixel arrays")]
struct Args {
    /// Directory containing source images
    source: PathBuf,

    /// Target C file
    target: PathBuf,
    /// We can optionally "Sacrifice" a color to preserve transparency without extra storage.
    #[arg(short, long)]
    alpha: Option<u8>,
}

fn main() {
    let args = Args::parse();

    let mut output = String::from("#include <stdint.h>\n\n");

    read_dir(args.source)
        .unwrap()
        .map(Result::unwrap)
        .for_each(|file| {
            if let Ok(image) = ImageReader::open(file.path()).unwrap().decode() {
                let mut init = String::new();

                image.to_rgba8().rows().for_each(|row| {
                    let mut row_init = String::new();

                    row.for_each(|pixel| {
                        let is_transparent: bool;
                        let mut packed_pix: u8;
                        if let Some(transparent_color) = args.alpha {
                            // Pack to B2G3R3, but optionally drop a color for transparency.

                            if pixel.0[3] < 128 {
                                is_transparent = true;
                                packed_pix = transparent_color;
                            } else {
                                is_transparent = false;
                                packed_pix = ((pixel.0[0] / 32) << 5)
                                    | ((pixel.0[1] / 32) << 2)
                                    | ((pixel.0[2] / 64) & 3)
                            };
                            if !is_transparent && packed_pix == transparent_color {
                                packed_pix += 32
                            }
                        } else {
                            packed_pix = ((pixel.0[0] / 32) << 5)
                                | ((pixel.0[1] / 32) << 2)
                                | ((pixel.0[2] / 64) & 3);
                        }
                        row_init.push_str(&format!("{packed_pix},"));
                    });

                    row_init.pop(); // Remove the last comma.

                    init.push_str(&format!("{{{row_init}}},"));
                });
              
                init.pop(); // Remove the last comma.

                output.push_str(&format!(
                    "const uint8_t {}[{}][{}] = {{{init}}};\n",
                    {
                        let mut name = file.path();
                        name.set_extension(""); // Remove extension.
                        name.file_name().unwrap().to_str().unwrap().to_owned() // Remove everything before the file name.
                    },
                    image.height(),
                    image.width()
                ));
            }
        });

    File::create_new(args.target)
        .unwrap()
        .write_all(output.as_bytes())
        .unwrap();
}
