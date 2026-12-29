/**
 * Flocking
 * by Daniel Shiffman.
 *
 * An implementation of Craig Reynold's Boids program to simulate
 * the flocking behavior of birds. Each boid steers itself based on
 * rules of avoidance, alignment, and coherence.
 *
 * Click the mouse to add a new boid.
 */
let mut flock: Flock = Flock::default();

fn setup() {
    size(640, 360);
    flock = Flock::new();
    // Add an initial set of boids into the system
    for i in 0..150 {
        flock.add_boid(Boid::new(width() / 2.0, height() / 2.0));
    }
}

fn draw() {
    background(50);
    flock.run();
}

// Add a new boid into the System
fn mouse_pressed() {
    flock.add_boid(Boid::new(mouse_x(), mouse_y()));
}
