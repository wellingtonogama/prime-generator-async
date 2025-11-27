use num_bigint::BigInt;
use num_traits::Zero;
use std::sync::{Arc, Mutex};

pub mod prime_prob_test;

#[allow(dead_code)]
//número de testes para a função prime_m_rand()
const N: u32 = 16;
const K: u32 = 1000000;

async fn next_prime(n: &BigInt) -> BigInt {
    let mut p = n.clone();
    if &p % 2 == BigInt::zero() {
        p = p + 1;
    }
    while !prime_prob_test::prime_test_m(N, &p) {
        p = p + 2;
    }
    p
}

pub async fn prime_list(n: &BigInt, len: usize) -> Vec<BigInt> {
    let v0: Arc<Mutex<Vec<BigInt>>> = Arc::new(Mutex::new(Vec::<BigInt>::new()));
    let v1: Arc<Mutex<Vec<BigInt>>> = Arc::new(Mutex::new(Vec::<BigInt>::new()));
    
    let mut p0 = n.clone();
    for _ in 0..16 {
        p0 = next_prime(&p0).await;
        v0.lock().unwrap().push(p0.clone());
        p0 = &p0 + K;
    }

    while v1.lock().unwrap().len() < len {
        let v0 = Arc::clone(&v0);
        let v1 = Arc::clone(&v1);
        let u = v0.lock().unwrap().pop();
        match u {
            Some(p) => {
                v1.lock().unwrap().push(p.clone());
                let _ = tokio::spawn(async move {
                    let num = p + 2;
                    let q = next_prime(&num).await;
                    if !v1.lock().unwrap().contains(&q) {
                        v0.lock().unwrap().push(q);
                    }
                });
            }
            None => {}
        }
    }
    v1.lock().unwrap().sort();
    v1.lock().unwrap().dedup();
    v1.lock().unwrap().clone()
}