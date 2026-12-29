#[derive(Clone, Default)]
struct Orb {
    position: PVector,
    velocity: PVector,
    r: f32,
    damping: f32,
}

impl Orb {
    // Orb has positio and velocity
    // A damping of 80% slows it down when it hits the ground
    fn new(x: f32, y: f32, r_: f32) -> Orb {
        Orb {
            position: PVector::new(x, y),
            velocity: PVector::new(0.5, 0.0),
            r: r_,
            damping: 0.8,
        }
    }

    fn move_(&mut self, gravity: PVector) {
        // Move orb
        self.velocity.add(&gravity);
        self.position.add(&self.velocity);
    }

    fn display(&self) {
        // Draw orb
        no_stroke();
        fill(200);
        ellipse(self.position.x, self.position.y, self.r * 2.0, self.r * 2.0);
    }

    // Check boundaries of window
    fn check_wall_collision(&mut self) {
        if self.position.x > width() - self.r {
            self.position.x = width() - self.r;
            self.velocity.x *= -self.damping;
        } else if self.position.x < self.r {
            self.position.x = self.r;
            self.velocity.x *= -self.damping;
        }
    }

    fn check_ground_collision(&mut self, groundSegment: &Ground) {
        // Get difference between orb and ground
        let mut deltaX: f32 = self.position.x - groundSegment.x;
        let mut deltaY: f32 = self.position.y - groundSegment.y;

        // Precalculate trig values
        let cosine: f32 = groundSegment.rot.cos();
        let sine: f32 = groundSegment.rot.sin();

        /* Rotate ground and velocity to allow
        orthogonal collision calculations */
        let groundXTemp: f32 = cosine * deltaX + sine * deltaY;
        let mut groundYTemp: f32 = cosine * deltaY - sine * deltaX;
        let velocityXTemp: f32 = cosine * self.velocity.x + sine * self.velocity.y;
        let mut velocityYTemp: f32 = cosine * self.velocity.y - sine * self.velocity.x;

        /* Ground collision - check for surface
        collision and also that orb is within
        left/rights bounds of ground segment */
        if groundYTemp > -self.r && self.position.x > groundSegment.x1 && self.position.x < groundSegment.x2 {
            // keep orb from going into ground
            groundYTemp = -self.r;
            // bounce and slow down orb
            velocityYTemp *= -1.0;
            velocityYTemp *= self.damping;
        }

        // Reset ground, velocity and orb
        deltaX = cosine * groundXTemp - sine * groundYTemp;
        deltaY = cosine * groundYTemp + sine * groundXTemp;
        self.velocity.x = cosine * velocityXTemp - sine * velocityYTemp;
        self.velocity.y = cosine * velocityYTemp + sine * velocityXTemp;
        self.position.x = groundSegment.x + deltaX;
        self.position.y = groundSegment.y + deltaY;
    }
}
