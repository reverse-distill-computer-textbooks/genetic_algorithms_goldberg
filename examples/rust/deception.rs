//! Two-bit search: compare a weak marginal signal to the joint optimum.
fn sign(mask: usize, word: usize) -> i32 {
    if (mask & word).count_ones() % 2 == 0 { 1 } else { -1 }
}

fn spectrum(table: &[i32; 4]) -> [i32; 4] {
    std::array::from_fn(|m| table.iter().enumerate().map(|(x, f)| f * sign(m, x)).sum())
}

fn validate(table: &[i32; 4]) -> usize {
    let w = spectrum(table);
    for (x, &f) in table.iter().enumerate() {
        assert_eq!(w.iter().enumerate().map(|(m, c)| c * sign(m, x)).sum::<i32>(), 4 * f);
    }
    let mut checks = 0;
    for fixed in 0_usize..4 {
        for pattern in 0..4 {
            if pattern & !fixed != 0 { continue; }
            let direct: Vec<_> = table.iter().enumerate()
                .filter_map(|(x, &f)| (x & fixed == pattern).then_some(f)).collect();
            let numerator: i32 = w.iter().enumerate()
                .filter(|(m, _)| m & !fixed == 0)
                .map(|(m, c)| c * sign(m, pattern)).sum();
            assert_eq!(direct.len(), 1 << (2 - fixed.count_ones()));
            assert_eq!(numerator * direct.len() as i32, 4 * direct.iter().sum::<i32>());
            checks += 1;
        }
    }
    checks
}

fn main() {
    let mut cases = 0;
    for packed in 0..8_i32.pow(4) {
        let table = std::array::from_fn(|i| (packed >> (3 * i)) & 7);
        cases += validate(&table);
    }
    let deceptive = [8, 5, 5, 0, 5, 0, 0, 10];
    let w: [i32; 8] = std::array::from_fn(|m| deceptive.iter().enumerate().map(|(x, f)| f * sign(m, x)).sum());
    assert!([1, 2, 4].iter().all(|&m| w[m] > 0));
    assert_eq!(deceptive.iter().enumerate().max_by_key(|(_, f)| *f).unwrap().0, 7);
    println!("schema checks: {cases}; reconstruction checks: {}", 8_i32.pow(4) * 4);
    println!("Walsh numerators: {w:?}; denominator: 8");
    println!("marginal choice: 000 (fitness 8); joint optimum: 111 (fitness 10)");
}
