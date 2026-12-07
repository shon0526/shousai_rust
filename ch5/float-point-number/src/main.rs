fn main() {
    let mut n: f32 = 42.42;
    let n_bits: u32 = n.to_bits();
    let sign_bit = n_bits >> 31;
    println!("sign_bit: {}", sign_bit);

    let exponent = n_bits >> 23;
    let exponent = exponent & 0xff;
    let exponent = exponent - 127;
    println!("exponent: {}", exponent);

    let mut mantissa = 1.0;

    for i in 0..23 {
        let mask = 1 << i;
        let one_at_bit = n_bits & mask;
        if one_at_bit != 0 {
            let i_ = i as f32;
            let weight = 2_f32.powf(i_ - 23.0);
            mantissa += weight;
        }
    }

    println!("mantissa: {}", mantissa);
}
