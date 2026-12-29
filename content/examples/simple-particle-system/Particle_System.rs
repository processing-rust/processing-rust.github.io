// A class to describe a group of Particles
// An ArrayList is used to manage the list of Particles

#[derive(Clone, Default)]
struct ParticleSystem {
    particles: Vec<Particle>,
    origin: PVector,
}

impl ParticleSystem {
    fn new(position: PVector) -> ParticleSystem {
        ParticleSystem {
            particles: Vec::new(),
            origin: position.copy(),
        }
    }

    fn add_particle(&mut self) {
        self.particles.push(Particle::new(self.origin));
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
}
