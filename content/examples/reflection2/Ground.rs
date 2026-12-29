#[derive(Clone, Default)]
struct Ground {
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    x: f32,
    y: f32,
    len: f32,
    rot: f32,
}

impl Ground {
    // Constructor
    fn new(x1: f32, y1: f32, x2: f32, y2: f32) -> Ground {
        let mut this = Ground {
            x1,
            y1,
            x2,
            y2,
            x: 0.0,
            y: 0.0,
            len: 0.0,
            rot: 0.0,
        };
        this.x = (x1 + x2) / 2.0;
        this.y = (y1 + y2) / 2.0;
        this.len = dist(x1, y1, x2, y2);
        this.rot = ((y2 - y1)).atan2((x2 - x1));
        this
    }
}
