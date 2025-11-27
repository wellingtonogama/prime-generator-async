use num_bigint::BigInt;
use num_traits::Num;
use std::time::Instant;
mod prime_gen;

#[tokio::main]
async fn main() {
    let n_str = "999999999999999999999999999999999999999999999999999999999999";
    let n = BigInt::from_str_radix(n_str, 10);

    let start = Instant::now();
    let plist = prime_gen::prime_list(&n.unwrap(), 4000).await;
    for i in 0..plist.len() {
        println!("{:?}", plist.get(i).unwrap());
    }
    println!("Quantidade de números primos gerados: {}", plist.len());
    let duration = start.elapsed();
    println!("Time elapsed in expensive_function() is: {:?}", duration);
}
