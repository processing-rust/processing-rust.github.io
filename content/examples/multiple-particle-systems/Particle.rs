// A simple Particle class

#[derive(Clone, Default)]
struct Particle {
    position: PVector,
    velocity: PVector,
    acceleration: PVector,
    lifespan: f32,
}

impl Particle {
    fn new(l: PVector) -> Particle {
        Particle {
            position: l.copy(),
            velocity: PVector::new(random(-1.0, 1.0), random(-2.0, 0.0)),
            acceleration: PVector::new(0.0, 0.05),
            lifespan: 255.0,
        }
    }

    // Method to update position
    fn update(&mut self) {
        self.velocity.add(&self.acceleration);
        self.position.add(&self.velocity);
        self.lifespan -= 2.0;
    }

    // Method to display
    fn display(&self) {
        stroke(255, self.lifespan);
        fill(255, self.lifespan);
        ellipse(self.position.x, self.position.y, 8.0, 8.0);
    }

    // Is the particle still useful?
    fn is_dead(&self) -> bool {
        self.lifespan < 0.0
    }
}

impl Runs for Particle {
    fn run(&mut self) {
        self.update();
        self.display();
    }
    fn is_dead(&self) -> bool { Particle::is_dead(self) }
}
