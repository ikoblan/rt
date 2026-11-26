use rt::scene::{render, Scene};
use std::env;
use std::process;

struct Options {
    width: usize,
    height: usize,
    scene: usize,
}

fn parse_options() -> Result<Options, String> {
    let mut options = Options {
        width: 800,
        height: 600,
        scene: 3,
    };
    let mut args = env::args().skip(1);
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--width" => options.width = parse_value(args.next(), "--width")?,
            "--height" => options.height = parse_value(args.next(), "--height")?,
            "--scene" => options.scene = parse_value(args.next(), "--scene")?,
            "--quick" => {
                options.width = 160;
                options.height = 120;
            }
            "--help" | "-h" => {
                println!(
                    "Usage: rt [--width PIXELS] [--height PIXELS] [--scene 1-4] [--quick]\n\
                     Writes a P3 PPM image to stdout."
                );
                process::exit(0);
            }
            _ => return Err(format!("unknown argument: {argument}")),
        }
    }
    if options.width == 0 || options.height == 0 {
        return Err("image width and height must be greater than zero".into());
    }
    if !(1..=4).contains(&options.scene) {
        return Err("scene must be one of 1, 2, 3, or 4".into());
    }
    Ok(options)
}

fn parse_value(value: Option<String>, name: &str) -> Result<usize, String> {
    value
        .ok_or_else(|| format!("{name} requires a value"))?
        .parse()
        .map_err(|_| format!("invalid value for {name}"))
}

fn main() {
    let options = parse_options().unwrap_or_else(|error| {
        eprintln!("error: {error}");
        process::exit(2);
    });
    let (scene, camera) = Scene::preset(options.scene, options.width, options.height);
    let image = render(&scene, &camera, options.width, options.height);
    print!("{image}");
}
