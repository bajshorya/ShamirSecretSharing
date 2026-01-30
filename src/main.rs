use rand::prelude::*;
use std::ops::{Add, Mul};

const PRIME: u128 = 997;

fn main() {
    split_and_recover(65, 4, 2);
}

fn evaluate_at(input: u128, polynomial_coeffs: &[u128]) -> u128 {
    let mut result = 0u128;
    let mut power = 1u128;

    for &coeff in polynomial_coeffs {
        result = (result + coeff * power) % PRIME;
        power = (power * input) % PRIME;
    }
    result
}

fn create_shares(
    secret_value: u128,
    share_list: &mut Vec<(u128, u128)>,
    total_shares: u128,
    required_shares: u128,
) {
    let mut polynomial: Vec<u128> = vec![0; required_shares as usize];
    polynomial[0] = secret_value % PRIME;

    let mut randomizer = rand::rng();
    for idx in 1..required_shares as usize {
        polynomial[idx] = randomizer.random_range(1..PRIME);
    }

    for idx in 1..=total_shares as usize {
        let x_coord = idx as u128;
        let y_coord = evaluate_at(x_coord, &polynomial);
        share_list[idx - 1] = (x_coord, y_coord);
    }
}

#[derive(Debug, Clone, Copy)]
struct Rational {
    numerator: i128,
    denominator: i128,
}

impl Rational {
    fn create(n: i128, d: i128) -> Self {
        Rational {
            numerator: n,
            denominator: d,
        }
    }

    fn simplify(&mut self) {
        let divisor = find_gcd(self.numerator.abs(), self.denominator.abs());
        self.numerator /= divisor;
        self.denominator /= divisor;
        if self.denominator < 0 {
            self.numerator = -self.numerator;
            self.denominator = -self.denominator;
        }
    }

    fn convert_modular(&self, modulus: i128) -> i128 {
        let num_mod = ((self.numerator % modulus) + modulus) % modulus;
        let den_mod = ((self.denominator % modulus) + modulus) % modulus;

        if den_mod == 0 {
            panic!("Invalid denominator in modular conversion");
        }

        let inv_den = compute_mod_inverse(den_mod, modulus);
        (num_mod * inv_den) % modulus
    }
}

fn compute_mod_inverse(a: i128, m: i128) -> i128 {
    let mut values = (m, a);
    let mut coeffs = (0, 1);

    while values.1 != 0 {
        let quotient = values.0 / values.1;
        values = (values.1, values.0 - quotient * values.1);
        coeffs = (coeffs.1, coeffs.0 - quotient * coeffs.1);
    }

    let result = coeffs.0 % m;
    if result < 0 { result + m } else { result }
}

fn find_gcd(mut first: i128, mut second: i128) -> i128 {
    while second != 0 {
        let remainder = first % second;
        first = second;
        second = remainder;
    }
    first
}

impl Mul for Rational {
    type Output = Rational;

    fn mul(self, other: Rational) -> Rational {
        let mut product = Rational::create(
            self.numerator * other.numerator,
            self.denominator * other.denominator,
        );
        product.simplify();
        product
    }
}

impl Add for Rational {
    type Output = Rational;

    fn add(self, other: Rational) -> Rational {
        let mut sum = Rational::create(
            self.numerator * other.denominator + other.numerator * self.denominator,
            self.denominator * other.denominator,
        );
        sum.simplify();
        sum
    }
}

fn restore_secret(x_values: &[i128], y_values: &[i128], prime_mod: i128) -> i128 {
    let count = x_values.len();
    let mut restored = 0i128;

    for current in 0..count {
        let mut lagrange_factor = Rational::create(1, 1);

        for other in 0..count {
            if current != other {
                let numer = Rational::create(0 - x_values[other], 1);
                let denom = Rational::create(x_values[current] - x_values[other], 1);
                let component = Rational::create(
                    numer.numerator * denom.denominator,
                    numer.denominator * denom.numerator,
                );
                lagrange_factor = lagrange_factor * component;
            }
        }

        let y_component = Rational::create(y_values[current], 1);
        let final_component = y_component * lagrange_factor;
        let component_mod = final_component.convert_modular(prime_mod);
        restored = (restored + component_mod) % prime_mod;
    }

    restored
}

fn split_and_recover(initial_secret: u128, share_count: u128, threshold: u128) {
    if threshold > share_count {
        println!("Threshold cannot exceed total share count");
        return;
    }

    if threshold < 2 {
        println!("Minimum threshold is 2");
        return;
    }

    let mut shares_collection: Vec<(u128, u128)> = vec![(0, 0); share_count as usize];
    create_shares(
        initial_secret,
        &mut shares_collection,
        share_count,
        threshold,
    );

    println!("Distributing {} shares:", share_count);
    for position in 0..share_count as usize {
        println!(
            "Point {}: ({}, {})",
            position + 1,
            shares_collection[position].0,
            shares_collection[position].1
        );
    }

    println!("\nRecovery requires {} shares", threshold);

    let needed = threshold as usize;
    let mut x_coords: Vec<i128> = vec![0; needed];
    let mut y_coords: Vec<i128> = vec![0; needed];

    for idx in 0..needed {
        x_coords[idx] = shares_collection[idx].0 as i128;
        y_coords[idx] = shares_collection[idx].1 as i128;
    }

    let recovered_value = restore_secret(&x_coords, &y_coords, PRIME as i128);
    println!("Initial Secret: {}", initial_secret);
    println!("Restored Secret: {}", recovered_value);

    if (initial_secret as i128 % PRIME as i128) == recovered_value {
        println!("✓ Recovery successful!");
    } else {
        println!("✗ Recovery unsuccessful!");
    }
}
