/**
 * Multiple Particle Systems
 * by Daniel Shiffman.
 *
 * Click the mouse to generate a burst of particles
 * at mouse position.
 *
 * Each burst is one instance of a particle system
 * with Particles and CrazyParticles (a subclass of Particle).
 * Note use of Inheritance and Polymorphism.
 *
 * Rust has no subclasses: a trait says what every kind of particle can do,
 * and the list holds boxes of anything that has it.
 */
let mut systems: Vec<ParticleSystem> = Vec::new();

fn setup() {
    size(640, 360);
    systems = Vec::new();
}

fn draw() {
    background(0);
    for ps in systems.iter_mut() {
        ps.run();
        ps.add_particle();
    }
    if systems.is_empty() {
        fill(255);
        text_align(CENTER);
        text("click mouse to add particle systems", width() / 2.0, height() / 2.0);
    }
}

fn mouse_pressed() {
    systems.push(ParticleSystem::new(1, PVector::new(mouse_x(), mouse_y())));
}

// What every particle in a system can do
trait Runs {
    fn run(&mut self);
    fn is_dead(&self) -> bool;
}
