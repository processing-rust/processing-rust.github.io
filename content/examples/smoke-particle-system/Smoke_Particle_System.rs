/**
 * Smoke Particle System
 * by Daniel Shiffman.
 *
 * A basic smoke effect using a particle system. Each particle
 * is rendered as an alpha masked image.
 */
let mut ps: ParticleSystem = ParticleSystem::default();

fn setup() {
    size(640, 360);
    let img: u64 = load_image("texture.png");
    ps = ParticleSystem::new(0, PVector::new(width() / 2.0, height() - 60.0), img);
}

fn draw() {
    background(0);

    // Calculate a "wind" force based on mouse horizontal position
    let dx: f32 = map(mouse_x(), 0.0, width(), -0.2, 0.2);
    let wind: PVector = PVector::new(dx, 0.0);
    ps.apply_force(wind);
    ps.run();
    for i in 0..2 {
        ps.add_particle();
    }

    // Draw an arrow representing the wind force
    draw_vector(wind, PVector::new3(width() / 2.0, 50.0, 0.0), 500.0);
}

// Renders a vector object 'v' as an arrow and a position 'loc'
fn draw_vector(v: PVector, loc: PVector, scayl: f32) {
    push_matrix();
    let arrowsize: f32 = 4.0;
    // Translate to position to render vector
    translate(loc.x, loc.y);
    stroke(255);
    // Call vector heading function to get direction (note that pointing up is a heading of 0) and rotate
    rotate(v.heading());
    // Calculate length of vector & scale it to be bigger or smaller if necessary
    let len: f32 = v.mag() * scayl;
    // Draw three lines to make an arrow (draw pointing up since we've rotate to the proper direction)
    line(0.0, 0.0, len, 0.0);
    line(len, 0.0, len - arrowsize, arrowsize / 2.0);
    line(len, 0.0, len - arrowsize, -arrowsize / 2.0);
    pop_matrix();
}
