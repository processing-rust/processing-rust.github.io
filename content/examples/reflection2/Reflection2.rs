/**
 * Non-orthogonal Collision with Multiple Ground Segments
 * by Ira Greenberg.
 *
 * Based on Keith Peter's Solution in
 * Foundation Actionscript Animation: Making Things Move!
 */
let mut orb: Orb = Orb::default();

let mut gravity: PVector = PVector::new(0.0, 0.05);
// The ground is an array of "Ground" objects
let segments: i32 = 40;
let mut ground: Vec<Ground> = vec![Ground::default(); segments as usize];

fn setup() {
    size(640, 360);
    // An orb object that will fall and bounce around
    orb = Orb::new(50.0, 50.0, 3.0);

    // Calculate ground peak heights
    let mut peakHeights = vec![0.0; (segments + 1) as usize];
    for i in 0..peakHeights.len() {
        peakHeights[i] = random(height() - 40.0, height() - 30.0);
    }

    /* Float value required for segment width (segs)
    calculations so the ground spans the entire
    display window, regardless of segment number. */
    let segs: f32 = segments as f32;
    for i in 0..segments {
        ground[i as usize] = Ground::new(width() / segs * i as f32, peakHeights[i as usize], width() / segs * ((i + 1)) as f32, peakHeights[(i + 1) as usize]);
    }
}

fn draw() {
    // Background
    no_stroke();
    fill(0, 15);
    rect(0.0, 0.0, width(), height());

    // Move and display the orb
    orb.move_(gravity);
    orb.display();
    // Check walls
    orb.check_wall_collision();

    // Check against all the ground segments
    for i in 0..segments {
        orb.check_ground_collision(&ground[i as usize]);
    }

    // Draw ground
    fill(127);
    begin_shape();
    for i in 0..segments {
        vertex(ground[i as usize].x1, ground[i as usize].y1);
        vertex(ground[i as usize].x2, ground[i as usize].y2);
    }
    vertex(ground[(segments - 1) as usize].x2, height());
    vertex(ground[0].x1, height());
    end_shape(CLOSE);
}
