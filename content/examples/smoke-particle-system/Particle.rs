// A simple Particle class, renders the particle as an image

#[derive(Clone, Default)]
struct Particle {
    loc: PVector,
    vel: PVector,
    acc: PVector,
    lifespan: f32,
    img: u64,
}

impl Particle {
    fn new(l: PVector, img_: u64) -> Particle {
        let mut this = Particle {
            loc: PVector::new(0.0, 0.0),
            vel: PVector::new(0.0, 0.0),
            acc: PVector::new(0.0, 0.0),
            lifespan: 0.0,
            img: 0,
        };
        let vx: f32 = random_gaussian() * 0.3;
        let vy: f32 = random_gaussian() * 0.3 - 1.0;
        this.vel = PVector::new(vx, vy);
        this.loc = l.copy();
        this.lifespan = 100.0;
        this.img = img_;
        this
    }

    fn run(&mut self) {
        self.update();
        self.render();
    }

    // Method to apply a force vector to the Particle object
    // Note we are ignoring "mass" here
    fn apply_force(&mut self, f: PVector) {
        self.acc.add(&f);
    }

    // Method to update position
    fn update(&mut self) {
        self.vel.add(&self.acc);
        self.loc.add(&self.vel);
        self.lifespan -= 2.5;
        self.acc.mult(0.0);  // clear Acceleration
    }

    // Method to display
    fn render(&self) {
        image_mode(CENTER);
        tint(255.0, self.lifespan);
        image(self.img, self.loc.x, self.loc.y);
        // Drawing a circle instead
        // fill(255,lifespan);
        // noStroke();
        // ellipse(loc.x,loc.y,img.width,img.height);
    }

    // Is the particle still useful?
    fn is_dead(&self) -> bool {
        if self.lifespan <= 0.0 {
            return true;
        } else {
            return false;
        }
    }
}
