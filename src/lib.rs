pub fn find_collision(s: &str, p: u32, m: u64) -> String {
    let p_u128 = p as u128;
    let m_u128 = m as u128;

    // 1. Calculate target hash of the input string
    let mut target_hash: u128 = 0;
    let mut p_pow = 1u128;
    for &byte in s.as_bytes() {
        target_hash = (target_hash + (byte as u128 * p_pow)) % m_u128;
        p_pow = (p_pow * p_u128) % m_u128;
    }

    // 2. Precompute powers of p and "rollover" values for speed
    let mut p_pows = [0u128; 32];
    p_pows[0] = 1 % m_u128;
    for i in 1..32 {
        p_pows[i] = (p_pows[i - 1] * p_u128) % m_u128;
    }
    
    // Constant used to shift the second half of the string
    let p_16 = p_pows[16];

    // 3. Dynamic Scaling for Time Limit Defense
    // If m is small, a huge table is overkill.
    // Optimal table size via birthday paradox/ MITM is roughly sqrt(m).
    let optimal_a = (m as f64).sqrt() as usize;
    // Cap at 4,000,000 to heavily bound the execution time and allocation overhead!
    // 4 million takes ~60MB and initializes instantly.
    let table_size = optimal_a.saturating_mul(10).clamp(10_000, 4_000_000);
    
    let mut table: Vec<(u64, u32)> = Vec::with_capacity(table_size);

    let mut current_h_a = 0u128;
    // Base hash for "aaaaaaaaaaaaaaaa" (16 'a's)
    for i in 0..16 {
        current_h_a = (current_h_a + (97 * p_pows[i])) % m_u128;
    }

    let mut a_indices = [0u8; 16]; // Odometer for string 'a'
    for i in 0..table_size {
        table.push((current_h_a as u64, i as u32));

        // Increment odometer (base 26)
        for j in 0..16 {
            if a_indices[j] < 25 {
                a_indices[j] += 1;
                current_h_a = (current_h_a + p_pows[j]) % m_u128;
                break;
            } else {
                a_indices[j] = 0;
                // Subtract 25 * p^j to reset 'z' back to 'a'
                let sub = (25 * p_pows[j]) % m_u128;
                current_h_a = (current_h_a + m_u128 - sub) % m_u128;
            }
        }
    }

    // Sort to enable binary search
    table.sort_unstable_by_key(|&(h, _)| h);

    // 4. Phase 2: Search with the "Right" side (b)
    let mut current_h_b = 0u128;
    for i in 0..16 {
        current_h_b = (current_h_b + (97 * p_pows[i])) % m_u128;
    }

    let mut b_indices = [0u8; 16]; // Odometer for string 'b'
    loop {
        // Goal: target = (h_a + p^16 * h_b) % m
        // So: h_a = (target - p^16 * h_b) % m
        let term_b = (p_16 * current_h_b) % m_u128;
        let req_h_a = if target_hash >= term_b {
            target_hash - term_b
        } else {
            target_hash + m_u128 - term_b
        } as u64;

        // Binary search for req_h_a in Phase 1 table
        if let Ok(found_idx) = table.binary_search_by_key(&req_h_a, |&(h, _)| h) {
            // Found a potential match! Decode and verify.
            let a_idx = table[found_idx].1;
            let mut final_a = [97u8; 16];
            let mut temp_idx = a_idx;
            for k in 0..16 {
                final_a[k] += (temp_idx % 26) as u8;
                temp_idx /= 26;
            }

            let mut final_b = [97u8; 16];
            for k in 0..16 {
                final_b[k] += b_indices[k];
            }

            let mut result = String::with_capacity(32);
            result.push_str(std::str::from_utf8(&final_a).unwrap());
            result.push_str(std::str::from_utf8(&final_b).unwrap());

            if result != s {
                return result;
            }
        }

        // Increment odometer for 'b'
        for j in 0..16 {
            if b_indices[j] < 25 {
                b_indices[j] += 1;
                current_h_b = (current_h_b + p_pows[j]) % m_u128;
                break;
            } else {
                b_indices[j] = 0;
                let sub = (25 * p_pows[j]) % m_u128;
                current_h_b = (current_h_b + m_u128 - sub) % m_u128;
            }
        }
    }
}