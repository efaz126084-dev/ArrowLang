use arrowlang::{checker, lower, parser, runtime::ChaserSoA};

#[test]
fn soa_invariants_push_swap_remove() {
    let mut s = ChaserSoA::new(0);
    for i in 0..13 {
        s.push(i as f32, i, i * 2);
        s.check_invariant();
    }
    assert_eq!(s.len(), 13);
    assert_eq!(s.health().len(), 13);
    s.swap_remove(0);
    s.check_invariant();
    assert_eq!(s.len(), 12);
    s.clear();
    s.check_invariant();
    assert_eq!(s.len(), 0);
}

#[test]
fn simd_remainder_never_drops() {
    for n in [13usize, 67, 0, 8, 9] {
        let mut s = ChaserSoA::new(n);
        let mut visited = 0usize;
        s.for_each_chunk8(|chunk, _off| {
            visited += chunk.len();
            for v in chunk.iter_mut() {
                *v += 1.0;
            }
        });
        assert_eq!(visited, n);
        if n > 0 {
            assert!(s.health().iter().all(|v| *v == 1.0));
        }
    }
}

#[test]
fn proven_bounds_only_for_fixed_arrays() {
    let src = "func f() { let arr: [u8; 64] = [0; 64]; let mut s = 0; for i in 0..64 { s += arr[i] as i32; } }";
    let p = parser::parse(src);
    let proven = checker::prove_for_loop_indexes(&p.program);
    assert_eq!(proven.len(), 1);
    assert_eq!(proven[0].array, "arr");
    assert_eq!(proven[0].length, 64);
}

#[test]
fn dynamic_and_mutated_index_not_proven() {
    let src_mut = "func f() { let arr: [u8; 64] = [0; 64]; let mut s = 0; for i in 0..64 { s += arr[i] as i32; i += 1; } }";
    let p = parser::parse(src_mut);
    assert!(checker::prove_for_loop_indexes(&p.program).is_empty());
    let src_dyn = "func g(n: usize) { let arr: [u8; 64] = [0; 64]; let mut s = 0; for i in 0..n { s += arr[i] as i32; } }";
    let p2 = parser::parse(src_dyn);
    assert!(checker::prove_for_loop_indexes(&p2.program).is_empty());
}
// `.rs`-emission assertions removed with the transpiler. Native
// equivalents: the SoA runtime stays tested above; array-loop programs
// lower (or reject cleanly) without panicking; special items reject loudly.
#[test]
fn native_lowering_handles_array_loops() {
    for src in [
        "func f() { let arr: [u8; 64] = [0; 64]; let mut s = 0; for i in 0..64 { s += arr[i] as i32; } }",
        "func f() { let arr: [u8; 64] = [0; 64]; let mut s = 0; for i in 0..64 { s += arr[i] as i32; i += 1; } }",
    ] {
        let parsed = parser::parse(src);
        assert!(parsed.errors.is_empty(), "{src}: {:?}", parsed.errors);
        let _ = lower::lower_program(&parsed.program, "perfidx");
    }
    let src = "pub mob Chaser { pub health: f32, pub speed: f32, }\nfunc main() {}";
    let parsed = parser::parse(src);
    let lp = lower::lower_program(&parsed.program, "perfsoa");
    assert!(!lp.native && !lp.reason.is_empty());
}
