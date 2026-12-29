// An ArrayList is used to manage the list of Particles

struct ParticleSystem {
    particles: Vec<Box<dyn Runs>>,
    origin: PVector,
}

impl ParticleSystem {
    // An arraylist for all the particles
    // An origin point for where particles are birthed
    fn new(num: i32, v: PVector) -> ParticleSystem {
        let mut this = ParticleSystem {
            particles: Vec::new(),
            origin: PVector::new(0.0, 0.0),
        };
        // Initialize the arraylist
        this.origin = v.copy();  // Store the origin point
        for i in 0..num {
            this.particles.push(Box::new(Particle::new(this.origin)));  // Add "num" amount of particles to the arraylist
        }
        this
    }

    fn run(&mut self) {
        // Cycle through the ArrayList backwards, because we are deleting while iterating
        for i in (0..self.particles.len()).rev() {
            let p = &mut self.particles[i];
            p.run();
            if p.is_dead() {
                self.particles.remove(i);
            }
        }
    }

    fn add_particle(&mut self) {
        // Add either a Particle or CrazyParticle to the system
        let p: Box<dyn Runs> = if (random(0.0, 2.0) as i32) == 0 {
            Box::new(Particle::new(self.origin))
        } else {
            Box::new(CrazyParticle::new(self.origin))
        };
        self.particles.push(p);
    }

    // A method to test if the particle system still has particles
    fn dead(&self) -> bool {
        return self.particles.is_empty();
    }
}
