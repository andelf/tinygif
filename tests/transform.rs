use embedded_graphics::{
    draw_target::DrawTargetExt, image::ImageDrawableExt, mock_display::MockDisplay,
    pixelcolor::Rgb888, prelude::*, primitives::Rectangle,
};
use tinygif::{Frame, Gif};

fn first_frame<'a>(gif: &'a Gif<'a, Rgb888>) -> Frame<'a, Rgb888> {
    gif.frames().next().unwrap()
}

fn draw(drawable: &impl ImageDrawable<Color = Rgb888>) -> MockDisplay<Rgb888> {
    let mut display = MockDisplay::new();
    display.set_allow_out_of_bounds_drawing(true);
    drawable.draw(&mut display).unwrap();
    display
}

fn draw_translated(
    drawable: &impl ImageDrawable<Color = Rgb888>,
    offset: Point,
) -> MockDisplay<Rgb888> {
    let mut display = MockDisplay::new();
    display.set_allow_out_of_bounds_drawing(true);
    drawable.draw(&mut display.translated(offset)).unwrap();
    display
}

fn with_frame(f: impl FnOnce(Frame<'_, Rgb888>)) {
    let bytes = include_bytes!("../assets/Ferris-128x64.gif");
    let gif = Gif::<Rgb888>::from_slice(bytes).unwrap();
    f(first_frame(&gif));
}

#[test]
fn chained_translations_compose() {
    with_frame(|frame| {
        let translated = frame
            .translate(Point::new(10, 0))
            .translate(Point::new(0, 20));
        draw(&translated).assert_eq(&draw_translated(&frame, Point::new(10, 20)));
    });
}

#[test]
fn negative_translation_uses_signed_coordinates() {
    with_frame(|frame| {
        let translated = frame.translate(Point::new(-1, -1));
        draw(&translated).assert_eq(&draw_translated(&frame, Point::new(-1, -1)));
    });
}

#[test]
fn translated_frame_grows_to_include_offset() {
    with_frame(|frame| {
        let translated = frame.translate(Point::new(10, 20));
        assert_eq!(translated.size(), Size::new(128 + 10, 64 + 20));
    });
}

#[test]
fn sub_image_honours_translation() {
    with_frame(|frame| {
        let translated = frame.translate(Point::new(10, 20));
        let area = Rectangle::new(Point::new(10, 20), Size::new(32, 32));
        let source_area = Rectangle::new(Point::zero(), Size::new(32, 32));

        draw(&translated.sub_image(&area)).assert_eq(&draw_translated(
            &frame.sub_image(&source_area),
            Point::new(10, 20),
        ));
    });
}
