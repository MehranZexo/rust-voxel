use std::fs::File;
use std::path::{Path, PathBuf};

pub fn load_skin(path: &str) -> Result<(PathBuf, Vec<u8>), String> {
    let project = std::env::current_dir().map_err(|error| error.to_string())?;
    let project = project.canonicalize().map_err(|error| error.to_string())?;
    let requested = Path::new(path.trim());
    let candidate = if requested.is_absolute() {
        requested.to_path_buf()
    } else {
        project.join(requested)
    };
    let resolved = candidate
        .canonicalize()
        .map_err(|error| error.to_string())?;
    if !resolved.starts_with(&project) {
        return Err("skin file must be inside the project folder".to_owned());
    }

    let file = File::open(&resolved).map_err(|error| error.to_string())?;
    let mut decoder = png::Decoder::new(file);
    decoder.set_transformations(
        png::Transformations::EXPAND | png::Transformations::STRIP_16 | png::Transformations::ALPHA,
    );
    let mut reader = decoder.read_info().map_err(|error| error.to_string())?;
    if reader.info().width != 64 || reader.info().height != 64 {
        return Err("Minecraft skin must be 64×64 pixels".to_owned());
    }
    let mut pixels = vec![0; reader.output_buffer_size()];
    let frame = reader
        .next_frame(&mut pixels)
        .map_err(|error| error.to_string())?;
    if frame.color_type != png::ColorType::Rgba || frame.bit_depth != png::BitDepth::Eight {
        return Err("skin PNG must decode to 8-bit RGBA".to_owned());
    }
    pixels.truncate(frame.buffer_size());
    Ok((resolved, pixels))
}
