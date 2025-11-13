use std::sync::RwLock;

fn count(counter: &RwLock<usize>) {
    for _ in 0..100 {
        *counter.write().unwrap() += 1;
    }
}

fn main() {
    let counter = RwLock::new(0);

    std::thread::scope(|s| {
        for _ in 0..10 {
            s.spawn(|| {
                count(&counter);
            });
        }
    });

    println!("{}", *counter.read().unwrap());
}
