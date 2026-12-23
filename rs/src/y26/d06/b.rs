use super::*;

#[aoc_proc::aoc_run(26-06b)]
pub fn run(input: impl AsRef<str>) -> Result<String, BoxError> {
    Ok(format!(
        "{:?}",
        run_find_coord(
            input,
            Position::new(47, 30),
            Position::new(29, 59),
            Position::new(56, 35),
            2026,
        )?
    ))
}
// Use the coordinates printed to triangulate where ID 2026 should be given:
// The light with ID 1 goes at coordinates 47,30.
// The light with ID 2 goes at coordinates 29,59.
// The light with ID 3 goes at coordinates 56,35.
//
// Answer: 31,53

// The light with ID 1 goes at coordinates 11,20.
// The light with ID 2 goes at coordinates 10,22.
// The light with ID 3 goes at coordinates 12,20.
//
// Answer: 12,22
