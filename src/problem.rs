//! Problems with an input file that the user can do something about. They
//! are typed (instead of plain messages) so the app can show them in the
//! user's language; `Display` is the engine's own English wording, used by
//! the command-line tool and in tests.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    FileNotFound,
    /// The file was there when it was added, but is gone now.
    FileMissing,
    NotAFile,
    EmptyFile,
    FileTooLarge { limit_mb: u64 },
    NotAnImage,
    NoDimensions,
    TooManyPixels { megapixels: u64, max: u64 },
    /// Resizing or converting would destroy the animation or the colors.
    CantTransform(Protected),
    Undecodable,
}

/// Files that are only ever kept byte-for-byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protected {
    AnimatedPng,
    AnimatedWebp,
    CmykJpeg,
}

impl fmt::Display for Protected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Protected::AnimatedPng => "Animated PNG",
            Protected::AnimatedWebp => "Animated WebP",
            Protected::CmykJpeg => "CMYK JPEG",
        })
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Problem::FileNotFound => f.write_str("file not found"),
            Problem::FileMissing => f.write_str("file not found — was it moved or deleted?"),
            Problem::NotAFile => f.write_str("not a file"),
            Problem::EmptyFile => f.write_str("file is empty"),
            Problem::FileTooLarge { limit_mb } => write!(f, "file is over the {limit_mb} MB limit"),
            Problem::NotAnImage => f.write_str("not a JPG, PNG or WEBP image"),
            Problem::NoDimensions => f.write_str("could not read image dimensions"),
            Problem::TooManyPixels { megapixels, max } => {
                write!(f, "image is too large ({megapixels} megapixels; the maximum is {max})")
            }
            Problem::CantTransform(kind) => {
                write!(f, "{kind} files can't be resized or converted without losing quality — this one was left out")
            }
            Problem::Undecodable => f.write_str("could not decode image"),
        }
    }
}

impl std::error::Error for Problem {}
