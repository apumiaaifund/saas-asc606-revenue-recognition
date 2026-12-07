#![forbid(unsafe_code)]
pub fn allocate_asc606(contract_c: i128, ssp_a_c: i128, ssp_b_c: i128, months: i128, elapsed_m: i128) -> Option<(i128, i128, i128, bool)> {
    if contract_c < 0 || ssp_a_c <= 0 || ssp_b_c <= 0 || months <= 0 || elapsed_m < 0 || elapsed_m > months { return None; }
    let tot_ssp = ssp_a_c + ssp_b_c;
    let alloc_a = (contract_c * ssp_a_c) / tot_ssp;
    let alloc_b = contract_c - alloc_a;
    let rec_b = (alloc_b * elapsed_m) / months;
    let def_b = alloc_b - rec_b;
    Some((alloc_a + rec_b, def_b, alloc_a + rec_b + def_b, alloc_a + rec_b + def_b == contract_c))
}
#[cfg(test)]
mod tests { use super::*; #[test] fn t() { assert!(allocate_asc606(12_000_000, 2_000_000, 10_000_000, 12, 6).unwrap().3); } }
