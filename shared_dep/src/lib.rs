use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

#[expect(function_casts_as_integer)]
pub fn get_count() -> usize {
    println!("get_count is {:x}", get_count as usize);
    COUNTER.fetch_add(1, Ordering::SeqCst)
}