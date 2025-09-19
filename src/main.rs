use base64;
use std::collections::HashMap;
use std::fs::File;

fn calculate_letter_frequency(input_string: &str) -> HashMap<char, f64> {
    let mut frequency_map: HashMap<char, usize> = HashMap::new();
    let mut total_letters = 0;

    // Iterate over each character in the input string
    for ch in input_string.chars() {
        // Count the frequency of each letter
        if ch.is_alphabetic() {
            *frequency_map.entry(ch.to_ascii_lowercase()).or_insert(0) += 1;
            total_letters += 1;
        }
    }

    // Normalize the frequencies, handling the case of division by zero
    let mut normalized_frequency_map: HashMap<char, f64> = HashMap::new();
    for (letter, count) in frequency_map.iter() {
        let normalized_frequency = if total_letters == 0 {
            0.0 // If there are no letters, set the frequency to 0
        } else {
            *count as f64 / total_letters as f64 // Otherwise, calculate the normalized frequency
        };
        normalized_frequency_map.insert(*letter, normalized_frequency);
    }

    normalized_frequency_map
}

fn english_letter_frequency() -> HashMap<char, f64> {
    let mut frequency_map: HashMap<char, f64> = HashMap::new();

    // English letter frequency distribution (based on typical values)
    frequency_map.insert('a', 0.08167);
    frequency_map.insert('b', 0.01492);
    frequency_map.insert('c', 0.02782);
    frequency_map.insert('d', 0.04253);
    frequency_map.insert('e', 0.12702);
    frequency_map.insert('f', 0.02228);
    frequency_map.insert('g', 0.02015);
    frequency_map.insert('h', 0.06094);
    frequency_map.insert('i', 0.06966);
    frequency_map.insert('j', 0.00153);
    frequency_map.insert('k', 0.00772);
    frequency_map.insert('l', 0.04025);
    frequency_map.insert('m', 0.02406);
    frequency_map.insert('n', 0.06749);
    frequency_map.insert('o', 0.07507);
    frequency_map.insert('p', 0.01929);
    frequency_map.insert('q', 0.00095);
    frequency_map.insert('r', 0.05987);
    frequency_map.insert('s', 0.06327);
    frequency_map.insert('t', 0.09056);
    frequency_map.insert('u', 0.02758);
    frequency_map.insert('v', 0.00978);
    frequency_map.insert('w', 0.02360);
    frequency_map.insert('x', 0.00150);
    frequency_map.insert('y', 0.01974);
    frequency_map.insert('z', 0.00074);

    frequency_map
}

fn calculate_score(input_string: &str) -> f64 {
    let letter_frequency = calculate_letter_frequency(input_string);
    let english_frequency = english_letter_frequency();

    let mut score = 0.0;
    let mut total_letters = 0;

    // Calculate score based on the absolute difference in frequencies
    for (letter, frequency) in &letter_frequency {
        if let Some(english_freq) = english_frequency.get(letter) {
            score += (*english_freq - (*frequency as f64)).abs();
            total_letters += 1;
        }
    }

    // Normalize the score by the number of letters in the string
    if total_letters > 0 {
        score /= total_letters as f64;
    } else {
        score = 1.0;
    }

    1.0 - score // Invert the score so that higher scores indicate better matches
}
fn hex_string_to_bytes(hex_string: &str) -> Vec<u8> {

    let mut bytes = Vec::new();
    let mut index = 0;

    while index < hex_string.len() {
        let byte_str = &hex_string[index..index + 2];
        match u8::from_str_radix(byte_str, 16) {
            Ok(byte) => bytes.push(byte),
            Err(_) => println!("Failed decoding."),
        }
        index += 2;
    }

    return bytes;
}

fn bytes_to_hex_string(bytes: &[u8]) -> String {
    let hex_chars: Vec<String> = bytes.iter().map(|b| format!("{:02x}", b)).collect();
    hex_chars.join("")
}

fn bytes_to_base64(bytes: &Vec<u8>) -> String {
    return base64::encode(bytes);
}

fn xor_bytes(bytes_a: &Vec<u8>, bytes_b: &Vec<u8>) -> Vec<u8> {
    let xor_bytes: Vec<u8> =bytes_a
        .iter()
        .zip(bytes_b.iter())
        .map(|(&x1, &x2)| x1 ^ x2)
        .collect();
    return xor_bytes;
}

fn main() {
    println!("Hello, world!");

    let hex_string = "49276d206b696c6c696e6720796f757220627261696e206c696b65206120706f69736f6e6f7573206d757368726f6f6d";
    let base64 = "SSdtIGtpbGxpbmcgeW91ciBicmFpbiBsaWtlIGEgcG9pc29ub3VzIG11c2hyb29t";

    let bytes = hex_string_to_bytes(hex_string);
    println!("Hex string: {}", hex_string);
    println!("Raw bytes: {:?}", bytes);
    println!("Base64 {}", bytes_to_base64(&bytes));
    println!("Base64 {}", base64);
}
#[test]
fn test_set1_challenge1() {
    let hex_string = "49276d206b696c6c696e6720796f757220627261696e206c696b65206120706f69736f6e6f7573206d757368726f6f6d";
    let given_base64 = "SSdtIGtpbGxpbmcgeW91ciBicmFpbiBsaWtlIGEgcG9pc29ub3VzIG11c2hyb29t";
    let bytes = hex_string_to_bytes(hex_string);
    let base64 = bytes_to_base64(&bytes);

    assert_eq!(base64, given_base64);
}

#[test]
fn test_set1_challenge2() {
    let input_string1 = "1c0111001f010100061a024b53535009181c";
    let input_string2 = "686974207468652062756c6c277320657965";
    let exp_xor_result = "746865206b696420646f6e277420706c6179";
    let input_bytes1 =  hex_string_to_bytes(&input_string1);
    let input_bytes2 =  hex_string_to_bytes(&input_string2);

    let xor_result = xor_bytes(&input_bytes1, &input_bytes2);
    let result_string = bytes_to_hex_string(&xor_result);

    assert_eq!(result_string, exp_xor_result);
}

#[test]
fn test_set1_challenge3() {
    // Single byte XOR cipher
    let enc_hex_string = "1b37373331363f78151b7f2b783431333d78397828372d363c78373e783a393b3736";
    let enc_hex_bytes = hex_string_to_bytes(&enc_hex_string);

    let length = enc_hex_bytes.len();
    let mut base_score = 0.0;
    let mut candidate = 0;
    let mut key_byte : u8;
    for n in 0..=127 {
        key_byte = n as u8;
        let bytes: Vec<u8> = vec![key_byte; length];
        let xor_result = xor_bytes(&bytes, &enc_hex_bytes);
        let s = String::from_utf8_lossy(&xor_result);

        let score = calculate_score(&s);
        if score > base_score {
            candidate = n;
            base_score = score;
        }
        // println!("The candidate value: {} encoded as {:x}", result_string, n);
        println!("The candidate value: {:x} has score {}", n, score);
    }

    key_byte = candidate as u8;
    let bytes: Vec<u8> = vec![key_byte; length];
    let xor_result = xor_bytes(&bytes, &enc_hex_bytes);
    let s = String::from_utf8_lossy(&xor_result);
    println!("The candidate value: {:x} has score {} and {}", candidate, base_score, s);
}

#[test]
fn test_set1_challenge4() {
    // Open the relevant file in rust
    let mut file = File::open("4.txt")?;
}
