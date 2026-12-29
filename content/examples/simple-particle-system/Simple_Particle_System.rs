/**
 * Simple Particle System
 * by Daniel Shiffman.
 *
 * Particles are generated each cycle through draw(),
 * fall with gravity, and fade out over time.
 * A ParticleSystem object manages a variable size (ArrayList)
 * list of particles.
 */
let mut ps: ParticleSystem = ParticleSystem::default();

fn setup() {
    size(640, 360);
    ps = ParticleSystem::new(PVector::new(width() / 2.0, 50.0));
}

fn draw() {
    background(0);
    ps.add_particle();
    ps.run();
}
