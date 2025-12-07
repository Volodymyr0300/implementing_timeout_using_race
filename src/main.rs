extern crate trpl;
use std::{future::Future, time::Duration};
use trpl::Either;

async fn timeout<F>(future_to_try: F, max_time: Duration) -> Result<F::Output, Duration>
where
    F: Future,
{
    match trpl::race(future_to_try, trpl::sleep(max_time)).await {
        Either::Left(output) => Ok(output),
        Either::Right(()) => Err(max_time), // the sleep finished first
    }
}
    
async fn slow_work(secs: u64) -> &'static str {
    trpl::sleep(Duration::from_secs(secs)).await;
    "done"
}

fn main() {
    trpl::run(async {
        // case 1: fast enough => success
        match timeout(slow_work(1), Duration::from_secs(2)).await {
            Ok(msg) => println!("Succeeded: {}", msg),
            Err(dur) => println!("Timed out after {:?}", dur),
        }
        // case 2: too slow => timeout
        match timeout(slow_work(5), Duration::from_secs(2)).await {
            Ok(msg) => println!("(unexpected) succeeded: {}", msg),
            Err(dur) => println!("Correctly timed out after {:?}", dur),
        }
    })
}
