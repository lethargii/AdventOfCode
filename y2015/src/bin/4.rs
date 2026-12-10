use std::array;

fn f(x : u32, y : u32, z : u32) -> u32{
    return (x & y) | (!y & z);
}

fn g(x : u32, y : u32, z : u32) -> u32{
    return (z & x) | (!z & y);
}

fn h(x : u32, y : u32, z : u32) -> u32{
    return x ^ y ^ z;
}

fn i(x : u32, y : u32, z : u32) -> u32{
    return y ^ (x | !z);
}

fn md5(string: &String) -> String{
    let s : Vec<u32> = vec![7, 12, 17, 22,  7, 12, 17, 22,  7, 12, 17, 22,  7, 12, 17, 22, 5,  9, 14, 20,  5,  9, 14, 20,  5,  9, 14, 20,  5,  9, 14, 20, 4, 11, 16, 23,  4, 11, 16, 23,  4, 11, 16, 23,  4, 11, 16, 23, 6, 10, 15, 21,  6, 10, 15, 21,  6, 10, 15, 21,  6, 10, 15, 21];
    let k : [u32; 64] = array::from_fn(|i| (2_u64.pow(32)as f64 *  f64::sin(i as f64 + 1.).abs()).floor() as u32);
    let mut string_bytes : Vec<u8> = string.as_bytes().to_vec();
    string_bytes.push(0x80_u8);
    while string_bytes.len()%64 != 56 {
        string_bytes.push(0x00_u8);
    }
    (string.as_bytes().to_vec().len() as u64 * 8_u64).to_le_bytes().iter().for_each(|x| string_bytes.push(*x));
    let string_char : Vec<u32> =
        (0..string_bytes.len()/4)
        .map(|i| u32::from_le_bytes([string_bytes[4 * i], string_bytes[4 * i + 1], string_bytes[4 * i + 2], string_bytes[4 * i + 3]]))
        .collect();
    let mut a0 : u32 = 0x67452301;
    let mut b0 : u32 = 0xefcdab89;
    let mut c0 : u32 = 0x98badcfe;
    let mut d0 : u32 = 0x10325476;
    for l in 0..string_char.len()/16 {
        let mut a = a0;
        let mut b = b0;
        let mut c = c0;
        let mut d = d0;
        for j in 0..64 {
            let mut ff : u32 = match j{
                0..=15=> f(b, c, d),
                16..=31=> g(b, c, d),
                32..=47=> h(b, c, d),
                _=> i(b, c, d),
            };
            let g : u32 = match j{
                0..=15=> j as u32,
                16..=31=> (5 * j as u32 + 1) % 16,
                32..=47=> (3 * j as u32 + 5) % 16,
                _=> (7 * j as u32) % 16,
            };
            ff += a + k[j] + string_char[l*16 + g as usize] as u32;
            a = d;
            d = c;
            c = b;
            b += ff.rotate_left(s[j]);
        }
        a0 += a;
        b0 += b;
        c0 += c;
        d0 += d;
    }
    return [a0.to_le_bytes(), b0.to_le_bytes(), c0.to_le_bytes(), d0.to_le_bytes()].concat().iter().map(|x| format!("{:02x}", x)).collect();
}

fn main(){
    let input = "1".to_string();
    let num = 0;
    let string = input.to_string() + &num.to_string();
    let hash = md5(&string.to_string());
    // while &hash[..5] != "00000" {
    //     num += 1;
    //     hash = md5(input.to_string() + &num.to_string());
    // }
    println!("Première partie : {}", hash);
}
