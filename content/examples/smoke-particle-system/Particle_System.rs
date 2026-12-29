// A class to describe a group of Particles
// An ArrayList is used to manage the list of Particles

#[derive(Clone, Default)]
struct ParticleSystem {
    particles: Vec<Particle>,
    origin: PVector,
    img: u64,
}

impl ParticleSystem {
    // An arraylist for all the particles
    // An origin point for where particles are birthed
    fn new(num: i32, v: PVector, img_: u64) -> ParticleSystem {
        let mut this = ParticleSystem {
            particles: Vec::new(),
            origin: PVector::new(0.0, 0.0),
            img: 0,
        };
        // Initialize the arraylist
        this.origin = v.copy();  // Store the origin point
        this.img = img_;
        for i in 0..num {
            this.particles.push(Particle::new(this.origin, this.img));  // Add "num" amount of particles to the arraylist
        }
        this
    }

    fn run(&mut self) {
        for i in (0..self.particles.len()).rev() {
            let p = &mut self.particles[i];
            p.run();
            if p.is_dead() {
                self.particles.remove(i);
            }
        }
    }

    // Method to add a force vector to all particles currently in the system
    fn apply_force(&mut self, dir: PVector) {
        // Enhanced loop!!!
        for p in self.particles.iter_mut() {
            p.apply_force(dir);
        }
    }

    fn add_particle(&mut self) {
        self.particles.push(Particle::new(self.origin, self.img));
    }
}
