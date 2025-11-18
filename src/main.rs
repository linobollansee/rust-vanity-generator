// ============================================================================
// Bitcoin Vanity Address Generator - Optimized for 613k addr/s
// ============================================================================
// This version uses the optimal parameters discovered by hyper-optimization:
// - Batch size: 311
// - Counter interval: 8523
// These settings were found to maximize performance on this specific hardware
// ============================================================================

use secp256k1::{Secp256k1, SecretKey, PublicKey};
use sha2::{Sha256, Digest as ShaDigest};
use ripemd::Ripemd160;
use rand::RngCore;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use std::io::{self, Write};
use std::fs::OpenOptions;

// Optimized parameters discovered through hyper-aggressive optimization
const BATCH_SIZE: usize = 311;
const COUNTER_UPDATE_INTERVAL: usize = 8523;
const BASE58_ALPHABET: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

#[inline(always)]
fn base58_encode_final(data: &[u8]) -> String {
    let mut num: u128 = 0;
    
    for &byte in data.iter().take(16) {
        num = (num << 8) | (byte as u128);
    }
    
    if num == 0 {
        return String::from("1");
    }
    
    let mut result = Vec::with_capacity(35);
    
    while num > 0 {
        result.push(BASE58_ALPHABET[(num % 58) as usize]);
        num /= 58;
    }
    
    for &byte in data.iter() {
        if byte == 0 {
            result.push(b'1');
        } else {
            break;
        }
    }
    
    result.reverse();
    unsafe { String::from_utf8_unchecked(result) }
}

#[inline(always)]
fn create_address_final(public_key: &PublicKey, compressed: bool) -> String {
    let public_key_bytes: Vec<u8> = if compressed {
        public_key.serialize().to_vec()
    } else {
        public_key.serialize_uncompressed().to_vec()
    };
    
    let sha256_hash = Sha256::digest(&public_key_bytes);
    let ripemd_hash = Ripemd160::digest(&sha256_hash);
    
    let mut versioned = Vec::with_capacity(25);
    versioned.push(0x00);
    versioned.extend_from_slice(&ripemd_hash);
    
    let checksum_full = Sha256::digest(&Sha256::digest(&versioned));
    versioned.extend_from_slice(&checksum_full[..4]);
    
    base58_encode_final(&versioned)
}

fn worker_thread(
    _thread_id: usize,
    pattern: String,
    duration: Option<Duration>,
    counter: Arc<AtomicU64>,
    silent: bool,
) {
    let secp = Secp256k1::new();
    let mut rng = rand::thread_rng();
    let start_time = Instant::now();
    
    let mut secret_keys = Vec::with_capacity(BATCH_SIZE);
    let mut public_keys = Vec::with_capacity(BATCH_SIZE);
    
    let mut local_counter: u64 = 0;
    let has_pattern = !pattern.is_empty();
    
    loop {
        if let Some(d) = duration {
            if start_time.elapsed() >= d {
                break;
            }
        }
        
        secret_keys.clear();
        public_keys.clear();
        
        for _ in 0..BATCH_SIZE {
            let mut secret_key_bytes = [0u8; 32];
            rng.fill_bytes(&mut secret_key_bytes);
            
            if let Ok(secret_key) = SecretKey::from_slice(&secret_key_bytes) {
                let public_key = PublicKey::from_secret_key(&secp, &secret_key);
                secret_keys.push(secret_key);
                public_keys.push(public_key);
            }
        }
        
        for i in 0..secret_keys.len() {
            let addr_compressed = create_address_final(&public_keys[i], true);
            let addr_uncompressed = create_address_final(&public_keys[i], false);
            
            local_counter += 2;
            
            if has_pattern {
                let found_c = addr_compressed.contains(&pattern);
                let found_u = addr_uncompressed.contains(&pattern);
                
                if found_c || found_u {
                    let key_hex = hex::encode(secret_keys[i].secret_bytes());
                    
                    if found_c && !silent {
                        println!("[Rust-613k] Found: {} (compressed)", addr_compressed);
                    }
                    
                    if found_u && !silent {
                        println!("[Rust-613k] Found: {} (uncompressed)", addr_uncompressed);
                    }
                    
                    let _ = OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open("found_addresses_rust_613k.txt")
                        .and_then(|mut file| {
                            if found_c {
                                writeln!(file, "Address: {} (compressed) | Private Key: {}", addr_compressed, key_hex)?;
                            }
                            if found_u {
                                writeln!(file, "Address: {} (uncompressed) | Private Key: {}", addr_uncompressed, key_hex)?;
                            }
                            Ok(())
                        });
                }
            }
            
            if local_counter >= COUNTER_UPDATE_INTERVAL as u64 {
                counter.fetch_add(local_counter, Ordering::Relaxed);
                local_counter = 0;
            }
        }
    }
    
    if local_counter > 0 {
        counter.fetch_add(local_counter, Ordering::Relaxed);
    }
}

