use iced::mouse::Cursor;
use iced::widget::canvas::{Frame, Geometry, Path, Program};
use iced::{Point, Rectangle, Renderer, Theme, color};

pub struct Panel {}

impl<Message> Program<Message> for Panel {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());

        let shape = Path::new(|builder| {
            let w = bounds.width;
            let h = bounds.height;

            let point_start = Point::new(0.0, 0.0);
            let point_end = Point::new(w, 0.0);
            let point_tl = Point::new(100.0, 0.0);
            let point_bl = Point::new(130.0, h);
            let point_br = Point::new(w - 130.0, h);
            let point_tr = Point::new(w - 100.0, 0.0);

            let radius = 20.0;

            builder.move_to(point_start);

            builder.arc_to(point_tl, point_bl, radius);
            builder.arc_to(point_bl, point_br, radius);
            builder.arc_to(point_br, point_tr, radius);
            builder.arc_to(point_tr, point_end, radius);
        });

        frame.fill(&shape, color!(0x1A110F));

        vec![frame.into_geometry()]
    }
}
