// A particle built on Particle

#[derive(Clone, Default)]
struct CrazyParticle {
    particle: Particle,  // what CrazyParticle builds on (Java: extends Particle)
    theta: f32,
}

impl CrazyParticle {
    // Just adding one new variable to a CrazyParticle
    // It inherits all other fields from "Particle", and we don't have to retype them!
    // The CrazyParticle constructor can call the parent class (super class) constructor
    fn new(l: PVector) -> CrazyParticle {
        let mut this = CrazyParticle {
            particle: Particle::new(l),
            theta: 0.0,
        };
        // "super" means do everything from the constructor in Particle

        // One more line of code to deal with the new variable, theta
        this.theta = 0.0;
        this
    }

    // run() comes from the Runs trait below, as Particle's does
    // This update() method replaces the one in Particle
    fn update(&mut self) {
        self.particle.update();
        // Increment rotation based on horizontal velocity
        let theta_vel: f32 = (self.particle.velocity.x * self.particle.velocity.mag()) / 10.0;
        self.theta += theta_vel;
    }

    // This display() method replaces the one in Particle
    fn display(&self) {
        // Render the ellipse just like in a regular particle
        self.particle.display();
        // Then add a rotating line
        push_matrix();
        translate(self.particle.position.x, self.particle.position.y);
        rotate(self.theta);
        stroke(255, self.particle.lifespan);
        line(0.0, 0.0, 25.0, 0.0);
        pop_matrix();
    }
}

impl Runs for CrazyParticle {
    fn run(&mut self) {
        self.update();
        self.display();
    }
    fn is_dead(&self) -> bool { self.particle.is_dead() }
}