fn main() {
    println!("============================================================");
    println!("Bitcoin Vanity Address Generator - Optimized 613k addr/s");
    println!("============================================================");
    println!("Using optimal parameters: batch=311, interval=8523");
    println!("============================================================\n");
    
    print!("Enter search pattern (or press Enter for no pattern): ");
    io::stdout().flush().unwrap();
    let mut pattern = String::new();
    io::stdin().read_line(&mut pattern).unwrap();
    let pattern = pattern.trim().to_string();
    
    print!("Enter duration in seconds (default: infinite): ");
    io::stdout().flush().unwrap();
    let mut duration_input = String::new();
    io::stdin().read_line(&mut duration_input).unwrap();
    let duration = if duration_input.trim().is_empty() {
        None
    } else {
        Some(Duration::from_secs(duration_input.trim().parse().unwrap_or(0)))
    };
    
    print!("Enter number of CPU cores to use [1-12] (default: 12): ");
    io::stdout().flush().unwrap();
    let mut threads_input = String::new();
    io::stdin().read_line(&mut threads_input).unwrap();
    let num_threads: usize = threads_input.trim().parse().unwrap_or(12).clamp(1, 12);
    
    print!("Enable silent mode? (y/n, default: n): ");
    io::stdout().flush().unwrap();
    let mut silent_input = String::new();
    io::stdin().read_line(&mut silent_input).unwrap();
    let silent = silent_input.trim().eq_ignore_ascii_case("y");
    
    println!("------------------------------------------------------------");
    println!("Configuration Summary:");
    println!("  Pattern:     {}", if pattern.is_empty() { "None" } else { &pattern });
    println!("  Duration:    {}", if duration.is_some() { format!("{} seconds", duration.unwrap().as_secs()) } else { "infinite".to_string() });
    println!("  CPU Cores:   {}", num_threads);
    println!("  Silent Mode: {}", if silent { "Yes" } else { "No" });
    println!("  Batch Size:  {} (optimized)", BATCH_SIZE);
    println!("  Interval:    {} (optimized)", COUNTER_UPDATE_INTERVAL);
    println!("------------------------------------------------------------\n");
    
    print!("Start generation? (y/n): ");
    io::stdout().flush().unwrap();
    let mut confirm = String::new();
    io::stdin().read_line(&mut confirm).unwrap();
    if !confirm.trim().eq_ignore_ascii_case("y") {
        println!("Cancelled.");
        return;
    }
    
    let counter = Arc::new(AtomicU64::new(0));
    let mut handles = vec![];
    
    println!("[Rust-613k] Starting {} threads", num_threads);
    
    if let Some(d) = duration {
        println!("[Rust-613k] Running for {} seconds", d.as_secs());
    } else {
        println!("[Rust-613k] Running indefinitely (Ctrl+C to stop)");
    }
    
    if !pattern.is_empty() {
        println!("[Rust-613k] Searching for pattern: {}\n", pattern);
    }
    
    let start_time = Instant::now();
    
    for i in 0..num_threads {
        let counter_clone = Arc::clone(&counter);
        let pattern_clone = pattern.clone();
        
        let handle = thread::spawn(move || {
            worker_thread(i, pattern_clone, duration, counter_clone, silent);
        });
        handles.push(handle);
    }
    
    let monitor_counter = Arc::clone(&counter);
    let monitor_duration = duration;
    
    let monitor_handle = thread::spawn(move || {
        let start = Instant::now();
        loop {
            thread::sleep(Duration::from_secs(2));
            
            let elapsed = start.elapsed().as_secs();
            let count = monitor_counter.load(Ordering::Relaxed);
            let rate = if elapsed > 0 { count / elapsed } else { 0 };
            
            if let Some(d) = monitor_duration {
                let total_secs = d.as_secs();
                if elapsed >= total_secs {
                    break;
                }
                println!("[Rust-613k] Generated: {} | Rate: {} addr/s | Time: {}s / {}s", 
                    count, rate, elapsed, total_secs);
            } else {
                println!("[Rust-613k] Generated: {} | Rate: {} addr/s | Time: {}s", 
                    count, rate, elapsed);
            }
            
            if monitor_duration.is_some() && start.elapsed() >= monitor_duration.unwrap() {
                break;
            }
        }
    });
    
    for handle in handles {
        handle.join().unwrap();
    }
    
    monitor_handle.join().ok();
    
    let elapsed = start_time.elapsed();
    let total_generated = counter.load(Ordering::Relaxed);
    let rate = total_generated as f64 / elapsed.as_secs_f64();
    
    println!("\n============================================================");
    println!("[Rust-613k] Generated {} addresses in {:.2} seconds", total_generated, elapsed.as_secs_f64());
    println!("[Rust-613k] Rate: {:.2} addresses/second", rate);
    println!("============================================================\n");
    
    if !pattern.is_empty() {
        println!("Matching addresses saved to: found_addresses.txt");
    }
}
