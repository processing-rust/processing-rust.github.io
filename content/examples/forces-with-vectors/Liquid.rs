/**
 * Forces (Gravity and Fluid Resistence) with Vectors
 * by Daniel Shiffman.
 *
 * Demonstration of multiple force acting on bodies (Mover class)
 * Bodies experience gravity continuously
 * Bodies experience fluid resistance when in "water"
 */

#[derive(Clone, Default)]
struct Liquid {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    c: f32,
}

impl Liquid {
    // Liquid is a rectangle
    // Coefficient of drag
    fn new(x_: f32, y_: f32, w_: f32, h_: f32, c_: f32) -> Liquid {
        Liquid {
            x: x_,
            y: y_,
            w: w_,
            h: h_,
            c: c_,
        }
    }

    // Is the Mover in the Liquid?
    fn contains(&self, m: &Mover) -> bool {
        let l: PVector = m.position;
        if l.x > self.x && l.x < self.x + self.w && l.y > self.y && l.y < self.y + self.h {
            return true;
        } else {
            return false;
        }
    }

    // Calculate drag force
    fn drag(&self, m: &Mover) -> PVector {
        // Magnitude is coefficient * speed squared
        let speed: f32 = m.velocity.mag();
        let dragMagnitude: f32 = self.c * speed * speed;

        // Direction is inverse of velocity
        let mut drag: PVector = m.velocity.copy();
        drag.mult(-1.0);

        // Scale according to magnitude
        drag.set_mag(dragMagnitude);
        return drag;
    }

    fn display(&self) {
        no_stroke();
        fill(127);
        rect(self.x, self.y, self.w, self.h);
    }
}
