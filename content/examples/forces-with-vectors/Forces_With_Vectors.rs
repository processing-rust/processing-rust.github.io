/**
 * Forces (Gravity and Fluid Resistence) with Vectors
 * by Daniel Shiffman.
 *
 * Demonstration of multiple forces acting on bodies.
 * Bodies experience gravity continuously and fluid
 * resistance when in "water".
 */

// Five moving bodies
let mut movers: Vec<Mover> = vec![Mover::default(); 10];

// Liquid
let mut liquid: Liquid = Liquid::default();

fn setup() {
    size(640, 360);
    reset(&mut movers);
    // Create liquid object
    liquid = Liquid::new(0.0, height() / 2.0, width(), height() / 2.0, 0.1);
}

fn draw() {
    background(0);

    // Draw water
    liquid.display();

    for mover in movers.iter_mut() {
        // Is the Mover in the liquid?
        if liquid.contains(&mover) {
            // Calculate drag force
            let drag: PVector = liquid.drag(&mover);
            // Apply drag force to Mover
            mover.apply_force(drag);
        }

        // Gravity is scaled by mass here!
        let gravity: PVector = PVector::new(0.0, 0.1 * mover.mass);
        // Apply gravity
        mover.apply_force(gravity);

        // Update and display
        mover.update();
        mover.display();
        mover.check_edges();
    }

    fill(255);
    text("click mouse to reset", 10.0, 30.0);
}

fn mouse_pressed() {
    reset(&mut movers);
}

// Restart all the Mover objects randomly
fn reset(movers: &mut Vec<Mover>) {
    for i in 0..movers.len() {
        movers[i] = Mover::new(random(0.5, 3.0), (40 + i * 70) as f32, 0.0);
    }
}
