pub struct Rocket { pub thrust: i32, pub mass: i32 }
fn accel(r: Rocket, drag: i32) -> i32 { return ((r.thrust - drag) / r.mass); }
fn main() { let rk = Rocket { thrust: 900, mass: 15 }; let a = accel(rk, 150); println!(a); }
