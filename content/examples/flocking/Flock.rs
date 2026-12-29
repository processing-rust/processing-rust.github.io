// The Flock (a list of Boid objects)

#[derive(Clone, Default)]
struct Flock {
    boids: Vec<Boid>,
}

impl Flock {
    // An ArrayList for all the boids
    fn new() -> Flock {
        let mut this = Flock {
            boids: Vec::new(),
        };
        // Initialize the ArrayList
        this
    }

    fn run(&mut self) {
        let others = self.boids.clone();
        for b in self.boids.iter_mut() {
            b.run(&others);  // Passing the entire list of boids to each boid individually
        }
    }

    fn add_boid(&mut self, b: Boid) {
        self.boids.push(b);
    }
}
