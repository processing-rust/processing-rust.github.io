/**
 * Circle Collision with Swapping Velocities
 * by Ira Greenberg.
 *
 * Based on Keith Peter's Solution in
 * Foundation Actionscript Animation: Making Things Move!
 */
let mut balls: Vec<Ball> = vec![Ball::new(100.0, 400.0, 20.0), Ball::new(700.0, 400.0, 80.0)];

fn setup() {
    size(640, 360);
}

fn draw() {
    background(51);

    for b in balls.iter_mut() {
        b.update();
        b.display();
        b.check_boundary_collision();
    }

    // two balls of the same list, one changed through the other
    let (first, rest) = balls.split_at_mut(1);
    first[0].check_collision(&mut rest[0]);
}
