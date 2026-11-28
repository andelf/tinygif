use embedded_graphics::{mock_display::MockDisplay, pixelcolor::Rgb888, prelude::*};
use tinygif::{Gif, GifIter, ParseError};

fn draw_frame(frame: &tinygif::Frame<'_, Rgb888>) -> MockDisplay<Rgb888> {
    let mut display = MockDisplay::new();
    display.set_allow_out_of_bounds_drawing(true);
    frame.draw(&mut display).unwrap();
    display
}

#[test]
fn streamed_frames_match_slice_frames() {
    for bytes in [
        &include_bytes!("../assets/Ferris-128x64.gif")[..],
        &include_bytes!("../assets/Ferris-160x80.gif")[..],
        &include_bytes!("../assets/Ferris-240x240.gif")[..],
    ] {
        let gif = Gif::<Rgb888>::from_slice(bytes).unwrap();
        let expected: Vec<_> = gif.frames().collect();

        let mut stream = GifIter::<_, Rgb888, 8192>::from_iter(bytes.iter().copied()).unwrap();
        let mut count = 0;
        while let Some(frame) = stream.next_frame().unwrap() {
            let reference = &expected[count];
            assert_eq!(frame.delay_centis, reference.delay_centis);
            assert_eq!(frame.is_transparent, reference.is_transparent);
            assert_eq!(
                frame.transparent_color_index,
                reference.transparent_color_index
            );
            draw_frame(&frame).assert_eq(&draw_frame(reference));
            count += 1;
        }
        assert_eq!(count, expected.len());
    }
}

#[test]
fn undersized_frame_buffer_returns_error() {
    let bytes = include_bytes!("../assets/Ferris-240x240.gif");
    let mut stream = GifIter::<_, Rgb888, 16>::from_iter(bytes.iter().copied()).unwrap();
    assert_eq!(stream.next_frame(), Err(ParseError::FrameTooLarge));
}

#[test]
fn invalid_graphic_control_size_returns_error() {
    let bytes = include_bytes!("../assets/Ferris-128x64.gif");
    let pos = bytes
        .windows(2)
        .position(|window| window == [0x21, 0xf9])
        .unwrap();
    let mut malformed = bytes.to_vec();
    malformed[pos + 2] = 3;

    let mut stream = GifIter::<_, Rgb888, 8192>::from_iter(malformed.into_iter()).unwrap();
    assert_eq!(stream.next_frame(), Err(ParseError::InvalidConstSizeBytes));
}
