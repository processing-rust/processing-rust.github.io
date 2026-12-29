/**
 * Forces (Gravity and Fluid Resistence) with Vectors
 * by Daniel Shiffman.
 *
 * Demonstration of multiple force acting on bodies (Mover class)
 * Bodies experience gravity continuously
 * Bodies experience fluid resistance when in "water"
 */

#[derive(Clone, Default)]
struct Mover {
    position: PVector,
    velocity: PVector,
    acceleration: PVector,
    mass: f32,
}

impl Mover {
    // position, velocity, and acceleration
    // Mass is tied to size
    fn new(m: f32, x: f32, y: f32) -> Mover {
        Mover {
            position: PVector::new(x, y),
            velocity: PVector::new(0.0, 0.0),
            acceleration: PVector::new(0.0, 0.0),
            mass: m,
        }
    }

    // Newton's 2nd law: F = M * A
    // or A = F / M
    fn apply_force(&mut self, force: PVector) {
        // Divide by mass
        let f: PVector = (force / self.mass);
        // Accumulate all forces in acceleration
        self.acceleration.add(&f);
    }

    fn update(&mut self) {
        // Velocity changes according to acceleration
        self.velocity.add(&self.acceleration);
        // position changes by velocity
        self.position.add(&self.velocity);
        // We must clear acceleration each frame
        self.acceleration.mult(0.0);
    }

    // Draw Mover
    fn display(&self) {
        stroke(255);
        stroke_weight(2.0);
        fill(255, 200);
        ellipse(self.position.x, self.position.y, self.mass * 16.0, self.mass * 16.0);
    }

    // Bounce off bottom of window
    fn check_edges(&mut self) {
        if self.position.y > height() {
            self.velocity.y *= -0.9;  // A little dampening when hitting the bottom
            self.position.y = height();
        }
    }
}
