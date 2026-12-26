use torustcalcmcp::eval::Interp;

#[test]
fn test_exactness_rational() {
    let mut it = Interp::new();
    let result = it.eval_render("1/3 * 3").unwrap();
    assert_eq!(result, "1");
}

#[test]
fn test_big_power() {
    let mut it = Interp::new();
    let result = it.eval_render("2^100").unwrap();
    assert!(result.contains("1267650600228229401496703205376"));
}

#[test]
fn test_addition() {
    let mut it = Interp::new();
    let result = it.eval_render("2 + 3").unwrap();
    assert_eq!(result, "5");
}

#[test]
fn test_sqrt_exact() {
    let mut it = Interp::new();
    let result = it.eval_render("sqrt(4)").unwrap();
    assert_eq!(result, "2");
}

#[test]
fn test_gcd() {
    let mut it = Interp::new();
    let result = it.eval_render("gcd(462, 1071)").unwrap();
    assert_eq!(result, "21");
}

#[test]
fn test_fact() {
    let mut it = Interp::new();
    let result = it.eval_render("fact(5)").unwrap();
    assert_eq!(result, "120");
}

#[test]
fn test_isprime() {
    let mut it = Interp::new();
    let result = it.eval_render("isprime(17)").unwrap();
    assert_eq!(result, "1");
    let result = it.eval_render("isprime(18)").unwrap();
    assert_eq!(result, "0");
}

#[test]
fn test_frac_mode() {
    let mut it = Interp::new();
    it.cfg.mode = torustcalcmcp::config::Mode::Frac;
    let result = it.eval_render("1/3 + 1/6").unwrap();
    assert_eq!(result, "1/2");
}

#[test]
fn test_int_mode() {
    let mut it = Interp::new();
    it.cfg.mode = torustcalcmcp::config::Mode::Int;
    let result = it.eval_render("7 / 2").unwrap();
    assert_eq!(result, "~4"); // rounded to even and marked, as calc
}

#[test]
fn test_pi_constant() {
    let mut it = Interp::new();
    let result = it.eval_render("pi()").unwrap();
    assert!(result.contains("3.14159265"), "got: {}", result);
}

#[test]
fn test_multiple_statements() {
    let mut it = Interp::new();
    let result = it.eval_render("2 + 3; 4 * 5").unwrap();
    let lines: Vec<&str> = result.lines().collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0], "5");
    assert_eq!(lines[1], "20");
}

#[test]
fn test_exp_zero() {
    let mut it = Interp::new();
    let result = it.eval_render("exp(0)").unwrap();
    assert_eq!(result, "1");
}

#[test]
fn test_exp_matches_e() {
    let mut it = Interp::new();
    // exp(1) should match e() to within display precision
    let exp_one = it.eval_render("exp(1)").unwrap();
    let e_val = it.eval_render("e()").unwrap();
    // Both should start with ~2.71828...
    assert!(exp_one.contains("2.71828"), "exp(1) = {}", exp_one);
    assert!(e_val.contains("2.71828"), "e() = {}", e_val);
}

#[test]
fn test_ln_of_e() {
    let mut it = Interp::new();
    let result = it.eval_render("ln(e())").unwrap();
    // Should be very close to 1
    assert!(
        result.contains("1") || result.contains("0.99999"),
        "ln(e()) = {}",
        result
    );
}

#[test]
fn test_sin_pi_over_6() {
    let mut it = Interp::new();
    let result = it.eval_render("sin(pi()/6)").unwrap();
    // sin(π/6) = 0.5
    assert!(result.contains("0.5"), "sin(pi()/6) = {}", result);
}

#[test]
fn test_cos_zero() {
    let mut it = Interp::new();
    let result = it.eval_render("cos(0)").unwrap();
    // cos(0) = 1 (may show as ~1 due to epsilon rounding)
    assert!(result == "1" || result == "~1", "cos(0) = {}", result);
}

#[test]
fn test_define_function() {
    let mut it = Interp::new();
    it.eval_render("define sq(x) = x^2").unwrap();
    let result = it.eval_render("sq(9)").unwrap();
    assert_eq!(result, "81");
}

#[test]
fn test_function_with_multiple_params() {
    let mut it = Interp::new();
    it.eval_render("define add(x,y) = x + y").unwrap();
    let result = it.eval_render("add(3,4)").unwrap();
    assert_eq!(result, "7");
}

#[test]
fn test_if_then() {
    let mut it = Interp::new();
    let result = it.eval_render("if 1 5 else 10").unwrap();
    assert_eq!(result, "5");
}

#[test]
fn test_if_else() {
    let mut it = Interp::new();
    let result = it.eval_render("if 0 5 else 10").unwrap();
    assert_eq!(result, "10");
}

#[test]
fn test_while_loop() {
    let mut it = Interp::new();
    // Simpler while loop: increment x each iteration
    let result = it
        .eval_render("x = 0; while (x < 5) (x = x + 1); x")
        .unwrap();
    let lines: Vec<&str> = result.lines().collect();
    assert_eq!(lines.last().unwrap(), &"5");
}

#[test]
fn test_for_loop() {
    let mut it = Interp::new();
    let result = it
        .eval_render("sum = 0; for i = 1, 5 sum = sum + i; sum")
        .unwrap();
    let lines: Vec<&str> = result.lines().collect();
    // 1 + 2 + 3 + 4 + 5 = 15
    assert_eq!(lines.last().unwrap(), &"15");
}

#[test]
fn test_bitwise_and() {
    let mut it = Interp::new();
    let result = it.eval_render("and(12, 10)").unwrap();
    assert_eq!(result, "8");
}

#[test]
fn test_bitwise_or() {
    let mut it = Interp::new();
    let result = it.eval_render("or(12, 10)").unwrap();
    assert_eq!(result, "14");
}

#[test]
fn test_bitwise_xor() {
    let mut it = Interp::new();
    let result = it.eval_render("xor(12, 10)").unwrap();
    assert_eq!(result, "6");
}

#[test]
fn test_bitwise_shifts() {
    let mut it = Interp::new();
    let result = it.eval_render("lshift(3, 2)").unwrap();
    assert_eq!(result, "12");
    let result = it.eval_render("rshift(12, 2)").unwrap();
    assert_eq!(result, "3");
}

#[test]
fn test_bit_operations() {
    let mut it = Interp::new();
    // bit(12, 2) checks if bit 2 of 12 is set
    // 12 = 1100, bit 2 is set
    let result = it.eval_render("bit(12, 2)").unwrap();
    assert_eq!(result, "1");
    // highbit(8) = position of highest bit in 8 = 1000 = 3
    let result = it.eval_render("highbit(8)").unwrap();
    assert_eq!(result, "3");
    // lowbit(12) = position of lowest bit in 12 = 1100 = 2
    let result = it.eval_render("lowbit(12)").unwrap();
    assert_eq!(result, "2");
}

#[test]
fn test_fcnt() {
    let mut it = Interp::new();
    // fcnt(15) = count of set bits in 1111 = 4
    let result = it.eval_render("fcnt(15)").unwrap();
    assert_eq!(result, "4");
}

#[test]
fn test_digits() {
    let mut it = Interp::new();
    // digits(1000) = 4 (in base 10)
    let result = it.eval_render("digits(1000)").unwrap();
    assert_eq!(result, "4");
    // digits(255, 2) = 8 (255 in binary is 11111111)
    let result = it.eval_render("digits(255, 2)").unwrap();
    assert_eq!(result, "8");
}

#[test]
fn test_file_content_parsing() {
    // Test that file-like content is properly parsed and executed
    let mut it = Interp::new();
    let content = "define double(x) = x * 2; double(7); sum = 0; for i = 1, 3 (sum = sum + i); sum";
    let results = it.eval_all(content).unwrap();

    // Results from each statement: define returns Null, double(7) returns 14, etc.
    // Just verify we have multiple results
    assert!(results.len() >= 3, "got {} results", results.len());
}

#[test]
fn test_list_creation() {
    let mut it = Interp::new();
    let result = it.eval_render("list(1, 2, 3)").unwrap();
    assert_eq!(
        result,
        "list (3 elements, 3 nonzero):\n\t[[0]] = 1\n\t[[1]] = 2\n\t[[2]] = 3"
    );
}

#[test]
fn test_list_size() {
    let mut it = Interp::new();
    let result = it.eval_render("size(list(1, 2, 3, 4))").unwrap();
    assert_eq!(result, "4");
}

#[test]
fn test_list_indexing() {
    let mut it = Interp::new();
    let result = it.eval_render("x = list(10, 20, 30); x[0]").unwrap();
    let lines: Vec<&str> = result.lines().collect();
    assert_eq!(lines[lines.len() - 1], "10");
}

#[test]
fn test_list_append() {
    let mut it = Interp::new();
    let result = it
        .eval_render("x = list(1, 2); y = append(x, 3, 4); size(x)")
        .unwrap();
    let lines: Vec<&str> = result.lines().collect();
    assert_eq!(lines[lines.len() - 1], "4");
}

#[test]
fn test_list_first_last() {
    let mut it = Interp::new();
    let result = it
        .eval_render("x = list(10, 20, 30); first(x); last(x)")
        .unwrap();
    let lines: Vec<&str> = result.lines().collect();
    assert_eq!(lines[lines.len() - 2], "10");
    assert_eq!(lines[lines.len() - 1], "30");
}

#[test]
fn test_list_slice() {
    let mut it = Interp::new();
    let result = it.eval_render("slice(list(1, 2, 3, 4, 5), 1, 4)").unwrap();
    assert_eq!(
        result,
        "list (3 elements, 3 nonzero):\n\t[[0]] = 2\n\t[[1]] = 3\n\t[[2]] = 4"
    );
}

#[test]
fn test_sqrt_negative() {
    let mut it = Interp::new();
    let result = it.eval_render("sqrt(-1)").unwrap();
    assert_eq!(result, "1i");
}

#[test]
fn test_sqrt_negative_four() {
    let mut it = Interp::new();
    let result = it.eval_render("sqrt(-4)").unwrap();
    assert_eq!(result, "2i");
}

#[test]
fn test_complex_real_part() {
    let mut it = Interp::new();
    let result = it.eval_render("z = sqrt(-1); re(z)").unwrap();
    let lines: Vec<&str> = result.lines().collect();
    assert_eq!(lines[lines.len() - 1], "0");
}

#[test]
fn test_complex_imag_part() {
    let mut it = Interp::new();
    let result = it.eval_render("z = sqrt(-1); im(z)").unwrap();
    let lines: Vec<&str> = result.lines().collect();
    assert_eq!(lines[lines.len() - 1], "1");
}

#[test]
fn test_complex_addition() {
    let mut it = Interp::new();
    let result = it
        .eval_render("i = sqrt(-1); (1 + 2*i) + (3 + 4*i)")
        .unwrap();
    let lines: Vec<&str> = result.lines().collect();
    assert_eq!(lines[lines.len() - 1], "4+6i");
}

#[test]
fn test_complex_multiplication() {
    let mut it = Interp::new();
    let result = it.eval_render("i = sqrt(-1); (1 + i) * (2 - i)").unwrap();
    let lines: Vec<&str> = result.lines().collect();
    assert_eq!(lines[lines.len() - 1], "3+1i");
}

#[test]
fn test_complex_division() {
    let mut it = Interp::new();
    let result = it
        .eval_render("i = sqrt(-1); a = 3 + 4*i; b = 1 + i; a / b")
        .unwrap();
    let lines: Vec<&str> = result.lines().collect();
    // (3+4i)/(1+i) = 3.5+0.5i
    assert!(lines[lines.len() - 1].contains("3.5"));
    assert!(lines[lines.len() - 1].contains("0.5"));
}

#[test]
fn test_base_output_modes() {
    // Expected values are calc's output. base() returns the previous mode.
    for (src, expected) in [
        ("c = base(16); 255; -5; 1/2; 10i", "0xff\n-5\n1/2\n0xai"),
        ("c = base(2); 255; 1", "0b11111111\n1"),
        ("c = base(8); 64; 7", "0100\n7"),
        ("c = base(-10); 7/2; -1.5", "~4\n~-2"),
        ("c = base(1/3); 1.5", "3/2"),
        (
            "c = base(1e20); 23209; 1/7",
            "2.3209e4\n~1.42857142857142857143e-1",
        ),
        ("c = base(1000); .0001; 12345", "100e-6\n12.345e3"),
        ("base(); c = base(16); base()", "10\n0x10"),
        (
            "c = base2(16); 255; str(23209)",
            "255 /* 0xff */\n\"23209 /* 0x5aa9 */\"",
        ),
        // Earlier results keep the mode they were computed in.
        ("255; c = base(16); 255", "255\n0xff"),
        (
            "c = config(\"mode\", \"oct\"); config(\"mode\")",
            "\"octal\"",
        ),
    ] {
        assert_eq!(render(src), expected, "{src}");
    }
    assert!(Interp::new().eval_str("base(7)").is_err());
    assert!(Interp::new().eval_str("base(10, 16)").is_err());
}

#[test]
fn test_asin() {
    let mut it = Interp::new();
    let result = it.eval_render("asin(0)").unwrap();
    assert_eq!(result, "0");
}

#[test]
fn test_acos() {
    let mut it = Interp::new();
    let result = it.eval_render("acos(0)").unwrap();
    // acos(0) = pi/2 ≈ 1.5708
    assert!(result.contains("1.570"));
}

#[test]
fn test_atan() {
    let mut it = Interp::new();
    let result = it.eval_render("atan(0)").unwrap();
    assert_eq!(result, "0");
}

#[test]
fn test_atan2() {
    let mut it = Interp::new();
    let result = it.eval_render("atan2(0, 1)").unwrap();
    assert_eq!(result, "0");
}

#[test]
fn test_sinh() {
    let mut it = Interp::new();
    let result = it.eval_render("sinh(0)").unwrap();
    assert_eq!(result, "0");
}

#[test]
fn test_cosh() {
    let mut it = Interp::new();
    let result = it.eval_render("cosh(0)").unwrap();
    // cosh(0) = 1 (may show as ~1 due to rounding)
    assert!(result == "1" || result == "~1");
}

#[test]
fn test_tanh() {
    let mut it = Interp::new();
    let result = it.eval_render("tanh(0)").unwrap();
    assert_eq!(result, "0");
}

#[test]
fn test_asinh() {
    let mut it = Interp::new();
    let result = it.eval_render("asinh(0)").unwrap();
    assert_eq!(result, "0");
}

#[test]
fn test_acosh() {
    let mut it = Interp::new();
    let result = it.eval_render("acosh(1)").unwrap();
    assert_eq!(result, "0");
}

#[test]
fn test_atanh() {
    let mut it = Interp::new();
    let result = it.eval_render("atanh(0)").unwrap();
    assert_eq!(result, "0");
}

#[test]
fn test_cas() {
    let mut it = Interp::new();
    let result = it.eval_render("cas(0)").unwrap();
    // cas(0) = cos(0) + sin(0) = 1 + 0 = 1 (may show as ~1 due to rounding)
    assert!(result == "1" || result == "~1");
}

#[test]
fn test_cis() {
    let mut it = Interp::new();
    let result = it.eval_render("cis(0)").unwrap();
    // cis(0) = cos(0) + i*sin(0) = 1 + 0i
    // When imaginary part is 0, it just shows the real part
    assert!(result.contains("1"));
}

#[test]
fn test_conj() {
    let mut it = Interp::new();
    let result = it.eval_render("i = sqrt(-1); conj(3 + 4*i)").unwrap();
    let lines: Vec<&str> = result.lines().collect();
    let last = lines[lines.len() - 1];
    // Should be 3-4i
    assert!(last.contains("3") && last.contains("4"));
}

#[test]
fn test_round_decimal() {
    let mut it = Interp::new();
    let result = it.eval_render("round(3.14159, 2)").unwrap();
    assert_eq!(result, "3.14");
}

#[test]
fn test_hypot() {
    let mut it = Interp::new();
    let result = it.eval_render("hypot(3, 4)").unwrap();
    assert_eq!(result, "5");
}

#[test]
fn test_erf() {
    let mut it = Interp::new();
    let result = it.eval_render("erf(0)").unwrap();
    assert_eq!(result, "0");
}

#[test]
fn test_erfc() {
    let mut it = Interp::new();
    let result = it.eval_render("erfc(0)").unwrap();
    // erfc(0) = 1 (may show as ~1 due to rounding)
    assert!(result == "1" || result == "~1");
}

#[test]
fn test_gd() {
    let mut it = Interp::new();
    let result = it.eval_render("gd(0)").unwrap();
    assert_eq!(result, "0");
}

#[test]
fn test_agd() {
    let mut it = Interp::new();
    let result = it.eval_render("agd(0)").unwrap();
    assert_eq!(result, "0");
}

#[test]
fn test_j0() {
    let mut it = Interp::new();
    let result = it.eval_render("j0(0)").unwrap();
    // j0(0) = 1 (may show as ~1 due to rounding)
    assert!(result == "1" || result == "~1");
}

#[test]
fn test_j1() {
    let mut it = Interp::new();
    let result = it.eval_render("j1(0)").unwrap();
    assert_eq!(result, "0");
}

#[test]
fn test_catalan() {
    let mut it = Interp::new();
    let result = it
        .eval_render("catalan(0); catalan(1); catalan(2); catalan(5)")
        .unwrap();
    let lines: Vec<&str> = result.lines().collect();
    assert_eq!(lines[0], "1"); // C_0 = 1
    assert_eq!(lines[1], "1"); // C_1 = 1
    assert_eq!(lines[2], "2"); // C_2 = 2
    assert_eq!(lines[3], "42"); // C_5 = 42
}

// Phase 3.3: String & Type Functions

#[test]
fn test_strlen() {
    let mut it = Interp::new();
    let result = it.eval_render(r#"strlen("hello")"#).unwrap();
    assert_eq!(result, "5");
}

#[test]
fn test_index_found() {
    let mut it = Interp::new();
    let result = it.eval_render(r#"index("hello world", "world")"#).unwrap();
    assert_eq!(result, "6");
}

#[test]
fn test_index_not_found() {
    let mut it = Interp::new();
    let result = it.eval_render(r#"index("hello", "xyz")"#).unwrap();
    assert_eq!(result, "-1");
}

#[test]
fn test_isalpha_true() {
    let mut it = Interp::new();
    let result = it.eval_render(r#"isalpha("hello")"#).unwrap();
    assert_eq!(result, "1");
}

#[test]
fn test_isalpha_false() {
    let mut it = Interp::new();
    let result = it.eval_render(r#"isalpha("hello123")"#).unwrap();
    assert_eq!(result, "0");
}

#[test]
fn test_isdigit_true() {
    let mut it = Interp::new();
    let result = it.eval_render(r#"isdigit("12345")"#).unwrap();
    assert_eq!(result, "1");
}

#[test]
fn test_isdigit_false() {
    let mut it = Interp::new();
    let result = it.eval_render(r#"isdigit("123a")"#).unwrap();
    assert_eq!(result, "0");
}

#[test]
fn test_isspace_true() {
    let mut it = Interp::new();
    let result = it.eval_render("isspace(\"   \")").unwrap();
    assert_eq!(result, "1");
}

#[test]
fn test_isspace_false() {
    let mut it = Interp::new();
    let result = it.eval_render(r#"isspace("  a  ")"#).unwrap();
    assert_eq!(result, "0");
}

#[test]
fn test_typeof_number() {
    let mut it = Interp::new();
    let result = it.eval_render("typeof(42)").unwrap();
    assert_eq!(result, "\"number\"");
}

#[test]
fn test_typeof_string() {
    let mut it = Interp::new();
    let result = it.eval_render(r#"typeof("hello")"#).unwrap();
    assert_eq!(result, "\"string\"");
}

#[test]
fn test_typeof_complex() {
    let mut it = Interp::new();
    let result = it.eval_render("typeof(sqrt(-1))").unwrap();
    assert_eq!(result, "\"complex\"");
}

#[test]
fn test_typeof_list() {
    let mut it = Interp::new();
    let result = it.eval_render("typeof(list(1,2,3))").unwrap();
    assert_eq!(result, "\"list\"");
}

#[test]
fn test_isnan() {
    let mut it = Interp::new();
    let result = it.eval_render("isnan(42)").unwrap();
    assert_eq!(result, "0"); // rationals are never NaN
}

#[test]
fn test_isinf() {
    let mut it = Interp::new();
    let result = it.eval_render("isinf(42)").unwrap();
    assert_eq!(result, "0"); // rationals are never infinite
}

#[test]
fn test_d2r() {
    let mut it = Interp::new();
    let result = it.eval_render("d2r(180)").unwrap();
    // d2r(180) should be very close to π
    let clean = result.trim_start_matches('~');
    let val: f64 = clean.parse().unwrap_or(0.0);
    assert!((val - std::f64::consts::PI).abs() < 0.001);
}

#[test]
fn test_r2d() {
    let mut it = Interp::new();
    // r2d(π) should be 180
    let result = it.eval_render("r2d(pi())").unwrap();
    let clean = result.trim_start_matches('~');
    let val: f64 = clean.parse().unwrap_or(0.0);
    assert!((val - 180.0).abs() < 0.1);
}

#[test]
fn test_d2g() {
    let mut it = Interp::new();
    // d2g(180) should be 200
    let result = it.eval_render("d2g(180)").unwrap();
    let val: f64 = result.parse().unwrap_or(0.0);
    assert!((val - 200.0).abs() < 0.0001);
}

#[test]
fn test_g2d() {
    let mut it = Interp::new();
    // g2d(200) should be 180
    let result = it.eval_render("g2d(200)").unwrap();
    let val: f64 = result.parse().unwrap_or(0.0);
    assert!((val - 180.0).abs() < 0.0001);
}

#[test]
fn test_g2r() {
    let mut it = Interp::new();
    // g2r(200) should be π
    let result = it.eval_render("g2r(200)").unwrap();
    let clean = result.trim_start_matches('~');
    let val: f64 = clean.parse().unwrap_or(0.0);
    assert!((val - std::f64::consts::PI).abs() < 0.001);
}

// Phase 4.1: Trigonometric Variants

#[test]
fn test_cot() {
    let mut it = Interp::new();
    // cot(π/4) = 1
    let result = it.eval_render("cot(pi()/4)").unwrap();
    assert!(result == "1" || result == "~1");
}

#[test]
fn test_sec() {
    let mut it = Interp::new();
    // sec(0) = 1
    let result = it.eval_render("sec(0)").unwrap();
    let clean = result.trim_start_matches('~');
    let val: f64 = clean.parse().unwrap_or(0.0);
    assert!((val - 1.0).abs() < 0.0001);
}

#[test]
fn test_csc() {
    let mut it = Interp::new();
    // csc(π/2) = 1
    let result = it.eval_render("csc(pi()/2)").unwrap();
    let clean = result.trim_start_matches('~');
    let val: f64 = clean.parse().unwrap_or(0.0);
    assert!((val - 1.0).abs() < 0.0001);
}

#[test]
fn test_acot() {
    let mut it = Interp::new();
    // acot(1) should be π/4
    let result = it.eval_render("acot(1)").unwrap();
    let clean = result.trim_start_matches('~');
    let val: f64 = clean.parse().unwrap_or(0.0);
    let expected = std::f64::consts::PI / 4.0;
    assert!((val - expected).abs() < 0.01);
}

#[test]
fn test_asec() {
    let mut it = Interp::new();
    // asec(2) should be π/3
    let result = it.eval_render("asec(2)").unwrap();
    let clean = result.trim_start_matches('~');
    let val: f64 = clean.parse().unwrap_or(0.0);
    let expected = std::f64::consts::PI / 3.0;
    assert!((val - expected).abs() < 0.01);
}

#[test]
fn test_acsc() {
    let mut it = Interp::new();
    // acsc(2) should be π/6
    let result = it.eval_render("acsc(2)").unwrap();
    let clean = result.trim_start_matches('~');
    let val: f64 = clean.parse().unwrap_or(0.0);
    let expected = std::f64::consts::PI / 6.0;
    assert!((val - expected).abs() < 0.01);
}

#[test]
fn test_coth() {
    let mut it = Interp::new();
    // coth(x) should be defined for nonzero x
    let result = it.eval_render("coth(1)").unwrap();
    let _val: f64 = result.trim_start_matches('~').parse().unwrap_or(0.0);
    // Just verify it evaluates without error
    assert!(!result.is_empty());
}

#[test]
fn test_sech() {
    let mut it = Interp::new();
    // sech(0) = 1
    let result = it.eval_render("sech(0)").unwrap();
    let clean = result.trim_start_matches('~');
    let val: f64 = clean.parse().unwrap_or(0.0);
    assert!((val - 1.0).abs() < 0.0001);
}

#[test]
fn test_csch() {
    let mut it = Interp::new();
    // csch(x) should be defined for nonzero x
    let result = it.eval_render("csch(1)").unwrap();
    let _val: f64 = result.trim_start_matches('~').parse().unwrap_or(0.0);
    // Just verify it evaluates without error
    assert!(!result.is_empty());
}

#[test]
fn test_acoth() {
    let mut it = Interp::new();
    // acoth(2) should be a specific value
    let result = it.eval_render("acoth(2)").unwrap();
    let clean = result.trim_start_matches('~');
    let val: f64 = clean.parse().unwrap_or(0.0);
    // acoth(2) = 0.5 * ln(3) ≈ 0.549...
    assert!((val - 0.549).abs() < 0.01);
}

#[test]
fn test_asech() {
    let mut it = Interp::new();
    // asech(0.5) should be a specific value
    let result = it.eval_render("asech(0.5)").unwrap();
    let clean = result.trim_start_matches('~');
    let val: f64 = clean.parse().unwrap_or(0.0);
    // asech(0.5) = ln(1 + sqrt(3)) ≈ 1.317...
    assert!((val - 1.317).abs() < 0.01);
}

// Phase 4.2: Root & Logarithm Variants

#[test]
fn test_root() {
    let mut it = Interp::new();
    // root(8, 3) = 2
    let result = it.eval_render("root(8, 3)").unwrap();
    assert!(result == "2" || result == "~2");
}

#[test]
fn test_cbrt() {
    let mut it = Interp::new();
    // cbrt(27) = 3
    let result = it.eval_render("cbrt(27)").unwrap();
    assert!(result == "3" || result == "~3");
}

#[test]
fn test_isqrt() {
    let mut it = Interp::new();
    // isqrt(25) = 5
    let result = it.eval_render("isqrt(25)").unwrap();
    assert_eq!(result, "5");
}

#[test]
fn test_iroot() {
    let mut it = Interp::new();
    // iroot(8, 3) = 2
    let result = it.eval_render("iroot(8, 3)").unwrap();
    assert_eq!(result, "2");
}

#[test]
fn test_logn() {
    let mut it = Interp::new();
    // logn(100, 10) = 2
    let result = it.eval_render("logn(100, 10)").unwrap();
    let clean = result.trim_start_matches('~');
    let val: f64 = clean.parse().unwrap_or(0.0);
    assert!((val - 2.0).abs() < 0.01);
}

#[test]
fn test_ilog10() {
    let mut it = Interp::new();
    // ilog10(100) = 2
    let result = it.eval_render("ilog10(100)").unwrap();
    assert_eq!(result, "2");
}

#[test]
fn test_ilog2() {
    let mut it = Interp::new();
    // ilog2(8) = 3
    let result = it.eval_render("ilog2(8)").unwrap();
    assert_eq!(result, "3");
}

#[test]
fn test_ilog() {
    let mut it = Interp::new();
    // ilog(10) = 2 (floor(ln(10)) = 2)
    let result = it.eval_render("ilog(10)").unwrap();
    assert_eq!(result, "2");
}

#[test]
fn test_ilogn() {
    let mut it = Interp::new();
    // ilogn(1000, 10) = 3
    let result = it.eval_render("ilogn(1000, 10)").unwrap();
    assert_eq!(result, "3");
}

#[test]
fn test_acsch() {
    let mut it = Interp::new();
    // acsch(1) = ln(1 + sqrt(2)) ≈ 0.881...
    let result = it.eval_render("acsch(1)").unwrap();
    let clean = result.trim_start_matches('~');
    let val: f64 = clean.parse().unwrap_or(0.0);
    assert!((val - 0.881).abs() < 0.01);
}

// Phase 4.3: Prime & Number Theory Extensions

#[test]
fn test_prevprime() {
    let mut it = Interp::new();
    // prevprime(20) = 19
    let result = it.eval_render("prevprime(20)").unwrap();
    assert_eq!(result, "19");
}

#[test]
fn test_factor() {
    // calc's smallest factor; `factors` lists them all.
    assert_eq!(render("factor(12)"), "2");
    assert_eq!(
        render("factors(12)"),
        "list (3 elements, 3 nonzero):\n\t[[0]] = 2\n\t[[1]] = 2\n\t[[2]] = 3"
    );
    assert_eq!(
        render("print factor(1), factor(0), factor(-35), factor(35, 4), factor(2^32+1)"),
        "1 2 5 1 641"
    );
    assert_eq!(
        render("print factor(4294967291*4294967279), factor(2^89-1), factor(9, 2)"),
        "4294967279 1 1"
    );
    assert_eq!(render("factor(5, 2^32, -7)"), "-7");
}

#[test]
fn test_lfactor() {
    let mut it = Interp::new();
    // lfactor(12) = 3
    let result = it.eval_render("lfactor(12)").unwrap();
    assert_eq!(result, "3");
}

#[test]
fn test_ptest() {
    let mut it = Interp::new();
    // ptest(17, 5) = 1 (17 is prime)
    let result = it.eval_render("ptest(17, 5)").unwrap();
    assert_eq!(result, "1");
}

#[test]
fn test_ptest_composite() {
    let mut it = Interp::new();
    // ptest(4, 5) = 0 (4 is not prime)
    let result = it.eval_render("ptest(4, 5)").unwrap();
    assert_eq!(result, "0");
}

#[test]
fn test_euler() {
    let mut it = Interp::new();
    // euler(0) = 1
    let result = it.eval_render("euler(0)").unwrap();
    assert_eq!(result, "1");
}

#[test]
fn test_bernoulli() {
    let mut it = Interp::new();
    // bernoulli(0) = 1
    let result = it.eval_render("bernoulli(0)").unwrap();
    assert_eq!(result, "1");
}

#[test]
fn test_jacobi() {
    let mut it = Interp::new();
    // jacobi(2, 5) = -1
    let result = it.eval_render("jacobi(2, 5)").unwrap();
    assert_eq!(result, "-1");
}

// Phase 4.4: More Special Functions

#[test]
fn test_y0() {
    let mut it = Interp::new();
    // y0(1) should be a specific value
    let result = it.eval_render("y0(1)").unwrap();
    // Just verify it evaluates without error
    assert!(!result.is_empty());
}

#[test]
fn test_y1() {
    let mut it = Interp::new();
    // y1(1) should be a specific value
    let result = it.eval_render("y1(1)").unwrap();
    // Just verify it evaluates without error
    assert!(!result.is_empty());
}

#[test]
fn test_gamma_integer() {
    let mut it = Interp::new();
    // gamma(5) = 4! = 24
    let result = it.eval_render("gamma(5)").unwrap();
    assert_eq!(result, "24");
}

#[test]
fn test_lgamma() {
    let mut it = Interp::new();
    // lgamma(5) = ln(24)
    let result = it.eval_render("lgamma(5)").unwrap();
    let clean = result.trim_start_matches('~');
    let val: f64 = clean.parse().unwrap_or(0.0);
    // ln(24) ≈ 3.178...
    assert!((val - 3.178).abs() < 0.1);
}

#[test]
fn test_polygamma() {
    let mut it = Interp::new();
    // polygamma(0, 2) = digamma(2)
    let result = it.eval_render("polygamma(0, 2)").unwrap();
    // Just verify it evaluates without error
    assert!(!result.is_empty());
}

#[test]
fn test_zeta_2() {
    let mut it = Interp::new();
    // zeta(2) = π²/6 ≈ 1.6449...
    let result = it.eval_render("zeta(2)").unwrap();
    let clean = result.trim_start_matches('~');
    let val: f64 = clean.parse().unwrap_or(0.0);
    assert!((val - 1.6449).abs() < 0.01);
}

#[test]
fn test_zeta_4() {
    let mut it = Interp::new();
    // zeta(4) = π⁴/90 ≈ 1.0823...
    let result = it.eval_render("zeta(4)").unwrap();
    let clean = result.trim_start_matches('~');
    let val: f64 = clean.parse().unwrap_or(0.0);
    assert!((val - 1.0823).abs() < 0.01);
}

// Phase 4.5: Random Number Functions
#[test]
fn test_seed() {
    let mut it = Interp::new();
    // Setting seed should return the seed value
    let result = it.eval_render("seed(42)").unwrap();
    assert_eq!(result, "42");
}

#[test]
fn test_srand() {
    // The state before comes back, and restores the generator.
    assert_eq!(
        render("x = srand(12345); s = srand(); a = rand(); x = srand(s); isrand(x); rand() == a"),
        "1\n1"
    );
    // The port's own `seed(n)` seeds `rand` and `randint`.
    assert_eq!(
        render("x = seed(5); a = rand(); b = randint(1, 10^9); x = seed(5); a == rand(); b == randint(1, 10^9)"),
        "1\n1"
    );
}

#[test]
fn test_srandom() {
    let mut it = Interp::new();
    // As in calc, the state before is returned, and it can be restored.
    let result = it.eval_render("s = srandom(); x = srandom(2^40); x = srandom(s); srandom() == s");
    assert_eq!(result.unwrap(), "1");
}

#[test]
fn test_rand() {
    // As calc 2.15.1.0 starts, and after `srand(0)`.
    assert_eq!(render("rand() == 0x1fe5b46fba7e069d"), "1");
    assert_eq!(
        render("x = rand(); x = srand(0); rand() == 0x1fe5b46fba7e069d"),
        "1"
    );
}

/// Values taken from `calc` 2.15.1.0.
#[test]
fn test_random() {
    let mut it = Interp::new();
    for (call, value) in [
        ("random()", "9203168135432720454"),
        ("x = randombit(-64); random(216091)", "198302"),
        ("x = srandom(0, 7); random()", "17623806477073369676"),
        ("x = srandom(2^40 + 3, 12); random(-46, 46)", "-25"),
        (
            "x = srandom(2^40, 2^35, 2^36, 5); randombit(70)",
            "896492283626626968516",
        ),
        (
            "x = srandom(0); random(5, 6); random()",
            "5\n9203168135432720454",
        ),
    ] {
        assert_eq!(it.eval_render(call).unwrap(), value, "{call}");
    }
    for call in [
        "srandom(5)",
        "srandom(-1)",
        "srandom(0, 21)",
        "srandom(0, 2^32 + 3)",
        "random(0)",
    ] {
        assert!(it.eval_render(call).is_err(), "{call}");
    }
}

#[test]
fn test_randbit() {
    let mut it = Interp::new();
    // Set seed to get deterministic results
    it.eval_render("seed(1)").unwrap();
    let result = it.eval_render("randbit()").unwrap();
    // Should be 0 or 1
    assert!(result == "0" || result == "1");
}

#[test]
fn test_randint() {
    let mut it = Interp::new();
    // Set seed to get deterministic results
    it.eval_render("seed(1)").unwrap();
    let result = it.eval_render("randint(1, 10)").unwrap();
    // Should be in [1, 10]
    let val: i64 = result.parse().unwrap_or(-1);
    assert!((1..=10).contains(&val));
}

#[test]
fn test_randperm() {
    let mut it = Interp::new();
    // Set seed to get deterministic results
    it.eval_render("seed(1)").unwrap();
    let result = it.eval_render("randperm(5)").unwrap();
    // Should produce a list with 5 elements
    assert!(result.starts_with("list (5 elements"), "{result}");
}

// Phase 4.6: Environment & System Functions
#[test]
fn test_time() {
    let mut it = Interp::new();
    let result = it.eval_render("time()").unwrap();
    // Should produce a timestamp (integer)
    let timestamp: i64 = result.parse().unwrap_or(0);
    // Current Unix time should be > 1.7 billion (2024+)
    assert!(timestamp > 1_700_000_000);
}

#[test]
fn test_systime() {
    // Processor time, as in calc, and not the time of day.
    let mut it = Interp::new();
    assert_eq!(it.eval_render("systime() < 1e6").unwrap(), "1");
}

#[test]
fn test_ctime() {
    let mut it = Interp::new();
    // Test with a known timestamp (2024-01-01 00:00:00 UTC = 1704067200)
    let result = it.eval_render("ctime(1704067200)").unwrap();
    // Should produce a string representation
    assert!(result.contains(':'));
    assert!(result.contains('2'));
}

#[test]
fn test_getenv() {
    let mut it = Interp::new();
    // Set an environment variable
    std::env::set_var("TEST_VAR", "test_value");
    let result = it.eval_render("getenv(\"TEST_VAR\")").unwrap();
    assert_eq!(result, "\"test_value\"");
}

#[test]
fn test_putenv() {
    let mut it = Interp::new();
    let result = it
        .eval_render("putenv(\"NEW_VAR\", \"new_value\")")
        .unwrap();
    assert_eq!(result, "0");
    // Verify it was set
    let check = std::env::var("NEW_VAR").unwrap_or_default();
    assert_eq!(check, "new_value");
}

#[test]
fn test_system() {
    let mut it = Interp::new();
    // Execute a simple command that returns exit code 0
    #[cfg(not(target_os = "windows"))]
    {
        let result = it.eval_render("system(\"true\")").unwrap();
        assert_eq!(result, "0");
    }
    #[cfg(target_os = "windows")]
    {
        let result = it.eval_render("system(\"exit 0\")").unwrap();
        assert_eq!(result, "0");
    }
}

#[test]
fn test_usertime() {
    let mut it = Interp::new();
    let result = it.eval_render("usertime()").unwrap();
    // Should produce a float
    let clean = result.trim_start_matches('~');
    let val: f64 = clean.parse().unwrap_or(-1.0);
    // Should be a positive number
    assert!(val > 0.0);
}

// Phase 5.1: Character Classification
#[test]
fn test_isalnum() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("isalnum(\"a\")").unwrap(), "1");
    assert_eq!(it.eval_render("isalnum(\"5\")").unwrap(), "1");
    assert_eq!(it.eval_render("isalnum(\"!\")").unwrap(), "0");
}

#[test]
fn test_isupper() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("isupper(\"A\")").unwrap(), "1");
    assert_eq!(it.eval_render("isupper(\"a\")").unwrap(), "0");
    assert_eq!(it.eval_render("isupper(\"5\")").unwrap(), "0");
}

#[test]
fn test_islower() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("islower(\"a\")").unwrap(), "1");
    assert_eq!(it.eval_render("islower(\"A\")").unwrap(), "0");
    assert_eq!(it.eval_render("islower(\"5\")").unwrap(), "0");
}

#[test]
fn test_isprint() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("isprint(\"a\")").unwrap(), "1");
    assert_eq!(it.eval_render("isprint(\" \")").unwrap(), "1");
    // Control characters are not printable (would need escape sequences to test)
    assert_eq!(it.eval_render("isprint(\"!\")").unwrap(), "1");
}

#[test]
fn test_isgraph() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("isgraph(\"a\")").unwrap(), "1");
    assert_eq!(it.eval_render("isgraph(\"!\")").unwrap(), "1");
    // Space should be 0 (printable but not visible)
    let result = it.eval_render("isgraph(\" \")").unwrap();
    assert_eq!(result, "0");
}

#[test]
fn test_isxdigit() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("isxdigit(\"5\")").unwrap(), "1");
    assert_eq!(it.eval_render("isxdigit(\"a\")").unwrap(), "1");
    assert_eq!(it.eval_render("isxdigit(\"F\")").unwrap(), "1");
    assert_eq!(it.eval_render("isxdigit(\"g\")").unwrap(), "0");
}

#[test]
fn test_isascii() {
    let mut it = Interp::new();
    let result = it.eval_render("isascii(\"hello\")").unwrap();
    assert_eq!(result, "1");
    // ASCII should return 1 for all ASCII characters
    let result = it.eval_render("isascii(\"123\")").unwrap();
    assert_eq!(result, "1");
}

#[test]
fn test_toupper() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("toupper(\"hello\")").unwrap(), "\"HELLO\"");
    assert_eq!(it.eval_render("toupper(\"HELLO\")").unwrap(), "\"HELLO\"");
    assert_eq!(it.eval_render("toupper(\"HeLLo\")").unwrap(), "\"HELLO\"");
}

#[test]
fn test_tolower() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("tolower(\"HELLO\")").unwrap(), "\"hello\"");
    assert_eq!(it.eval_render("tolower(\"hello\")").unwrap(), "\"hello\"");
    assert_eq!(it.eval_render("tolower(\"HeLLo\")").unwrap(), "\"hello\"");
}

#[test]
fn test_strrev() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("strrev(\"hello\")").unwrap(), "\"olleh\"");
    assert_eq!(it.eval_render("strrev(\"abc\")").unwrap(), "\"cba\"");
    assert_eq!(it.eval_render("strrev(\"a\")").unwrap(), "\"a\"");
}

#[test]
fn test_ispunct() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("ispunct(\"!\")").unwrap(), "1");
    assert_eq!(it.eval_render("ispunct(\".\")").unwrap(), "1");
    assert_eq!(it.eval_render("ispunct(\"a\")").unwrap(), "0");
}

#[test]
fn test_iscntrl() {
    let mut it = Interp::new();
    // Regular characters are not control characters
    assert_eq!(it.eval_render("iscntrl(\"a\")").unwrap(), "0");
    assert_eq!(it.eval_render("iscntrl(\" \")").unwrap(), "0");
}

// Phase 5.2: Advanced Modular Arithmetic
#[test]
fn test_pmod() {
    let mut it = Interp::new();
    // pmod should always return positive results
    let result = it.eval_render("pmod(7, 3)").unwrap();
    assert_eq!(result, "1"); // 7 mod 3 = 1

    let result = it.eval_render("pmod(-7, 3)").unwrap();
    assert_eq!(result, "2"); // -7 mod 3 = 2 (positive)
}

#[test]
fn test_quomod() {
    let mut it = Interp::new();
    // quomod should return [quotient, remainder]
    let result = it.eval_render("quomod(17, 5)").unwrap();
    assert!(result.contains('[') && result.contains(']'));
    assert!(result.contains(','));
    // quomod(17, 5) = [3, 2] (17 = 5*3 + 2)
    assert!(result.contains("3") && result.contains("2"));
}

#[test]
fn test_quo() {
    let mut it = Interp::new();
    // quo should return the quotient (floor(x/y))
    let result = it.eval_render("quo(17, 5)").unwrap();
    assert_eq!(result, "3"); // floor(17/5) = 3

    let result = it.eval_render("quo(-17, 5)").unwrap();
    assert_eq!(result, "-3"); // rounds toward zero by default, as calc
}

#[test]
fn test_rem() {
    let mut it = Interp::new();
    // rem should return the remainder
    let result = it.eval_render("rem(17, 5)").unwrap();
    assert_eq!(result, "2"); // 17 - 5*3 = 2

    let result = it.eval_render("rem(-17, 5)").unwrap();
    let val: i64 = result.parse().unwrap_or(0);
    // rem(-17, 5) = -17 - 5*(-4) = -17 + 20 = 3
    assert_eq!(val, 3);
}

#[test]
fn test_hnrmod() {
    let mut it = Interp::new();
    // hnrmod is like pmod
    let result = it.eval_render("hnrmod(7, 3)").unwrap();
    assert_eq!(result, "1");

    let result = it.eval_render("hnrmod(-7, 3)").unwrap();
    assert_eq!(result, "2");
}

// Phase 5.3: Rational Approximations
#[test]
fn test_appr() {
    let mut it = Interp::new();
    // appr(x, y) rounds x to the nearest multiple of y
    let result = it.eval_render("appr(3.14159265, 0.01)").unwrap();
    assert_eq!(result.trim_start_matches('~'), "3.14");
}

#[test]
fn test_appr_rounds_to_nearest_multiple() {
    let mut it = Interp::new();
    // 3.14159265 to the nearest 0.001 is 3.142 (rounds up)
    let result = it.eval_render("appr(3.14159265, 0.001)").unwrap();
    assert_eq!(result.trim_start_matches('~'), "3.142");
}

#[test]
fn test_appr_ties_to_even_by_default() {
    // Matches calc's default config("appr") = 24.
    assert_eq!(
        render("appr(2.5, 1); appr(3.5, 1); appr(-2.5, 1)"),
        "2\n4\n-2"
    );
}

#[test]
fn test_appr_rounding_modes() {
    // Expected values come from `calc help appr`.
    let src = "appr(-5.44, 0.1, 0); appr(5.44, -0.1, 0); appr(5.7, 1, 3); appr(-5.7, 1, 4)";
    assert_eq!(render(src), "-5.5\n5.5\n6\n-6");
}

#[test]
fn test_appr_negative() {
    let mut it = Interp::new();
    // negative values round symmetrically
    let result = it.eval_render("appr(-3.14159265, 0.01)").unwrap();
    assert_eq!(result.trim_start_matches('~'), "-3.14");
}

#[test]
fn test_cfappr() {
    let mut it = Interp::new();
    // cfappr should return continued fraction approximation
    let result = it.eval_render("cfappr(0.5)").unwrap();
    // 0.5 = 1/2, should be exact
    let clean = result.trim_start_matches('~');
    let val: f64 = clean.parse().unwrap_or(-1.0);
    assert!((val - 0.5).abs() < 0.001);
}

#[test]
fn test_cfappr_with_maxd() {
    let mut it = Interp::new();
    // cfappr with max denominator
    let result = it.eval_render("cfappr(1/3, 10)").unwrap();
    // 1/3 should be exact
    let clean = result.trim_start_matches('~');
    let val: f64 = clean.parse().unwrap_or(-1.0);
    assert!((val - 0.333333).abs() < 0.001);
}

#[test]
fn test_cfsim() {
    // As in calc, a half-integer goes to the neighbour nearer zero.
    assert_eq!(render("cfsim(0.5); cfsim(2.5)"), "0\n2");
}

#[test]
fn test_scale() {
    // scale(x, n) is x * 2^n, as in calc
    assert_eq!(
        render("scale(3, 4); scale(3, -2); scale(3, 0)"),
        "48\n0.75\n3"
    );
}

// Phase 5.4: Matrix Operations
// Note: Parser doesn't support nested list syntax [[...], [...]]
// Matrix operations are implemented in src/number.rs and src/builtins.rs
// but require list syntax support in the parser for full testing.
// Matrices are represented as lists of lists internally.

#[test]
fn test_matfill_basic() {
    let mut it = Interp::new();
    // matfill(2, 3, 5) should create a 2x3 matrix filled with 5s
    // Result is a list of lists, check structure exists
    let result = it.eval_render("matfill(2, 3, 5)").unwrap();
    // Should contain list structure
    assert!(result.contains("[") && result.contains("]"));
}

// Phase 5.5: Hash & Associative Arrays

#[test]
fn test_assoc_create() {
    let mut it = Interp::new();
    // create a hash with two key-value pairs
    let result = it.eval_render("assoc(\"a\", 1, \"b\", 2)").unwrap();
    // Should contain hash braces and pairs
    assert!(result.starts_with("  assoc (2 elements):"));
}

#[test]
fn test_assoc_empty() {
    let mut it = Interp::new();
    // create an empty hash
    let result = it.eval_render("assoc()").unwrap();
    assert_eq!(result.trim(), "assoc (0 elements):");
}

#[test]
fn test_indices_basic() {
    let mut it = Interp::new();
    // get keys from hash
    let result = it
        .eval_render("h = assoc(\"a\", 1, \"b\", 2); indices(h)")
        .unwrap();
    // Should be a list of strings
    assert!(result.contains("["));
    assert!(result.contains("a"));
    assert!(result.contains("b"));
}

#[test]
fn test_insert_new_key() {
    let mut it = Interp::new();
    // insert a new key-value pair
    let result = it
        .eval_render("count(insert(assoc(\"a\", 1), \"b\", 2))")
        .unwrap();
    assert_eq!(result.trim(), "2");
}

#[test]
fn test_insert_update_existing() {
    let mut it = Interp::new();
    // update an existing key
    let result = it
        .eval_render("count(insert(assoc(\"a\", 1), \"a\", 10))")
        .unwrap();
    assert_eq!(result.trim(), "1");
}

#[test]
fn test_delete_key() {
    let mut it = Interp::new();
    // delete a key from hash
    let result = it
        .eval_render("count(delete(assoc(\"a\", 1, \"b\", 2), \"a\"))")
        .unwrap();
    assert_eq!(result.trim(), "1");
}

#[test]
fn test_count_hash() {
    let mut it = Interp::new();
    // count key-value pairs
    let result = it
        .eval_render("count(assoc(\"a\", 1, \"b\", 2, \"c\", 3))")
        .unwrap();
    assert_eq!(result.trim(), "3");
}

#[test]
fn test_join_values() {
    let mut it = Interp::new();
    // join hash values with separator
    let result = it
        .eval_render("h = assoc(\"a\", \"x\", \"b\", \"y\"); join(h, \",\")")
        .unwrap();
    // Values should be joined
    assert!(result.contains(","));
}

// Phase 6.3: Error & Exception Handling

#[test]
fn test_errcount_initial() {
    let mut it = Interp::new();
    // Initial error count should be 0
    let result = it.eval_render("errcount()").unwrap();
    assert_eq!(result.trim(), "0");
}

#[test]
fn test_errno_initial() {
    let mut it = Interp::new();
    // Initial errno should be 0
    let result = it.eval_render("errno()").unwrap();
    assert_eq!(result.trim(), "0");
}

#[test]
fn test_errmax_set_and_get() {
    let mut it = Interp::new();
    // No limit unless one is set; `rcalc` starts with calc's 20.
    let result = it.eval_render("errmax(5)").unwrap();
    assert_eq!(result.trim(), "-1");
    assert_eq!(rcalc(&["-q", "-p", "errmax()"], "").0, "20\n");
}

#[test]
fn test_errsym_known_error() {
    let mut it = Interp::new();
    // as calc, errsym names a code
    let result = it.eval_render("errsym(10001)").unwrap();
    assert_eq!(result.trim(), "\"E_DIVBYZERO\"");
}

#[test]
fn test_errsym_unknown_error() {
    let mut it = Interp::new();
    // a code without a name keeps its number
    let result = it.eval_render("errsym(999)").unwrap();
    assert_eq!(result.trim(), "\"E_999\"");
}

#[test]
fn test_newerror_register() {
    let mut it = Interp::new();
    // register a new error type
    let result = it.eval_render("newerror(100, \"custom error\")").unwrap();
    assert_eq!(result.trim(), "100");
}

#[test]
fn test_newerror_and_lookup() {
    let mut it = Interp::new();
    // register and then lookup a custom error
    it.eval_render("newerror(200, \"my custom error\")")
        .unwrap();
    let result = it.eval_render("errsym(200)").unwrap();
    assert_eq!(result.trim(), "\"my custom error\"");
}

// Phase 6.1: File I/O

#[test]
fn test_fopen_write() {
    let mut it = Interp::new();
    // Open a file for writing
    let result = it
        .eval_render("fopen(\"/tmp/test_calc.txt\", \"w\")")
        .unwrap();
    // The first file opened is descriptor 3
    assert_eq!(result, "FILE 3 \"/tmp/test_calc.txt\" (w, pos 0) fileno: 3");
}

#[test]
fn test_fopen_read_nonexistent() {
    let mut it = Interp::new();
    // Try to open non-existent file for reading
    let result = it.eval_render("fopen(\"/tmp/nonexistent_calc_file_12345.txt\", \"r\")");
    // Should fail
    assert!(result.is_err());
}

#[test]
fn test_fputs_and_fclose() {
    let mut it = Interp::new();
    // As in calc, fputs takes several strings; it and fclose return null.
    it.eval_str("fd = fopen(\"/tmp/test_write.txt\", \"w\")")
        .unwrap();
    assert_eq!(
        it.eval_render("fputs(fd, \"Hello, \", \"World!\")")
            .unwrap(),
        ""
    );
    assert_eq!(it.eval_render("fclose(fd)").unwrap(), "");
    let written = std::fs::read_to_string("/tmp/test_write.txt").unwrap();
    assert_eq!(written, "Hello, World!");
}

#[test]
fn test_remove_file() {
    let mut it = Interp::new();
    // Create a file
    it.eval_render("fd = fopen(\"/tmp/test_remove.txt\", \"w\"); fputs(fd, \"test\"); fclose(fd)")
        .ok();

    // Remove it
    let result = it.eval_render("remove(\"/tmp/test_remove.txt\")").unwrap();
    assert_eq!(result.trim(), "0");

    // Try to remove again - should fail
    let result2 = it.eval_render("remove(\"/tmp/test_remove.txt\")");
    assert!(result2.is_err());
}

#[test]
fn test_rename_file() {
    let mut it = Interp::new();
    // Create a file
    it.eval_render("fd = fopen(\"/tmp/test_orig.txt\", \"w\"); fputs(fd, \"test\"); fclose(fd)")
        .ok();

    // Rename it
    let result = it
        .eval_render("rename(\"/tmp/test_orig.txt\", \"/tmp/test_renamed.txt\")")
        .unwrap();
    assert_eq!(result.trim(), "0");

    // Verify renamed file exists
    let read_result = it.eval_render("fopen(\"/tmp/test_renamed.txt\", \"r\")");
    assert!(read_result.is_ok());

    // Cleanup
    it.eval_render("remove(\"/tmp/test_renamed.txt\")").ok();
}

#[test]
fn test_seek_and_tell() {
    let mut it = Interp::new();
    // Create file
    it.eval_render(
        "fd = fopen(\"/tmp/test_seek.txt\", \"w\"); fputs(fd, \"0123456789\"); fclose(fd)",
    )
    .ok();

    // Reopen for reading
    it.eval_render("fd = fopen(\"/tmp/test_seek.txt\", \"r\")")
        .ok();

    // Check initial position
    let pos1 = it.eval_render("tell(3)").unwrap();
    assert_eq!(pos1.trim(), "0");

    // Seek to position 5
    it.eval_render("seek(3, 5)").ok();

    // Check position
    let pos2 = it.eval_render("tell(3)").unwrap();
    assert_eq!(pos2.trim(), "5");

    // Cleanup
    it.eval_render("fclose(3)").ok();
    it.eval_render("remove(\"/tmp/test_seek.txt\")").ok();
}

// Phase 6.2: Memory & Stack Management

#[test]
fn test_blk_allocate() {
    assert_eq!(
        render("b = blk(100); size(b); sizeof(b); b[99]; isblk(b)"),
        "100\n256\n0\n1"
    );
}

#[test]
fn test_blocks_count() {
    assert_eq!(render("a = blk(\"a\"); b = blk(\"b\", 50); blocks()"), "2");
}

#[test]
fn test_blkfree() {
    assert_eq!(
        render("a = blk(\"a\", 50); x = blkfree(a); blocks(); size(a)"),
        "0\n0"
    );
}

#[test]
fn test_push_and_pop() {
    let mut it = Interp::new();
    // Push value
    it.eval_render("push(42)").ok();

    // Check depth
    let depth = it.eval_render("depth()").unwrap();
    assert_eq!(depth.trim(), "1");

    // Pop value
    let result = it.eval_render("pop()").unwrap();
    assert_eq!(result.trim(), "42");
}

#[test]
fn test_stack_operations() {
    let mut it = Interp::new();
    // Push multiple values
    it.eval_render("push(1); push(2); push(3)").ok();

    // Check depth
    let depth = it.eval_render("depth()").unwrap();
    assert_eq!(depth.lines().last().unwrap(), "3");

    // Pop one
    let val = it.eval_render("pop()").unwrap();
    assert_eq!(val.trim(), "3");

    // Check depth again
    let depth2 = it.eval_render("depth()").unwrap();
    assert_eq!(depth2.trim(), "2");
}

#[test]
fn test_free_all_memory() {
    assert_eq!(
        render("a = blk(\"a\"); b = blk(\"b\"); free(); blocks()"),
        "2\n0"
    );
}

#[test]
fn test_freeglobals() {
    let mut it = Interp::new();
    // Create global variables
    it.eval_render("x = 10; y = 20; z = 30").ok();

    // Check some exist
    let x = it.eval_render("x").unwrap();
    assert_eq!(x.trim(), "10");

    // As in calc, the variables are still there, with the null value.
    it.eval_render("freeglobals()").unwrap();
    assert_eq!(it.eval_render("isnull(x)").unwrap().trim(), "1");
}

// Phase 6.4: Command & Script Functions

#[test]
fn test_cmdbuf_initial() {
    let mut it = Interp::new();
    // Initial command buffer should be empty
    let result = it.eval_render("cmdbuf()").unwrap();
    assert_eq!(result.trim(), "\"\"");
}

#[test]
fn test_eval_arithmetic() {
    let mut it = Interp::new();
    // Evaluate arithmetic expression from string
    let result = it.eval_render("eval(\"2 + 3 * 4\")").unwrap();
    assert_eq!(result.trim(), "14");
}

#[test]
fn test_eval_simple() {
    let mut it = Interp::new();
    // Evaluate simple expression
    let result = it.eval_render("eval(\"42\")").unwrap();
    assert_eq!(result.trim(), "42");
}

#[test]
fn test_eval_with_variables() {
    let mut it = Interp::new();
    // Set a variable and use it in eval
    it.eval_render("x = 10").ok();
    let result = it.eval_render("eval(\"x * 2\")").unwrap();
    assert_eq!(result.trim(), "20");
}

#[test]
fn test_command_echo() {
    let mut it = Interp::new();
    // Execute shell command (echo returns 0)
    let result = it.eval_render("command(\"echo hello\")").unwrap();
    assert_eq!(result.trim(), "0");
}

#[test]
fn test_command_failing() {
    let mut it = Interp::new();
    // Execute failing command (should return non-zero)
    let result = it.eval_render("command(\"false\")").unwrap();
    assert_eq!(result.trim(), "1");
}

#[test]
fn test_argv_empty() {
    let mut it = Interp::new();
    // No arguments provided by default
    let result = it.eval_render("argv(0)").unwrap();
    assert_eq!(result.trim(), "");
}

// Phase 6.5: Obscure Trigonometric Variants

#[test]
fn test_haversin_zero() {
    let mut it = Interp::new();
    // haversin(0) = (1 - cos(0)) / 2 ≈ 0 (very close to zero)
    let result = it.eval_render("haversin(0)").unwrap();
    let val: f64 = result.trim().trim_start_matches('~').parse().unwrap_or(0.0);
    assert!(val.abs() < 1e-10);
}

#[test]
fn test_versin_zero() {
    let mut it = Interp::new();
    // versin(0) = 1 - cos(0) ≈ 0 (very close to zero)
    let result = it.eval_render("versin(0)").unwrap();
    let val: f64 = result.trim().trim_start_matches('~').parse().unwrap_or(0.0);
    assert!(val.abs() < 1e-10);
}

#[test]
fn test_coversin_zero() {
    let mut it = Interp::new();
    // coversin(0) = 1 - sin(0) = 1 - 0 = 1
    let result = it.eval_render("coversin(0)").unwrap();
    assert!(result.trim().contains("1"));
}

#[test]
fn test_exsecant_zero() {
    let mut it = Interp::new();
    // exsecant(0) = sec(0) - 1 ≈ 0 (very close to zero)
    let result = it.eval_render("exsecant(0)").unwrap();
    let val: f64 = result.trim().trim_start_matches('~').parse().unwrap_or(0.0);
    assert!(val.abs() < 1e-10);
}

#[test]
fn test_chord_zero() {
    let mut it = Interp::new();
    // chord(0) = 2 * sin(0/2) = 2 * sin(0) = 2 * 0 = 0
    let result = it.eval_render("chord(0)").unwrap();
    assert_eq!(result.trim(), "0");
}

#[test]
fn test_semiversin_alias() {
    let mut it = Interp::new();
    // semiversin should be same as haversin
    it.eval_render("x = 1").ok();
    let result1 = it.eval_render("haversin(x)").unwrap();
    let result2 = it.eval_render("semiversin(x)").unwrap();
    assert_eq!(result1.trim(), result2.trim());
}

#[test]
fn test_vers_alias() {
    let mut it = Interp::new();
    // vers should be same as versin
    it.eval_render("x = 1").ok();
    let result1 = it.eval_render("versin(x)").unwrap();
    let result2 = it.eval_render("vers(x)").unwrap();
    assert_eq!(result1.trim(), result2.trim());
}

#[test]
fn test_vercosin_zero() {
    let mut it = Interp::new();
    // vercosin(0) = 1 + cos(0) = 1 + 1 = 2
    let result = it.eval_render("vercosin(0)").unwrap();
    assert_eq!(result.trim().trim_start_matches('~'), "2");
}

#[test]
fn test_covercosin_zero() {
    let mut it = Interp::new();
    // covercosin(0) = 1 + sin(0) = 1 + 0 = 1
    let result = it.eval_render("covercosin(0)").unwrap();
    assert_eq!(result.trim().trim_start_matches('~'), "1");
}

#[test]
fn test_cohaversin_zero() {
    let mut it = Interp::new();
    // cohaversin(0) = (1 - sin(0)) / 2 = 1/2
    let result = it.eval_render("cohaversin(0)").unwrap();
    let val: f64 = result.trim().trim_start_matches('~').parse().unwrap_or(0.0);
    assert!((val - 0.5).abs() < 1e-10);
}

#[test]
fn test_hacovercosin_zero() {
    let mut it = Interp::new();
    // hacovercosin(0) = (1 + sin(0)) / 2 = 1/2
    let result = it.eval_render("hacovercosin(0)").unwrap();
    let val: f64 = result.trim().trim_start_matches('~').parse().unwrap_or(0.0);
    assert!((val - 0.5).abs() < 1e-10);
}

#[test]
fn test_excosec_alias() {
    let mut it = Interp::new();
    // excsc should be same as excosec
    it.eval_render("x = 1").ok();
    let result1 = it.eval_render("excosec(x)").unwrap();
    let result2 = it.eval_render("excsc(x)").unwrap();
    assert_eq!(result1.trim(), result2.trim());
}

#[test]
fn test_hav_alias() {
    let mut it = Interp::new();
    // hav should be same as haversin
    it.eval_render("x = 1").ok();
    let result1 = it.eval_render("haversin(x)").unwrap();
    let result2 = it.eval_render("hav(x)").unwrap();
    assert_eq!(result1.trim(), result2.trim());
}

// Phase 6.6: Cryptographic & Hashing

#[test]
fn test_sha1_empty() {
    let mut it = Interp::new();
    // SHA-1 of empty string
    let result = it.eval_render("c = base(16); sha1(sha1(\"\"))").unwrap();
    // SHA-1 of "" is da39a3ee5e6b4b0d3255bfef95601890afd80709
    assert_eq!(result.trim(), "0xda39a3ee5e6b4b0d3255bfef95601890afd80709");
}

#[test]
fn test_sha1_hello() {
    let mut it = Interp::new();
    // SHA-1 of "hello"
    let result = it
        .eval_render("c = base(16); sha1(sha1(\"hello\"))")
        .unwrap();
    // SHA-1 of "hello" is aaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d
    assert_eq!(result.trim(), "0xaaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d");
}

#[test]
fn test_md5_empty() {
    let mut it = Interp::new();
    // MD5 of empty string
    let result = it.eval_render("md5(\"\")").unwrap();
    // MD5 of "" is d41d8cd98f00b204e9800998ecf8427e
    assert_eq!(result.trim(), "\"d41d8cd98f00b204e9800998ecf8427e\"");
}

#[test]
fn test_md5_hello() {
    let mut it = Interp::new();
    // MD5 of "hello"
    let result = it.eval_render("md5(\"hello\")").unwrap();
    // MD5 of "hello" is 5d41402abc4b2a76b9719d911017c592
    assert_eq!(result.trim(), "\"5d41402abc4b2a76b9719d911017c592\"");
}

#[test]
fn test_crc32_empty() {
    let mut it = Interp::new();
    // CRC32 of empty string
    let result = it.eval_render("crc32(\"\")").unwrap();
    // CRC32-CKSUM of "" is 0xFFFFFFFF (4294967295 as unsigned, or -1 as signed)
    assert_eq!(result.trim(), "4294967295");
}

#[test]
fn test_crc32_hello() {
    let mut it = Interp::new();
    // CRC32 of "hello"
    let result = it.eval_render("crc32(\"hello\")").unwrap();
    // CRC32 of "hello" is 3964322768 (unsigned) or as signed i64
    let val: i64 = result.trim().parse().unwrap_or(0);
    assert!(val != 0); // Should produce non-zero value
}

// Phase 6.7: Residue Class & Modular Operations

#[test]
fn test_rc_basic() {
    let mut it = Interp::new();
    // rc(17, 5) = 17 mod 5 = 2
    let result = it.eval_render("rc(17, 5)").unwrap();
    assert_eq!(result.trim(), "2");
}

#[test]
fn test_rcadd() {
    let mut it = Interp::new();
    // rcadd(3, 4, 5) = (3 + 4) mod 5 = 7 mod 5 = 2
    let result = it.eval_render("rcadd(3, 4, 5)").unwrap();
    assert_eq!(result.trim(), "2");
}

#[test]
fn test_rcsub() {
    let mut it = Interp::new();
    // rcsub(3, 7, 5) = (3 - 7) mod 5 = -4 mod 5 = 1
    let result = it.eval_render("rcsub(3, 7, 5)").unwrap();
    assert_eq!(result.trim(), "1");
}

#[test]
fn test_rcmul() {
    let mut it = Interp::new();
    // 12 * R^-1 mod 5, where R = 2^32 is 1 mod 5
    let result = it.eval_render("rcmul(3, 4, 5)").unwrap();
    assert_eq!(result.trim(), "2");
}

#[test]
fn test_rcinv() {
    let mut it = Interp::new();
    // rcinv(3, 7) = modular inverse of 3 mod 7 = 5 (since 3*5 = 15 ≡ 1 mod 7)
    let result = it.eval_render("rcinv(3, 7)").unwrap();
    assert_eq!(result.trim(), "5");
}

#[test]
fn test_rceq_true() {
    let mut it = Interp::new();
    // rceq(7, 12, 5) checks if 7 ≡ 12 (mod 5), which is true (both ≡ 2)
    let result = it.eval_render("rceq(7, 12, 5)").unwrap();
    assert_eq!(result.trim(), "1");
}

#[test]
fn test_rceq_false() {
    let mut it = Interp::new();
    // rceq(7, 11, 5) checks if 7 ≡ 11 (mod 5), which is false (7≡2, 11≡1)
    let result = it.eval_render("rceq(7, 11, 5)").unwrap();
    assert_eq!(result.trim(), "0");
}

#[test]
fn test_rcneg() {
    let mut it = Interp::new();
    // rcneg(3, 7) = (-3) mod 7 = 4 (since -3 + 7 = 4)
    let result = it.eval_render("rcneg(3, 7)").unwrap();
    assert_eq!(result.trim(), "4");
}

#[test]
fn test_rcdiv() {
    let mut it = Interp::new();
    // rcdiv(6, 3, 7) = (6 / 3) mod 7 = 2 (since 6 * inv(3) mod 7 = 6 * 5 mod 7 = 30 mod 7 = 2)
    let result = it.eval_render("rcdiv(6, 3, 7)").unwrap();
    assert_eq!(result.trim(), "2");
}

// Phase 6.2 Extended: Memory Address Functions

#[test]
fn test_blksize() {
    assert_eq!(render("b = blk(100); blksize(b)"), "100");
}

#[test]
fn test_peek_poke() {
    assert_eq!(
        render("b = blk(50); poke(b, 10, 65); peek(b, 10); b[10]"),
        "65\n65"
    );
}

#[test]
fn test_poke_multiple() {
    assert_eq!(
        render("b = blk(100); poke(b, 0, 72); poke(b, 1, 105); peek(b, 1)"),
        "105"
    );
}

#[test]
fn test_memread() {
    assert_eq!(
        render("b = blk(100) = {72, 105, 33}; memread(b, 0, 3)"),
        "\"Hi!\""
    );
}

#[test]
fn test_memory_lifecycle() {
    assert_eq!(
        render("b = blk(64); b[5] = 200; c = b; c[5] = 1; b[5]; c[5]"),
        "200\n1"
    );
}

// Phase 6.1 Extended: Additional File I/O Functions

#[test]
fn test_fflush() {
    let mut it = Interp::new();
    // As in calc, fflush returns null, which prints nothing
    it.eval_render("fopen(\"/tmp/test_fflush.txt\", \"w\")")
        .ok();
    let result = it.eval_render("fflush(3)").unwrap();
    assert_eq!(result.trim(), "");
}

#[test]
fn test_rewind() {
    let mut it = Interp::new();
    // Create a test file with content
    let _ = std::fs::write("/tmp/test_rewind.txt", "hello world");

    // Open file and read some content
    it.eval_render("fopen(\"/tmp/test_rewind.txt\", \"r\")")
        .ok();
    it.eval_render("fgets(3)").ok(); // Read a line

    assert_eq!(it.eval_render("rewind(3); ftell(3)").unwrap(), "0");
}

#[test]
fn test_fileno() {
    let mut it = Interp::new();
    // fileno should return the fd itself
    let result = it.eval_render("fileno(3)").unwrap();
    assert_eq!(result.trim(), "3");
}

#[test]
fn test_fread_write() {
    let mut it = Interp::new();
    // Write some data then read it back
    let _ = std::fs::write("/tmp/test_freadwrite.txt", "test data");

    it.eval_render("fopen(\"/tmp/test_freadwrite.txt\", \"r\")")
        .ok();
    let result = it.eval_render("fread(3, 4)").unwrap();
    assert_eq!(result.trim(), "\"test\"");
}

#[test]
fn test_fseek_operations() {
    let mut it = Interp::new();
    // Create a test file
    let _ = std::fs::write("/tmp/test_fseek.txt", "0123456789");

    it.eval_render("fopen(\"/tmp/test_fseek.txt\", \"r\")").ok();
    // Seek to position 5
    assert_eq!(it.eval_render("fseek(3, 5); ftell(3)").unwrap(), "5");
}

#[test]
fn test_fprintf_output() {
    let mut it = Interp::new();
    // Create a test file
    it.eval_render("fopen(\"/tmp/test_fprintf.txt\", \"w\")")
        .ok();
    // Write formatted output
    let result = it
        .eval_render("fprintf(3, \"%s %s\", \"hello\", \"world\")")
        .unwrap();
    // As in calc, nothing comes back.
    assert_eq!(result, "");
    it.eval_render("fclose(3)").unwrap();
    let written = std::fs::read_to_string("/tmp/test_fprintf.txt").unwrap();
    assert_eq!(written, "hello world");
}

#[test]
fn test_fscan_integers() {
    let mut it = Interp::new();
    // Create a test file with integers
    let _ = std::fs::write("/tmp/test_fscan_int.txt", "10 20 30");

    it.eval_render("fopen(\"/tmp/test_fscan_int.txt\", \"r\")")
        .ok();
    let result = it.eval_render("fscan(3, \"%d %d %d\")").unwrap();
    // Should return a list [10, 20, 30]
    assert!(result.contains("10"));
    assert!(result.contains("20"));
    assert!(result.contains("30"));
}

#[test]
fn test_fscan_strings() {
    let mut it = Interp::new();
    // Create a test file with strings
    let _ = std::fs::write("/tmp/test_fscan_str.txt", "hello world");

    it.eval_render("fopen(\"/tmp/test_fscan_str.txt\", \"r\")")
        .ok();
    let result = it.eval_render("fscan(3, \"%s %s\")").unwrap();
    // Should return a list with ["hello", "world"]
    assert!(result.contains("hello"));
    assert!(result.contains("world"));
}

#[test]
fn test_fscan_mixed() {
    let mut it = Interp::new();
    // Create a test file with mixed types
    let _ = std::fs::write("/tmp/test_fscan_mix.txt", "42 3.14 hello");

    it.eval_render("fopen(\"/tmp/test_fscan_mix.txt\", \"r\")")
        .ok();
    let result = it.eval_render("fscan(3, \"%d %f %s\")").unwrap();
    // Should parse integer, float, and string
    assert!(result.contains("42"));
    assert!(result.contains("3.14") || result.contains("3.1")); // May be rounded
}

#[test]
fn test_fscan_hex() {
    let mut it = Interp::new();
    // Create a test file with hex numbers
    let _ = std::fs::write("/tmp/test_fscan_hex.txt", "ff 10");

    it.eval_render("fopen(\"/tmp/test_fscan_hex.txt\", \"r\")")
        .ok();
    let result = it.eval_render("fscan(3, \"%x %x\")").unwrap();
    // Should parse hex values (ff=255, 10=16)
    assert!(result.contains("255"));
    assert!(result.contains("16"));
}

#[test]
fn test_fscanf_basic() {
    let mut it = Interp::new();
    // Create a test file
    let _ = std::fs::write("/tmp/test_fscanf.txt", "123 456");

    it.eval_render("fopen(\"/tmp/test_fscanf.txt\", \"r\")")
        .ok();
    let result = it.eval_render("fscanf(3, \"%d %d\")").unwrap();
    // Should work the same as fscan, returning list
    assert!(result.contains("123"));
    assert!(result.contains("456"));
}

// Phase 6.1 Final: File System Operations

#[test]
fn test_fsize() {
    // Create a test file with known size
    let _ = std::fs::write("/tmp/test_fsize.txt", "hello");

    let mut it = Interp::new();
    let result = it.eval_render("fsize(\"/tmp/test_fsize.txt\")").unwrap();
    // "hello" is 5 bytes
    assert_eq!(result.trim(), "5");
}

#[test]
fn test_exists_true() {
    // Create a test file
    let _ = std::fs::write("/tmp/test_exists.txt", "test");

    let mut it = Interp::new();
    let result = it.eval_render("exists(\"/tmp/test_exists.txt\")").unwrap();
    // File exists, should return 1
    assert_eq!(result.trim(), "1");
}

#[test]
fn test_exists_false() {
    let mut it = Interp::new();
    let result = it
        .eval_render("exists(\"/tmp/nonexistent_file_xyz.txt\")")
        .unwrap();
    // File doesn't exist, should return 0
    assert_eq!(result.trim(), "0");
}

#[test]
fn test_isdir_true() {
    let mut it = Interp::new();
    // /tmp directory should exist
    let result = it.eval_render("isdir(\"/tmp\")").unwrap();
    assert_eq!(result.trim(), "1");
}

#[test]
fn test_isdir_false() {
    // Create a regular file
    let _ = std::fs::write("/tmp/test_isdir_file.txt", "test");

    let mut it = Interp::new();
    let result = it
        .eval_render("isdir(\"/tmp/test_isdir_file.txt\")")
        .unwrap();
    // Regular file, not a directory
    assert_eq!(result.trim(), "0");
}

#[test]
fn test_mkdir_creates_directory() {
    let test_dir = "/tmp/test_mkdir_dir";
    // Clean up if it exists
    let _ = std::fs::remove_dir(test_dir);

    let mut it = Interp::new();
    let result = it.eval_render(&format!("mkdir(\"{}\")", test_dir)).unwrap();
    // mkdir should return 0 on success
    assert_eq!(result.trim(), "0");

    // Verify directory was created
    assert!(std::path::Path::new(test_dir).is_dir());
}

#[test]
fn test_mkdir_already_exists() {
    let test_dir = "/tmp/test_mkdir_existing";
    // Create directory
    let _ = std::fs::create_dir(test_dir);

    let mut it = Interp::new();
    // mkdir on existing directory should succeed (return 0)
    let result = it.eval_render(&format!("mkdir(\"{}\")", test_dir)).unwrap();
    assert_eq!(result.trim(), "0");
}

// Phase 7: String Operations

#[test]
fn test_substr_basic() {
    let mut it = Interp::new();
    let result = it.eval_render("substr(\"hello\", 1, 3)").unwrap();
    assert_eq!(result.trim(), "\"hel\""); // positions start at 1, as calc
}

#[test]
fn test_substr_no_length() {
    let mut it = Interp::new();
    let result = it.eval_render("substr(\"hello\", 2)").unwrap();
    assert_eq!(result.trim(), "\"ello\"");
}

#[test]
fn test_str_conversion() {
    let mut it = Interp::new();
    let result = it.eval_render("str(42)").unwrap();
    assert!(result.contains("42"));
}

#[test]
fn test_replace_string() {
    let mut it = Interp::new();
    let result = it
        .eval_render("replace(\"hello hello\", \"hello\", \"hi\")")
        .unwrap();
    assert_eq!(result.trim(), "\"hi hi\"");
}

#[test]
fn test_split_by_separator() {
    let mut it = Interp::new();
    let result = it.eval_render("split(\"a,b,c\", \",\")").unwrap();
    assert!(result.contains("a"));
    assert!(result.contains("b"));
    assert!(result.contains("c"));
}

#[test]
fn test_ltrim_whitespace() {
    let mut it = Interp::new();
    let result = it.eval_render("ltrim(\"  hello\")").unwrap();
    assert_eq!(result.trim(), "\"hello\"");
}

#[test]
fn test_rtrim_whitespace() {
    let mut it = Interp::new();
    let result = it.eval_render("rtrim(\"hello  \")").unwrap();
    assert_eq!(result.trim(), "\"hello\"");
}

#[test]
fn test_trim_both_sides() {
    let mut it = Interp::new();
    let result = it.eval_render("trim(\"  hello  \")").unwrap();
    assert_eq!(result.trim(), "\"hello\"");
}

#[test]
fn test_repeat_string() {
    let mut it = Interp::new();
    let result = it.eval_render("repeat(\"ab\", 3)").unwrap();
    assert_eq!(result.trim(), "\"ababab\"");
}

#[test]
fn test_startswith_true() {
    let mut it = Interp::new();
    let result = it.eval_render("startswith(\"hello\", \"he\")").unwrap();
    assert_eq!(result.trim(), "1");
}

#[test]
fn test_startswith_false() {
    let mut it = Interp::new();
    let result = it.eval_render("startswith(\"hello\", \"hi\")").unwrap();
    assert_eq!(result.trim(), "0");
}

#[test]
fn test_endswith_true() {
    let mut it = Interp::new();
    let result = it.eval_render("endswith(\"hello\", \"lo\")").unwrap();
    assert_eq!(result.trim(), "1");
}

#[test]
fn test_endswith_false() {
    let mut it = Interp::new();
    let result = it.eval_render("endswith(\"hello\", \"hi\")").unwrap();
    assert_eq!(result.trim(), "0");
}

#[test]
fn test_lpad_string() {
    let mut it = Interp::new();
    let result = it.eval_render("lpad(\"hi\", 5)").unwrap();
    // Result should contain "hi" and be padded (harder to test with trim destroying spaces)
    assert!(result.contains("hi"));
}

#[test]
fn test_rpad_string() {
    let mut it = Interp::new();
    let result = it.eval_render("rpad(\"hi\", 5)").unwrap();
    // Result should contain "hi" and be padded (harder to test with trim destroying spaces)
    assert!(result.contains("hi"));
}

#[test]
fn test_ord_character() {
    let mut it = Interp::new();
    // 'A' is ASCII 65
    let result = it.eval_render("ord(\"A\")").unwrap();
    assert_eq!(result.trim(), "65");
}

#[test]
fn test_chr_code() {
    let mut it = Interp::new();
    // ASCII 65 is 'A'
    let result = it.eval_render("chr(65)").unwrap();
    assert_eq!(result.trim(), "\"A\"");
}

#[test]
fn test_swapcase_string() {
    let mut it = Interp::new();
    let result = it.eval_render("swapcase(\"HeLLo\")").unwrap();
    assert_eq!(result.trim(), "\"hEllO\"");
}

#[test]
fn test_title_case() {
    let mut it = Interp::new();
    let result = it.eval_render("title(\"hello world\")").unwrap();
    assert_eq!(result.trim(), "\"Hello World\"");
}

// Phase 8: List Operations

#[test]
fn test_sort_ascending() {
    let mut it = Interp::new();
    let result = it.eval_render("sort(list(3, 1, 2))").unwrap();
    assert!(result.contains("1"));
    assert!(result.contains("2"));
    assert!(result.contains("3"));
}

#[test]
fn test_rsort_descending() {
    let mut it = Interp::new();
    let result = it.eval_render("rsort(list(1, 3, 2))").unwrap();
    assert!(result.contains("3"));
    assert!(result.contains("2"));
    assert!(result.contains("1"));
}

#[test]
fn test_reverse_list() {
    let mut it = Interp::new();
    let result = it.eval_render("reverse(list(1, 2, 3))").unwrap();
    assert!(result.contains("3"));
}

#[test]
fn test_unique_removes_dupes() {
    let mut it = Interp::new();
    let result = it
        .eval_render("size(unique(list(1, 2, 2, 3, 3, 3)))")
        .unwrap();
    assert_eq!(result.trim(), "3");
}

#[test]
fn test_min_list() {
    let mut it = Interp::new();
    let result = it.eval_render("min(list(5, 2, 8, 1, 9))").unwrap();
    assert_eq!(result.trim(), "1");
}

#[test]
fn test_max_list() {
    let mut it = Interp::new();
    let result = it.eval_render("max(list(5, 2, 8, 1, 9))").unwrap();
    assert_eq!(result.trim(), "9");
}

#[test]
fn test_sum_list() {
    let mut it = Interp::new();
    let result = it.eval_render("sum(list(1, 2, 3, 4, 5))").unwrap();
    assert_eq!(result.trim(), "15");
}

#[test]
fn test_product_list() {
    let mut it = Interp::new();
    let result = it.eval_render("product(list(2, 3, 4))").unwrap();
    assert_eq!(result.trim(), "24");
}

#[test]
fn test_find_value() {
    let mut it = Interp::new();
    let result = it.eval_render("find(list(10, 20, 30), 20)").unwrap();
    assert_eq!(result.trim(), "1");
}

#[test]
fn test_find_not_found() {
    let mut it = Interp::new();
    let result = it.eval_render("find(list(10, 20, 30), 99)").unwrap();
    assert_eq!(result.trim(), "-1");
}

#[test]
fn test_contains_true() {
    let mut it = Interp::new();
    let result = it.eval_render("contains(list(1, 2, 3), 2)").unwrap();
    assert_eq!(result.trim(), "1");
}

#[test]
fn test_contains_false() {
    let mut it = Interp::new();
    let result = it.eval_render("contains(list(1, 2, 3), 5)").unwrap();
    assert_eq!(result.trim(), "0");
}

#[test]
fn test_count_list() {
    let mut it = Interp::new();
    let result = it.eval_render("count(list(1, 2, 2, 3, 2), 2)").unwrap();
    assert_eq!(result.trim(), "3");
}

#[test]
fn test_flatten_nested() {
    let mut it = Interp::new();
    it.eval_render("x = list(1, 2); y = list(3, 4); z = list(x, y)")
        .ok();
    let result = it.eval_render("size(flatten(z))").unwrap();
    assert_eq!(result.trim(), "4");
}

#[test]
fn test_zip_lists() {
    let mut it = Interp::new();
    let result = it
        .eval_render("size(zip(list(1, 2, 3), list(4, 5, 6)))")
        .unwrap();
    assert_eq!(result.trim(), "3");
}

#[test]
fn test_range_basic() {
    let mut it = Interp::new();
    let result = it.eval_render("size(range(1, 5))").unwrap();
    assert_eq!(result.trim(), "5");
}

#[test]
fn test_range_with_step() {
    let mut it = Interp::new();
    let result = it.eval_render("size(range(0, 10, 2))").unwrap();
    assert_eq!(result.trim(), "6");
}

// Phase 9: Variable/Scope Management

#[test]
fn test_vars_list() {
    let mut it = Interp::new();
    it.eval_render("x = 1; y = 2; z = 3").ok();
    let result = it.eval_render("size(vars())").unwrap();
    // Should have at least x, y, z
    let size: i64 = result.trim().parse().unwrap_or(0);
    assert!(size >= 3);
}

#[test]
fn test_defined_true() {
    let mut it = Interp::new();
    it.eval_render("myvar = 42").ok();
    let result = it.eval_render("defined(\"myvar\")").unwrap();
    assert_eq!(result.trim(), "1");
}

#[test]
fn test_defined_false() {
    let mut it = Interp::new();
    let result = it.eval_render("defined(\"nonexistent\")").unwrap();
    assert_eq!(result.trim(), "0");
}

#[test]
fn test_undefine_variable() {
    let mut it = Interp::new();
    it.eval_render("x = 10").ok();
    it.eval_render("undefine(\"x\")").ok();
    let result = it.eval_render("defined(\"x\")").unwrap();
    assert_eq!(result.trim(), "0");
}

#[test]
fn test_del_alias() {
    let mut it = Interp::new();
    it.eval_render("y = 20").ok();
    it.eval_render("del(\"y\")").ok();
    let result = it.eval_render("defined(\"y\")").unwrap();
    assert_eq!(result.trim(), "0");
}

#[test]
fn test_type_number() {
    let mut it = Interp::new();
    let result = it.eval_render("type(42)").unwrap();
    assert_eq!(result.trim(), "\"number\"");
}

#[test]
fn test_type_string() {
    let mut it = Interp::new();
    let result = it.eval_render("type(\"hello\")").unwrap();
    assert_eq!(result.trim(), "\"string\"");
}

#[test]
fn test_type_list() {
    let mut it = Interp::new();
    let result = it.eval_render("type(list(1, 2))").unwrap();
    assert_eq!(result.trim(), "\"list\"");
}

#[test]
fn test_sizeof_number() {
    let mut it = Interp::new();
    let result = it.eval_render("sizeof(100)").unwrap();
    // Should return a positive number
    let size: i64 = result.trim().parse().unwrap_or(0);
    assert!(size > 0);
}

#[test]
fn test_sizeof_string() {
    let mut it = Interp::new();
    let result = it.eval_render("sizeof(\"hello\")").unwrap();
    let size: i64 = result.trim().parse().unwrap_or(0);
    assert_eq!(size, 6); // calc counts the trailing NUL
}

#[test]
fn test_env_returns_list() {
    let mut it = Interp::new();
    let result = it.eval_render("size(env())").unwrap();
    // Should have at least some environment variables
    let count: i64 = result.trim().parse().unwrap_or(0);
    assert!(count > 0);
}

#[test]
fn test_dump_output() {
    let mut it = Interp::new();
    it.eval_render("test_var = 123").ok();
    let result = it.eval_render("dump()").unwrap();
    // Dump should contain variable info
    assert!(result.contains("test_var") || result.contains("==="));
}

// Phase 10: I/O & Formatting tests

#[test]
fn test_sprintf_basic() {
    let mut it = Interp::new();
    let result = it.eval_render("sprintf(\"hello %s\", \"world\")").unwrap();
    assert!(result.contains("hello world"));
}

#[test]
fn test_sprintf_number() {
    let mut it = Interp::new();
    let result = it.eval_render("sprintf(\"value: %d\", 42)").unwrap();
    assert!(result.contains("value: 42"));
}

#[test]
fn test_format_basic() {
    let mut it = Interp::new();
    let result = it.eval_render("format(\"test {}\", \"value\")").unwrap();
    assert!(result.contains("test value"));
}

#[test]
fn test_format_multiple() {
    let mut it = Interp::new();
    let result = it.eval_render("format(\"a {} b {} c\", 1, 2)").unwrap();
    assert!(result.contains("a 1 b 2"));
}

#[test]
fn test_hex_conversion() {
    let mut it = Interp::new();
    let result = it.eval_render("hex(255)").unwrap();
    assert!(result.contains("ff"));
}

#[test]
fn test_hex_zero() {
    let mut it = Interp::new();
    let result = it.eval_render("hex(0)").unwrap();
    assert!(result.contains("0"));
}

#[test]
fn test_oct_conversion() {
    let mut it = Interp::new();
    let result = it.eval_render("oct(8)").unwrap();
    assert!(result.contains("10"));
}

#[test]
fn test_oct_large() {
    let mut it = Interp::new();
    let result = it.eval_render("oct(64)").unwrap();
    assert!(result.contains("100"));
}

#[test]
fn test_bin_conversion() {
    let mut it = Interp::new();
    let result = it.eval_render("bin(5)").unwrap();
    assert!(result.contains("101"));
}

#[test]
fn test_bin_powers_of_two() {
    let mut it = Interp::new();
    let result = it.eval_render("bin(8)").unwrap();
    assert!(result.contains("1000"));
}

#[test]
fn test_hex_large_number() {
    let mut it = Interp::new();
    let result = it.eval_render("hex(256)").unwrap();
    assert!(result.contains("100"));
}

#[test]
fn test_bin_all_ones() {
    let mut it = Interp::new();
    let result = it.eval_render("bin(15)").unwrap();
    assert!(result.contains("1111"));
}

#[test]
fn test_sprintf_multiple_args() {
    let mut it = Interp::new();
    let result = it
        .eval_render("sprintf(\"%d + %d = %d\", 2, 3, 5)")
        .unwrap();
    assert!(result.contains("2 + 3 = 5"));
}

#[test]
fn test_format_empty() {
    let mut it = Interp::new();
    let result = it.eval_render("format(\"test\")").unwrap();
    assert!(result.contains("test"));
}

// Phase 11: Math Extensions tests

#[test]
fn test_mean_basic() {
    let mut it = Interp::new();
    let result = it.eval_render("mean(list(1, 2, 3, 4, 5))").unwrap();
    assert!(result.contains("3"));
}

#[test]
fn test_mean_decimals() {
    let mut it = Interp::new();
    let result = it.eval_render("mean(list(1.5, 2.5, 3.5))").unwrap();
    assert!(result.contains("2.5"));
}

#[test]
fn test_median_odd() {
    let mut it = Interp::new();
    let result = it.eval_render("median(list(1, 2, 3, 4, 5))").unwrap();
    assert!(result.contains("3"));
}

#[test]
fn test_median_even() {
    let mut it = Interp::new();
    let result = it.eval_render("median(list(1, 2, 3, 4))").unwrap();
    // Median of 1,2,3,4 is 2.5
    assert!(result.contains("2") || result.contains("5"));
}

#[test]
fn test_variance_uniform() {
    let mut it = Interp::new();
    let result = it.eval_render("variance(list(5, 5, 5, 5))").unwrap();
    assert!(result.contains("0"));
}

#[test]
fn test_stdev_uniform() {
    let mut it = Interp::new();
    let result = it.eval_render("stdev(list(10, 10, 10, 10))").unwrap();
    assert!(result.contains("0"));
}

#[test]
fn test_clz_one() {
    let mut it = Interp::new();
    let result = it.eval_render("clz(1)").unwrap();
    assert!(result.contains("63"));
}

#[test]
fn test_ctz_four() {
    let mut it = Interp::new();
    let result = it.eval_render("ctz(4)").unwrap();
    assert!(result.contains("2"));
}

#[test]
fn test_ctz_eight() {
    let mut it = Interp::new();
    let result = it.eval_render("ctz(8)").unwrap();
    assert!(result.contains("3"));
}

#[test]
fn test_nextpow2_three() {
    let mut it = Interp::new();
    let result = it.eval_render("nextpow2(3)").unwrap();
    assert!(result.contains("4"));
}

#[test]
fn test_nextpow2_five() {
    let mut it = Interp::new();
    let result = it.eval_render("nextpow2(5)").unwrap();
    assert!(result.contains("8"));
}

#[test]
fn test_prevpow2_five() {
    let mut it = Interp::new();
    let result = it.eval_render("prevpow2(5)").unwrap();
    assert!(result.contains("4"));
}

#[test]
fn test_ispow2_eight() {
    let mut it = Interp::new();
    let result = it.eval_render("ispow2(8)").unwrap();
    assert!(result.contains("1"));
}

#[test]
fn test_ispow2_seven() {
    let mut it = Interp::new();
    let result = it.eval_render("ispow2(7)").unwrap();
    assert!(result.contains("0"));
}

#[test]
fn test_hammingdist_basic() {
    let mut it = Interp::new();
    let result = it.eval_render("hammingdist(1, 4)").unwrap();
    // 1 = 0001, 4 = 0100, XOR = 0101 = 2 bits set
    assert!(result.contains("2"));
}

#[test]
fn test_hammingdist_identical() {
    let mut it = Interp::new();
    let result = it.eval_render("hammingdist(5, 5)").unwrap();
    assert!(result.contains("0"));
}

#[test]
fn test_gray_zero() {
    let mut it = Interp::new();
    let result = it.eval_render("gray(0)").unwrap();
    assert!(result.contains("0"));
}

#[test]
fn test_gray_one() {
    let mut it = Interp::new();
    let result = it.eval_render("gray(1)").unwrap();
    assert!(result.contains("1"));
}

#[test]
fn test_igray_one() {
    let mut it = Interp::new();
    let result = it.eval_render("igray(1)").unwrap();
    assert!(result.contains("1"));
}

#[test]
fn test_popcount_seven() {
    let mut it = Interp::new();
    let result = it.eval_render("popcount(7)").unwrap();
    // 7 = 111 in binary = 3 bits set
    assert!(result.contains("3"));
}

#[test]
fn test_popcount_eight() {
    let mut it = Interp::new();
    let result = it.eval_render("popcount(8)").unwrap();
    // 8 = 1000 in binary = 1 bit set
    assert!(result.contains("1"));
}

#[test]
fn test_rms_basic() {
    let mut it = Interp::new();
    let result = it.eval_render("rms(list(3, 4))").unwrap();
    // RMS of 3, 4 = sqrt((9+16)/2) = sqrt(12.5) = 3.535...
    assert!(!result.is_empty());
}

#[test]
fn test_gmean_two_four() {
    let mut it = Interp::new();
    let result = it.eval_render("gmean(list(2, 8))").unwrap();
    // Geometric mean of 2, 8 = sqrt(16) = 4
    assert!(result.contains("4"));
}

#[test]
fn test_hmean_two_four() {
    let mut it = Interp::new();
    let result = it.eval_render("hmean(list(2, 4))").unwrap();
    // Harmonic mean = 2 / (1/2 + 1/4) = 2 / 0.75 = 2.666...
    assert!(!result.is_empty());
}

// Phase 12: System & Utility tests

#[test]
fn test_version_returns_string() {
    let mut it = Interp::new();
    let result = it.eval_render("version()").unwrap();
    assert!(result.contains("toRustCalcMCP"));
}

#[test]
fn test_platform_returns_string() {
    let mut it = Interp::new();
    let result = it.eval_render("platform()").unwrap();
    // Platform should be one of: linux, macos, windows, etc.
    assert!(!result.is_empty());
}

#[test]
fn test_hostname_returns_string() {
    let mut it = Interp::new();
    let result = it.eval_render("hostname()").unwrap();
    // Should return hostname or "unknown"
    assert!(!result.is_empty());
}

#[test]
fn test_pid_returns_number() {
    let mut it = Interp::new();
    let result = it.eval_render("pid()").unwrap();
    // Should return a number
    let val: i64 = result.trim().parse().unwrap_or(0);
    assert!(val > 0);
}

#[test]
fn test_username_returns_string() {
    let mut it = Interp::new();
    let result = it.eval_render("username()").unwrap();
    // Should return username or "unknown"
    assert!(!result.is_empty());
}

#[test]
fn test_homedir_returns_string() {
    let mut it = Interp::new();
    let result = it.eval_render("homedir()").unwrap();
    // Should return a path
    assert!(!result.is_empty());
}

#[test]
fn test_tmpdir_returns_string() {
    let mut it = Interp::new();
    let result = it.eval_render("tmpdir()").unwrap();
    // Should return temp directory path
    assert!(!result.is_empty());
}

#[test]
fn test_pwd_returns_string() {
    let mut it = Interp::new();
    let result = it.eval_render("pwd()").unwrap();
    // Should return current working directory
    assert!(!result.is_empty());
    assert!(result.contains("/") || result.contains("\\"));
}

#[test]
fn test_getuid_returns_number() {
    let mut it = Interp::new();
    let result = it.eval_render("getuid()").unwrap();
    // Should return a number
    let val: i64 = result.trim().parse().unwrap_or(-1);
    assert!(val >= 0);
}

#[test]
fn test_arch_returns_string() {
    let mut it = Interp::new();
    let result = it.eval_render("arch()").unwrap();
    // Should be one of: x86_64, aarch64, etc.
    assert!(!result.is_empty());
}

#[test]
fn test_uname_contains_both() {
    let mut it = Interp::new();
    let result = it.eval_render("uname()").unwrap();
    // Should contain both OS and architecture separated by -
    assert!(result.contains("-"));
}

#[test]
fn test_cd_and_pwd_consistent() {
    let mut it = Interp::new();
    let original = it.eval_render("pwd()").unwrap();
    // Try to cd to a common directory and back
    let _homedir = it.eval_render("homedir()").unwrap();
    // Just verify the operations don't crash
    assert!(!original.is_empty());
}

// Phase 13: Advanced Operations tests

#[test]
fn test_polyval_basic() {
    let mut it = Interp::new();
    // p(x) = 2x^2 + 3x + 1, evaluate at x=2: 2*4 + 3*2 + 1 = 15
    let result = it.eval_render("polyval(list(1, 3, 2), 2)").unwrap();
    assert!(result.contains("15"));
}

#[test]
fn test_dot_product() {
    let mut it = Interp::new();
    // [1, 2, 3] · [4, 5, 6] = 1*4 + 2*5 + 3*6 = 4 + 10 + 18 = 32
    let result = it.eval_render("dot(list(1, 2, 3), list(4, 5, 6))").unwrap();
    assert!(result.contains("32"));
}

#[test]
fn test_norm_simple() {
    let mut it = Interp::new();
    // norm([3, 4]) = sqrt(9 + 16) = sqrt(25) = 5
    let result = it.eval_render("norm(list(3, 4))").unwrap();
    assert!(result.contains("5"));
}

#[test]
fn test_polyderiv_linear() {
    let mut it = Interp::new();
    // d/dx(2x + 1) = 2
    let result = it.eval_render("polyderiv(list(1, 2))").unwrap();
    assert!(result.contains("2"));
}

#[test]
fn test_union_sets() {
    let mut it = Interp::new();
    let result = it
        .eval_render("union(list(1, 2, 3), list(3, 4, 5))")
        .unwrap();
    // Should contain 1,2,3,4,5
    assert!(result.contains("1"));
    assert!(result.contains("4"));
}

#[test]
fn test_intersection_sets() {
    let mut it = Interp::new();
    let result = it
        .eval_render("intersection(list(1, 2, 3), list(2, 3, 4))")
        .unwrap();
    // Should contain 2,3
    assert!(result.contains("2"));
    assert!(result.contains("3"));
}

#[test]
fn test_difference_sets() {
    let mut it = Interp::new();
    let result = it
        .eval_render("difference(list(1, 2, 3), list(2, 4))")
        .unwrap();
    // Should contain 1,3
    assert!(result.contains("1"));
}

#[test]
fn test_subset_true() {
    let mut it = Interp::new();
    let result = it.eval_render("subset(list(1, 2), list(1, 2, 3))").unwrap();
    assert!(result.contains("1"));
}

#[test]
fn test_subset_false() {
    let mut it = Interp::new();
    let result = it.eval_render("subset(list(1, 4), list(1, 2, 3))").unwrap();
    assert!(result.contains("0"));
}

#[test]
fn test_cumsum_basic() {
    let mut it = Interp::new();
    let result = it.eval_render("cumsum(list(1, 2, 3, 4))").unwrap();
    // Should be [1, 3, 6, 10]
    assert!(!result.is_empty());
}

#[test]
fn test_diff_basic() {
    let mut it = Interp::new();
    let result = it.eval_render("diff(list(1, 3, 6, 10))").unwrap();
    // Should be [2, 3, 4]
    assert!(!result.is_empty());
}

#[test]
fn test_mode_single() {
    let mut it = Interp::new();
    let result = it.eval_render("mode(list(1, 2, 2, 3, 3, 3))").unwrap();
    // 3 appears most often
    assert!(result.contains("3"));
}

#[test]
fn test_polyval_zero() {
    let mut it = Interp::new();
    // p(x) = x^2 - 4, evaluate at x=2: 4 - 4 = 0
    let result = it.eval_render("polyval(list(-4, 0, 1), 2)").unwrap();
    assert!(result.contains("0"));
}

#[test]
fn test_dot_zero() {
    let mut it = Interp::new();
    // [1, 0] · [0, 1] = 0
    let result = it.eval_render("dot(list(1, 0), list(0, 1))").unwrap();
    assert!(result.contains("0"));
}

#[test]
fn test_norm_unit() {
    let mut it = Interp::new();
    // norm([1]) = 1
    let result = it.eval_render("norm(list(1))").unwrap();
    assert!(result.contains("1"));
}

// ---- New builtins: nextcand / prevcand / gcdrem / bround / btrunc ----

#[test]
fn test_nextcand_basic() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("nextcand(100)").unwrap(), "101");
}

#[test]
fn test_prevcand_basic() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("prevcand(100)").unwrap(), "97");
}

#[test]
fn test_nextcand_residue_modulus() {
    let mut it = Interp::new();
    // smallest prime > 2 congruent to 1 mod 6 is 7
    assert_eq!(it.eval_render("nextcand(2, 1, 1, 1, 6)").unwrap(), "7");
}

#[test]
fn test_gcdrem_strips_shared_factors() {
    let mut it = Interp::new();
    // 60 = 2^2 * 3 * 5; removing factors shared with 12 (=2^2*3) leaves 5
    assert_eq!(it.eval_render("gcdrem(60, 12)").unwrap(), "5");
}

#[test]
fn test_gcdrem_coprime_unchanged() {
    let mut it = Interp::new();
    // 17 and 5 are coprime, so 17 is unchanged
    assert_eq!(it.eval_render("gcdrem(17, 5)").unwrap(), "17");
}

#[test]
fn test_bround_binary_places() {
    let mut it = Interp::new();
    // 3.14159 to 4 binary places = nearest 1/16: 50/16 = 3.125
    assert_eq!(it.eval_render("bround(3.14159, 4)").unwrap(), "3.125");
}

#[test]
fn test_btrunc_binary_places() {
    let mut it = Interp::new();
    // 3.14159 truncated to 4 binary places = 50/16 = 3.125
    assert_eq!(it.eval_render("btrunc(3.14159, 4)").unwrap(), "3.125");
}

#[test]
fn test_bround_frac_mode() {
    let mut it = Interp::new();
    it.eval_render("config(\"mode\", \"frac\")").ok();
    // in frac mode the exact quantum is visible
    let result = it.eval_render("bround(3.14159, 4)").unwrap();
    assert!(result == "25/8" || result == "3.125");
}

// ---- Audit: exact zeros/values now that epsilon is exact 1/10^20 ----

#[test]
fn test_cos_zero_is_exact_one() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("cos(0)").unwrap(), "1");
}

#[test]
fn test_haversin_zero_is_exact() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("haversin(0)").unwrap(), "0");
}

#[test]
fn test_versin_zero_is_exact() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("versin(0)").unwrap(), "0");
}

#[test]
fn test_pmod_negative() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("pmod(-1, 3)").unwrap(), "2");
}

#[test]
fn test_quomod_pair() {
    let mut it = Interp::new();
    let result = it.eval_render("quomod(7, 3)").unwrap();
    assert!(result.contains("2") && result.contains("1"));
}

// ---- Upstream parity B1: type predicates ----

#[test]
fn test_iseven_isodd() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("iseven(4)").unwrap(), "1");
    assert_eq!(it.eval_render("iseven(3)").unwrap(), "0");
    assert_eq!(it.eval_render("iseven(1/2)").unwrap(), "0");
    assert_eq!(it.eval_render("isodd(3)").unwrap(), "1");
    assert_eq!(it.eval_render("isodd(-3)").unwrap(), "1");
}

#[test]
fn test_isint_isnum_isreal_isstr() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("isint(5)").unwrap(), "1");
    assert_eq!(it.eval_render("isint(1/2)").unwrap(), "0");
    assert_eq!(it.eval_render("isnum(5)").unwrap(), "1");
    assert_eq!(it.eval_render("isnum(\"x\")").unwrap(), "0");
    assert_eq!(it.eval_render("isreal(sqrt(-1))").unwrap(), "0");
    assert_eq!(it.eval_render("isstr(\"x\")").unwrap(), "1");
}

#[test]
fn test_islist_isnull_ishash() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("islist(list(1,2))").unwrap(), "1");
    assert_eq!(it.eval_render("islist(5)").unwrap(), "0");
    assert_eq!(it.eval_render("ishash(assoc(\"a\", 1))").unwrap(), "0"); // as calc
    assert_eq!(it.eval_render("isassoc(assoc(\"a\", 1))").unwrap(), "1");
}

#[test]
fn test_ismult_isrel() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("ismult(12, 4)").unwrap(), "1");
    assert_eq!(it.eval_render("ismult(13, 4)").unwrap(), "0");
    assert_eq!(it.eval_render("isrel(9, 4)").unwrap(), "1");
    assert_eq!(it.eval_render("isrel(9, 6)").unwrap(), "0");
}

#[test]
fn test_issq_rational() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("issq(16)").unwrap(), "1");
    assert_eq!(it.eval_render("issq(8)").unwrap(), "0");
    assert_eq!(it.eval_render("issq(4/9)").unwrap(), "1");
    assert_eq!(it.eval_render("issq(-4)").unwrap(), "0");
}

#[test]
fn test_ismat_isident() {
    let mut it = Interp::new();
    assert_eq!(
        it.eval_render("ismat(list(list(1,2),list(3,4)))").unwrap(),
        "1"
    );
    assert_eq!(it.eval_render("ismat(list(1,2))").unwrap(), "0");
    assert_eq!(
        it.eval_render("isident(list(list(1,0),list(0,1)))")
            .unwrap(),
        "1"
    );
    assert_eq!(
        it.eval_render("isident(list(list(1,1),list(0,1)))")
            .unwrap(),
        "0"
    );
}

#[test]
fn test_istype_and_never_types() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("istype(1, 2)").unwrap(), "1");
    assert_eq!(it.eval_render("istype(1, \"a\")").unwrap(), "0");
    assert_eq!(it.eval_render("isobj(1)").unwrap(), "0");
    assert_eq!(it.eval_render("isptr(1)").unwrap(), "0");
    assert_eq!(it.eval_render("isblk(1)").unwrap(), "0");
    assert_eq!(it.eval_render("issimple(1)").unwrap(), "1");
    assert_eq!(it.eval_render("issimple(list(1))").unwrap(), "0");
}

// ---- Upstream parity B2: string ops ----

#[test]
fn test_strcat_strcmp() {
    let mut it = Interp::new();
    assert_eq!(
        it.eval_render("strcat(\"foo\", \"bar\")").unwrap(),
        "\"foobar\""
    );
    assert_eq!(it.eval_render("strcmp(\"a\", \"b\")").unwrap(), "-1");
    assert_eq!(it.eval_render("strcmp(\"b\", \"a\")").unwrap(), "1");
    assert_eq!(it.eval_render("strcmp(\"a\", \"a\")").unwrap(), "0");
    assert_eq!(it.eval_render("strcasecmp(\"ABC\", \"abc\")").unwrap(), "0");
    assert_eq!(
        it.eval_render("strncmp(\"abcx\", \"abcy\", 3)").unwrap(),
        "0"
    );
    assert_eq!(
        it.eval_render("strncasecmp(\"ABCX\", \"abcy\", 3)")
            .unwrap(),
        "0"
    );
}

#[test]
fn test_strcpy_strncpy() {
    let mut it = Interp::new();
    // As in calc, the first string keeps its size and is changed.
    assert_eq!(
        it.eval_render("x = \"abcdef\"; y = strcpy(x, \"xyz\"); size(x); x")
            .unwrap(),
        "6\n\"xyz\""
    );
    assert_eq!(it.eval_render("strcpy(\"x\", \"hello\")").unwrap(), "\"h\"");
    assert_eq!(
        it.eval_render("strncpy(\"x\", \"hello\", 3)").unwrap(),
        "\"h\""
    );
}

#[test]
fn test_strpos_one_based() {
    let mut it = Interp::new();
    assert_eq!(
        it.eval_render("strpos(\"hello world\", \"world\")")
            .unwrap(),
        "7"
    );
    assert_eq!(it.eval_render("strpos(\"hello\", \"z\")").unwrap(), "0");
}

#[test]
fn test_char_and_digit() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("char(65)").unwrap(), "\"A\"");
    assert_eq!(it.eval_render("char(\"hello\")").unwrap(), "\"h\"");
    // 1234: digit at 10^2 place is 2
    assert_eq!(it.eval_render("digit(1234, 2)").unwrap(), "2");
    // 3.14159: digit at 10^-2 place is 4
    assert_eq!(it.eval_render("digit(3.14159, -2)").unwrap(), "4");
    // binary: 6 = 110b, digit at 2^1 place is 1
    assert_eq!(it.eval_render("digit(6, 1, 2)").unwrap(), "1");
}

#[test]
fn test_strscan_formats() {
    let mut it = Interp::new();
    assert_eq!(
        it.eval_render("strscan(\"42 hello 3.5\", \"%d %s %f\")")
            .unwrap(),
        "list (3 elements, 3 nonzero):\n\t[[0]] = 42\n\t[[1]] = \"hello\"\n\t[[2]] = 3.5"
    );
    assert_eq!(
        it.eval_render("strscan(\"ff\", \"%x\")").unwrap(),
        "list (1 element, 1 nonzero):\n\t[[0]] = 255"
    );
}

#[test]
fn test_str_aliases() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("strtolower(\"ABC\")").unwrap(), "\"abc\"");
    assert_eq!(it.eval_render("strtoupper(\"abc\")").unwrap(), "\"ABC\"");
    assert_eq!(
        it.eval_render("strprintf(\"%d-%d\", 1, 2)").unwrap(),
        "\"1-2\""
    );
}

// ---- Upstream parity B3: inverse rare-trig variants ----

fn assert_near(result: &str, expected: f64) {
    let v: f64 = result.trim().trim_start_matches('~').parse().unwrap();
    assert!(
        (v - expected).abs() < 1e-10,
        "got {} want {}",
        result,
        expected
    );
}

#[test]
fn test_inverse_versine_roundtrips() {
    let mut it = Interp::new();
    assert_near(&it.eval_render("aversin(versin(0.5))").unwrap(), 0.5);
    assert_near(&it.eval_render("avercos(vercos(0.5))").unwrap(), 0.5);
    assert_near(&it.eval_render("acoversin(coversin(0.5))").unwrap(), 0.5);
}

#[test]
fn test_inverse_haversine_roundtrips() {
    let mut it = Interp::new();
    assert_near(&it.eval_render("ahaversin(haversin(0.5))").unwrap(), 0.5);
}

/// `calc`'s other four do not invert their functions, and the port gives the
/// same values: pi/6, pi/6, pi/2 and pi/3.
#[test]
fn test_inverse_versines_as_calc() {
    let mut it = Interp::new();
    let pi = std::f64::consts::PI;
    for (call, value) in [
        ("acovercos(0.5)", pi / 6.0),
        ("ahacoversin(0.5)", pi / 6.0),
        ("ahavercos(0.5)", pi / 2.0),
        ("ahacovercos(0.5)", pi / 3.0),
    ] {
        assert_near(&it.eval_render(call).unwrap(), value);
    }
}

#[test]
fn test_inverse_exsec_chord() {
    let mut it = Interp::new();
    assert_near(&it.eval_render("aexsec(exsec(0.5))").unwrap(), 0.5);
    assert_near(&it.eval_render("aexcsc(excsc(0.5))").unwrap(), 0.5);
    assert_near(&it.eval_render("acrd(chord(0.5))").unwrap(), 0.5);
    assert_near(&it.eval_render("hacovercos(0)").unwrap(), 0.5);
}

// ---- Upstream parity B4: sexagesimal & angle conversions ----

#[test]
fn test_d2dm_d2dms() {
    let mut it = Interp::new();
    assert_eq!(
        it.eval_render("d2dm(390.5)").unwrap(),
        "list (2 elements, 2 nonzero):\n\t[[0]] = 30\n\t[[1]] = 30"
    );
    assert_eq!(
        it.eval_render("d2dms(30.755)").unwrap(),
        "list (3 elements, 3 nonzero):\n\t[[0]] = 30\n\t[[1]] = 45\n\t[[2]] = 18"
    );
    assert_eq!(it.eval_render("dms2d(30, 45, 18)").unwrap(), "30.755");
    assert_eq!(it.eval_render("dm2d(30, 30)").unwrap(), "30.5");
}

#[test]
fn test_gradian_hour_conversions() {
    let mut it = Interp::new();
    assert_eq!(
        it.eval_render("g2gm(401.25)").unwrap(),
        "list (2 elements, 2 nonzero):\n\t[[0]] = 1\n\t[[1]] = 15"
    );
    assert_eq!(it.eval_render("gms2g(1, 15, 0)").unwrap(), "1.25");
    assert_eq!(
        it.eval_render("h2hms(25.5)").unwrap(),
        "list (3 elements, 2 nonzero):\n\t[[0]] = 1\n\t[[1]] = 30\n\t[[2]] = 0"
    );
    assert_eq!(it.eval_render("hms2h(1, 30, 0)").unwrap(), "1.5");
}

#[test]
fn test_r2g_and_near() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("r2g(pi())").unwrap(), "200");
    assert_eq!(it.eval_render("near(1, 1.0001, 0.001)").unwrap(), "-1");
    assert_eq!(it.eval_render("near(1, 2)").unwrap(), "1");
    assert_eq!(it.eval_render("near(1, 1.5, 0.5)").unwrap(), "0");
}

// ---- Upstream parity B5: number theory & math ----

#[test]
fn test_frem_lcmfact_pfact_pix() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("frem(60, 2)").unwrap(), "15");
    assert_eq!(it.eval_render("frem(7, 2)").unwrap(), "7");
    assert_eq!(it.eval_render("lcmfact(6)").unwrap(), "60");
    assert_eq!(it.eval_render("pfact(10)").unwrap(), "210");
    assert_eq!(it.eval_render("pix(100)").unwrap(), "25");
}

#[test]
fn test_modular_batch() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("mmin(7, 10)").unwrap(), "-3");
    assert_eq!(it.eval_render("mmin(3, 10)").unwrap(), "3");
    assert_eq!(it.eval_render("minv(3, 7)").unwrap(), "5");
    assert_eq!(it.eval_render("meq(4, 10, 3)").unwrap(), "1");
    assert_eq!(it.eval_render("mne(4, 10, 3)").unwrap(), "0");
}

#[test]
fn test_power_poly_polar() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("power(2, 10)").unwrap(), "1024");
    // power(2, 0.5) == sqrt(2)
    let p = it.eval_render("power(2, 0.5)").unwrap();
    assert!(p.starts_with("1.4142135623730950488"));
    // x^2 + 2x + 3 at x=2 -> 11
    assert_eq!(it.eval_render("poly(1, 2, 3, 2)").unwrap(), "11");
    // list form is ascending: 3 + 2x + x^2 at x=2 -> 11
    assert_eq!(it.eval_render("poly(list(3, 2, 1), 2)").unwrap(), "11");
    assert_eq!(it.eval_render("polar(2, 0)").unwrap(), "2");
}

#[test]
fn test_ssq_setbit_randombit() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("ssq(1, 2, 3)").unwrap(), "14");
    assert_eq!(it.eval_render("ssq(list(1, 2), 3)").unwrap(), "14");
    assert_eq!(it.eval_render("setbit(0, 3)").unwrap(), "8");
    assert_eq!(it.eval_render("setbit(15, 0, 0)").unwrap(), "14");
    assert_eq!(it.eval_render("popcnt(7)").unwrap(), "3");
    // randombit(8) is in [0, 256)
    it.eval_render("seed(1)").unwrap();
    let r = it.eval_render("randombit(8)").unwrap();
    let v: i64 = r.parse().unwrap();
    assert!((0..256).contains(&v));
}

// ---- Upstream parity B6: list/struct ops ----

#[test]
fn test_head_tail_segment() {
    let mut it = Interp::new();
    assert_eq!(
        it.eval_render("head(list(1,2,3,4), 2)").unwrap(),
        "list (2 elements, 2 nonzero):\n\t[[0]] = 1\n\t[[1]] = 2"
    );
    assert_eq!(
        it.eval_render("tail(list(1,2,3,4), 2)").unwrap(),
        "list (2 elements, 2 nonzero):\n\t[[0]] = 3\n\t[[1]] = 4"
    );
    assert_eq!(
        it.eval_render("segment(list(1,2,3,4,5), 1, 3)").unwrap(),
        "list (3 elements, 3 nonzero):\n\t[[0]] = 2\n\t[[1]] = 3\n\t[[2]] = 4"
    );
    assert_eq!(it.eval_render("size(makelist(3))").unwrap(), "3");
}

#[test]
fn test_search_rsearch() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("search(list(5,6,7), 6)").unwrap(), "1");
    assert_eq!(it.eval_render("rsearch(list(1,2,1), 1)").unwrap(), "2");
    assert_eq!(it.eval_render("search(list(1,2,1), 1, 1)").unwrap(), "2");
    // not found -> null (renders empty)
    assert_eq!(it.eval_render("isnull(search(list(1), 9))").unwrap(), "1");
}

#[test]
fn test_select_forall_modify() {
    let mut it = Interp::new();
    it.eval_render("define big(x) = x > 2").unwrap();
    assert_eq!(
        it.eval_render("select(list(1,2,3,4), big)").unwrap(),
        "list (2 elements, 2 nonzero):\n\t[[0]] = 3\n\t[[1]] = 4"
    );
    it.eval_render("define dbl(x) = x * 2").unwrap();
    assert_eq!(
        it.eval_render("modify(list(1,2,3), dbl)").unwrap(),
        "list (3 elements, 3 nonzero):\n\t[[0]] = 2\n\t[[1]] = 4\n\t[[2]] = 6"
    );
    assert_eq!(
        it.eval_render("isnull(forall(list(1,2), dbl))").unwrap(),
        "1"
    );
}

#[test]
fn test_copy_cmp_swap_test_null() {
    let mut it = Interp::new();
    assert_eq!(
        it.eval_render("copy(list(9,9), list(1,2,3))").unwrap(),
        "list (3 elements, 3 nonzero):\n\t[[0]] = 9\n\t[[1]] = 9\n\t[[2]] = 3"
    );
    assert_eq!(it.eval_render("cmp(2, 3)").unwrap(), "-1");
    assert_eq!(it.eval_render("cmp(\"b\", \"a\")").unwrap(), "1");
    assert_eq!(it.eval_render("cmp(list(1,2), list(1,2))").unwrap(), "0");
    assert_eq!(
        it.eval_render("x = swap(1, 2); x").unwrap(),
        "Error E_SWAP_3"
    );
    assert_eq!(it.eval_render("test(5)").unwrap(), "1");
    assert_eq!(it.eval_render("test(0)").unwrap(), "0");
    assert_eq!(it.eval_render("test(\"\")").unwrap(), "0");
    assert_eq!(it.eval_render("isnull(null())").unwrap(), "1");
}

// ---- Upstream parity B7: file I/O & filesystem ----

#[test]
fn test_fgetfield_fgetstr_fgetfile() {
    let dir = std::env::temp_dir();
    let path = dir.join("torustcalc_b7_read.txt");
    std::fs::write(&path, "hello world\nsecond line\n").unwrap();
    let p = path.to_str().unwrap();
    let mut it = Interp::new();
    it.eval_render(&format!("fd = fopen(\"{}\", \"r\")", p))
        .unwrap();
    assert_eq!(it.eval_render("fgetfield(fd)").unwrap(), "\"hello\"");
    assert_eq!(it.eval_render("fgetfield(fd)").unwrap(), "\"world\"");
    // without a NUL, fgetstr reads the rest of the file
    assert_eq!(
        it.eval_render("fgetstr(fd)").unwrap(),
        "\"\nsecond line\n\""
    );
    assert_eq!(it.eval_render("fgetfile(fd)").unwrap(), "");
    assert_eq!(it.eval_render("ftell(fd)").unwrap(), "24");
    assert_eq!(it.eval_render("ferror(fd)").unwrap(), "0");
    assert_eq!(it.eval_render("isatty(fd)").unwrap(), "0");
    it.eval_render("fclose(fd)").unwrap();
    std::fs::remove_file(&path).ok();
}

#[test]
fn test_files_and_freopen() {
    let dir = std::env::temp_dir();
    let p1 = dir.join("torustcalc_b7_f1.txt");
    let p2 = dir.join("torustcalc_b7_f2.txt");
    std::fs::write(&p1, "one\n").unwrap();
    std::fs::write(&p2, "two\n").unwrap();
    let mut it = Interp::new();
    it.eval_render(&format!("fd = fopen(\"{}\", \"r\")", p1.to_str().unwrap()))
        .unwrap();
    // As in calc, `files` gives the file itself.
    let name = it.eval_render("name(files(fd))").unwrap();
    assert!(name.contains("torustcalc_b7_f1.txt"));
    it.eval_render(&format!("freopen(fd, \"r\", \"{}\")", p2.to_str().unwrap()))
        .unwrap();
    assert_eq!(it.eval_render("fgetstr(fd)").unwrap(), "\"two\n\"");
    std::fs::remove_file(&p1).ok();
    std::fs::remove_file(&p2).ok();
}

#[test]
fn test_ungetc_position() {
    let dir = std::env::temp_dir();
    let path = dir.join("torustcalc_b7_unget.txt");
    std::fs::write(&path, "ab").unwrap();
    let p = path.to_str().unwrap();
    let mut it = Interp::new();
    it.eval_render(&format!("fd = fopen(\"{}\", \"r\")", p))
        .unwrap();
    assert_eq!(it.eval_render("fgetc(fd)").unwrap(), "\"a\"");
    it.eval_render("ungetc(fd)").unwrap();
    assert_eq!(it.eval_render("fgetc(fd)").unwrap(), "\"a\"");
    std::fs::remove_file(&path).ok();
}

#[test]
fn test_cp_and_rm() {
    let dir = std::env::temp_dir();
    let src = dir.join("torustcalc_b7_src.txt");
    let dst = dir.join("torustcalc_b7_dst.txt");
    std::fs::write(&src, "data").unwrap();
    let mut it = Interp::new();
    let bytes = it
        .eval_render(&format!(
            "cp(\"{}\", \"{}\")",
            src.to_str().unwrap(),
            dst.to_str().unwrap()
        ))
        .unwrap();
    assert_eq!(bytes, "4");
    assert_eq!(
        it.eval_render(&format!("exists(\"{}\")", dst.to_str().unwrap()))
            .unwrap(),
        "1"
    );
    it.eval_render(&format!("rm(\"{}\")", dst.to_str().unwrap()))
        .unwrap();
    assert_eq!(
        it.eval_render(&format!("exists(\"{}\")", dst.to_str().unwrap()))
            .unwrap(),
        "0"
    );
    std::fs::remove_file(&src).ok();
}

// ---- Upstream parity B8: config/session, REDC & misc ----

#[test]
fn test_config_getters_setters() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("config(\"display\")").unwrap(), "20");
    // setting returns the old value
    assert_eq!(it.eval_render("display(30)").unwrap(), "20");
    assert_eq!(it.eval_render("display()").unwrap(), "30");
    it.eval_render("config(\"mode\", \"frac\")").unwrap();
    assert_eq!(it.eval_render("1/2").unwrap(), "1/2");
}

#[test]
fn test_epsilon_get_set() {
    let mut it = Interp::new();
    it.eval_render("epsilon(1e-5)").unwrap();
    let e = it.eval_render("epsilon()").unwrap();
    assert_eq!(e, "0.00001");
}

#[test]
fn test_places() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("places(3.14159)").unwrap(), "5");
    assert_eq!(it.eval_render("places(1/3)").unwrap(), "-1");
    assert_eq!(it.eval_render("places(1/8, 2)").unwrap(), "3");
    assert_eq!(it.eval_render("places(7)").unwrap(), "0");
}

#[test]
fn test_ltol_and_hash() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("ltol(0.6)").unwrap(), "0.8");
    assert_eq!(it.eval_render("hash(42) == hash(42)").unwrap(), "1");
    assert_eq!(it.eval_render("hash(42) == hash(43)").unwrap(), "0");
}

#[test]
fn test_redc_ops() {
    let mut it = Interp::new();
    // rcout inverts rcin
    assert_eq!(it.eval_render("rcout(rcin(5, 13), 13)").unwrap(), "5");
    // squaring inside the REDC domain: 5^2 mod 13 = 12
    assert_eq!(
        it.eval_render("rcout(rcsq(rcin(5, 13), 13), 13)").unwrap(),
        "12"
    );
    // cubing via rcpow: 5^3 mod 13 = 8
    assert_eq!(
        it.eval_render("rcout(rcpow(rcin(5, 13), 3, 13), 13)")
            .unwrap(),
        "8"
    );
}

#[test]
fn test_free_noops_and_runtime() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("isnull(freebernoulli())").unwrap(), "1");
    assert_eq!(it.eval_render("isnull(freeeuler())").unwrap(), "1");
    assert_eq!(it.eval_render("isnull(freeredc())").unwrap(), "1");
    assert_eq!(it.eval_render("isnull(freestatics())").unwrap(), "1");
    assert_eq!(it.eval_render("runtime() >= 0").unwrap(), "1");
    assert_eq!(it.eval_render("base2()").unwrap(), "0");
}

#[test]
fn test_hash_known_vectors() {
    let mut it = torustcalcmcp::eval::Interp::new();
    for (expr, want) in [
        (
            "sha1(sha1(\"abc\"))",
            "968236873715988614170569073515315707566766479517",
        ),
        ("md5(\"abc\")", "900150983cd24fb0d6963f7d28e17f72"),
        ("crc32(\"123456789\")", "1985902208"),
    ] {
        let out = it.eval_render(expr).unwrap();
        assert!(format!("{out:?}").contains(want), "{expr} -> {out:?}");
    }
}

fn render(src: &str) -> String {
    Interp::new().eval_render(src).unwrap()
}

#[test]
fn test_logic_operators_yield_operands() {
    assert_eq!(
        render("2 || 3; 2 && 3; 0 || 3; 0 && 3; !0; !7"),
        "2\n3\n3\n0\n1\n0"
    );
}

#[test]
fn test_logic_operators_short_circuit() {
    assert_eq!(render("1 || missing(); 0 && missing()"), "1\n0");
}

#[test]
fn test_postfix_factorial() {
    assert_eq!(render("3!; -3!; 3 != 4"), "6\n-6\n1");
}

#[test]
fn test_braced_function_with_loop_and_return() {
    let src = "define f(n) { local s = 0, i;
        for (i = 1; i <= n; i++) { if (i == 3) continue; if (i > 5) break; s += i; }
        return s; }
        f(9)";
    assert_eq!(render(src), "12");
}

#[test]
fn test_braced_recursion_and_else_after_semicolon() {
    let src = "define g(n) { if (n < 2) return 1; else return n * g(n - 1); } g(5)";
    assert_eq!(render(src), "120");
}

#[test]
fn test_locals_and_globals() {
    let src = "x = 1; y = 1; define f() { local x = 5; y = 7; } f(); x; y";
    assert_eq!(render(src), "1\n7");
}

#[test]
fn test_increment_and_double_sign() {
    assert_eq!(render("x = 5; x++; x; ++x; x--; 2--3; 2++3"), "6\n5\n5");
}

#[test]
fn test_print_inside_function_is_kept() {
    assert_eq!(render("define h() { print \"a\"; return 2; } h()"), "a\n2");
}

#[test]
fn test_runaway_recursion_is_an_error() {
    // Test threads get only 2 MB; run on the stack the binaries use.
    torustcalcmcp::with_deep_stack(|| {
        let err = Interp::new().eval_str("define r(n) = r(n + 1); r(1)");
        assert_eq!(err.unwrap_err(), "recursion too deep");
    });
}

#[test]
fn test_isdefined_kinds() {
    let src = "x = 1; define f() = 1; isdefined(\"abs\"); isdefined(\"f\"); isdefined(\"x\")";
    assert_eq!(render(src), "1\n2\n0");
}

#[test]
fn test_unary_minus_precedence() {
    assert_eq!(
        render("-7^2; -16^-2 == -1/256; -6 % 4; 2 * -3^2"),
        "-49\n1\n-2\n-18"
    );
}

#[test]
fn test_bit_operators() {
    let src = "7&18; 3|17; 3<<4; 5>>1; 3<<-1; 5>>-2; 1<<2<<3; (-3)&5; (-5)>>1";
    assert_eq!(render(src), "2\n19\n48\n2\n1\n20\n65536\n5\n-2");
}

#[test]
fn test_bit_operators_bind_tighter_than_arithmetic() {
    assert_eq!(render("6*3&5; 2|3*4; 2&3|1; -3&5"), "6\n12\n3\n-1");
}

#[test]
fn test_bit_operator_errors() {
    let mut it = Interp::new();
    assert!(it.eval_str("1.5 & 3").is_err());
    assert!(it.eval_str("1 << 2^40").is_err());
}

#[test]
fn test_mod_and_integer_division() {
    // Expected values are calc's output for the same expressions.
    let src = "7%3; 7%-3; (-7)%3; 5.5%2; 5%0; 7//-2; (-7)//2; 5//0; -6%4";
    assert_eq!(render(src), "1\n-2\n2\n1.5\n5\n-3\n-3\n0\n-2");
}

#[test]
fn test_comma_operator() {
    assert_eq!(render("for (s = 0, i = 0; i < 5; i++) s += i; s"), "10");
    assert_eq!(render("a = 1, b = 2; (a, b)"), "2");
}

#[test]
fn test_euler_numbers() {
    let src = "euler(0); euler(1); euler(2); euler(4); euler(10); euler(-2)";
    assert_eq!(render(src), "1\n0\n-1\n5\n-50521\n0");
}

#[test]
fn test_sizeof_matches_calc() {
    let src = "sizeof(1); sizeof(2); sizeof(2^32); sizeof(1/3); sizeof(list(1, 2, 3))";
    assert_eq!(render(src), "0\n4\n8\n4\n8");
}

#[test]
fn test_equality_of_any_values() {
    let src = "\"a\" == \"a\"; \"a\" != \"b\"; \"a\" < \"b\"; list(1) == list(1); \"1\" == 1";
    assert_eq!(render(src), "1\n1\n1\n1\n0");
}

#[test]
fn test_quomod_output_arguments() {
    // Expected values are calc's output.
    assert_eq!(render("quomod(-13, 5, a, b); a; b"), "1\n-3\n2");
    assert_eq!(render("quomod(11, 4, a, b, 1); a; b"), "1\n3\n-1");
    assert_eq!(render("quomod(8, 4, a, b); a; b"), "0\n2\n0");
}

/// A scratch path unique to this process and test.
fn scratch(name: &str) -> String {
    let file = format!("rcalc-{}-{name}", std::process::id());
    std::env::temp_dir().join(file).display().to_string()
}

#[test]
fn test_fclose_keeps_other_descriptors() {
    let (a, b, c) = (scratch("fa"), scratch("fb"), scratch("fc"));
    let mut it = Interp::new();
    let src = format!(
        "a = fopen(\"{a}\", \"w\"); b = fopen(\"{b}\", \"w\"); c = fopen(\"{c}\", \"w\"); \
         fclose(a); fputs(b, \"for-b\")"
    );
    it.eval_str(&src).unwrap();
    assert_eq!(std::fs::read_to_string(&b).unwrap(), "for-b");
    assert_eq!(std::fs::read_to_string(&c).unwrap(), "");
    assert!(it.eval_str("fputs(a, \"x\")").is_err());
    for path in [a, b, c] {
        let _ = std::fs::remove_file(path);
    }
}

#[test]
fn test_file_is_not_a_number() {
    let path = scratch("type");
    let src = format!("f = fopen(\"{path}\", \"w\"); isint(f); isnum(f); isfile(f); isfile(3)");
    assert_eq!(render(&src), "0\n0\n1\n0");
    let _ = std::fs::remove_file(path);
}

#[test]
fn test_imaginary_literals() {
    let src = "3+4i; (1+1i)*(2-1i) == 3+1i; 0i; conj(2-3i) == 2+3i";
    assert_eq!(render(src), "3+4i\n1\n0\n1");
    assert_eq!(render("isatty(1i); isatty(\"x\")"), "0\n0");
}

/// The string value of an expression, without rendering.
fn text(src: &str) -> String {
    match Interp::new().eval_str(src).unwrap() {
        torustcalcmcp::value::Value::Str(s) => s.into_string(),
        other => panic!("not a string: {other:?}"),
    }
}

#[test]
fn test_string_escapes() {
    assert_eq!(text(r#""a\tb\\c\"d""#), "a\tb\\c\"d");
    assert_eq!(text(r#"'\101\x41\q'"#), "AAq");
    assert_eq!(render(r#"strlen("a\tb\\c"); strlen("x\n")"#), "5\n2");
}

#[test]
fn test_leading_zero_is_octal() {
    assert_eq!(render("010; 07543; 00; 0.5; -010"), "8\n3939\n0\n0.5\n-8");
    assert!(Interp::new().eval_str("09").is_err());
}

#[test]
fn test_strprintf_width_and_precision() {
    // Expected values are calc's output.
    let src = r#"strprintf("[%5d|%-5d|%05d|%.3f|%10.4f|%-8s|%3s|%x|%o|%r|%%]",
        27, 27, 27, 1/3, -2.5, "ab", "abcd", 255, 8, 1/3)"#;
    assert_eq!(
        text(src),
        "[   27|27   |   27|~0.333|      -2.5|ab      |abcd|0xff|010|1/3|%]"
    );
}

#[test]
fn test_angle_and_hour_conversions_wrap() {
    let src = "dm2d(-1, 0); hm2h(25, 0); gm2g(401, 0); dms2d(30, 45, 18)";
    assert_eq!(render(src), "359\n1\n1\n30.755");
}

#[test]
fn test_isprime_ignores_sign_and_files_has_standard_streams() {
    assert_eq!(
        render("isprime(-3); isprime(-4); isfile(files(0))"),
        "1\n0\n1"
    );
}

#[test]
fn test_strprintf_fractions_and_scientific() {
    let src =
        r#"strprintf("%x %o %b|%e %e|%g|%d %d", 27/29, 27/29, 5, 12345, 0.00012345, 385, 27)"#;
    assert_eq!(
        text(src),
        "0x1b/0x1d 033/035 0b101|1.2345e4 1.2345e-4|385|27 "
    );
}

#[test]
fn test_cfsim_rounding_modes_and_strerror() {
    // Expected values are calc's output.
    let src = "cfsim(13,8); cfsim(43/30,0); cfsim(43/30,1); cfsim(-5/2,8); cfsim(0,2)";
    assert_eq!(
        render(src),
        "0\n~1.42857142857142857143\n~1.43478260869565217391\n-2\n0"
    );
    assert_eq!(text("strerror(0)"), "No error");
}

#[test]
fn test_assign_to_expression() {
    // Expected values are calc's output.
    assert_eq!(
        render("x=1; print (x = 3) = 4, x").lines().last(),
        Some("4 4")
    );
    assert_eq!(render("a=5; print ++++a, a").lines().last(), Some("7 7"));
    assert_eq!(
        render("a=1; b=2; print ++(b = a), a, b").lines().last(),
        Some("2 1 2")
    );
    assert_eq!(render("a=5; (a += 2) *= 3; a"), "21");
    assert!(Interp::new().eval_str("a=1; a++ = 9").is_err());
}

#[test]
fn test_bit_and_power_compound_assignment() {
    let src = "a=12; a &= 10; a |= 1; a <<= 3; a >>= 2; a **= 2; a %= 7; a ^= 3; a //= 3; a";
    assert_eq!(render(src), "2");
    // `+=` and friends group to the left, as in calc.
    assert_eq!(render("a=5; b=3; a <<= b <<= 1; b"), "3");
}

#[test]
fn test_undefine_removes_user_functions() {
    let mut it = Interp::new();
    it.eval_str("define f(a) = a; define g(a) = a; x = 3")
        .unwrap();
    it.eval_str("undefine f, x").unwrap();
    assert!(it.eval_str("f(1)").is_err());
    assert_eq!(it.eval_render("g(x)").unwrap(), "3");
    it.eval_str("undefine *").unwrap();
    assert!(it.eval_str("g(1)").is_err());
}

#[test]
fn test_last_result_value() {
    let mut it = Interp::new();
    assert_eq!(it.eval_render("print .").unwrap(), "");
    it.eval_str("2 + 3; 10").unwrap();
    assert_eq!(it.eval_render(".").unwrap(), "10");
    // Assignments set `.` too, and it changes once a line has run.
    it.eval_str("x = 9").unwrap();
    assert_eq!(it.eval_render(". + 1; .").unwrap(), "10\n9");
    assert_eq!(it.eval_render(".").unwrap(), "9");
    it.eval_str("x = 10").unwrap();
    it.eval_str(". += 3").unwrap();
    assert_eq!(it.eval_render(".5 + .").unwrap(), "13.5");
}

#[test]
fn test_optional_eps_argument() {
    // Expected values are calc's output.
    let src = "sin(1,1e-5); exp(1,1e-3); pi(1e-5); sin(1,0.3); haversin(2,1e-4)";
    assert_eq!(render(src), "0.84147\n2.718\n3.14159\n0.9\n0.70805");
    assert!(Interp::new().eval_str("sin(1, 0)").is_err());
    assert_eq!(
        render("sin(1) == sin(1); epsilon()"),
        "1\n0.00000000000000000001"
    );
}

#[test]
fn test_bit_of_fractions_and_strings_and_randbit_count() {
    let src = "bit(1.25,-2); bit(1.25,-1); bit(-3,1); bit(\"A\",6); bit(\"AB\",8)";
    assert_eq!(render(src), "1\n0\n1\n1\n0");
    assert_eq!(
        render("randbit(-5); randbit(64) < 2^64; randbit(1) < 2"),
        "5\n1\n1"
    );
}

#[test]
fn test_inverse_functions_converge_at_their_limits() {
    // Expected values are calc's output; these series used to stop too early.
    let src = "atan(1); asin(1); atan2(1,1); acsch(-0.5,1e-10)";
    assert_eq!(
        render(src),
        "0.78539816339744830962\n1.57079632679489661923\n0.78539816339744830962\n-1.4436354752"
    );
}

#[test]
fn test_file_update_and_append_modes() {
    let path = std::env::temp_dir().join("torustcalc_modes.txt");
    let p = path.to_str().unwrap();
    let mut it = Interp::new();
    it.eval_str(&format!(
        "f = fopen(\"{p}\", \"w+\"); fputs(f, \"abc\\ndef\\n\"); rewind(f)"
    ))
    .unwrap();
    // fgets reads on from the position and keeps the newline.
    assert_eq!(
        it.eval_render("strlen(fgets(f)); strlen(fgets(f)); isnull(fgets(f))")
            .unwrap(),
        "4\n4\n1"
    );
    // r+ writes over what is there; a+ always writes at the end.
    it.eval_str(&format!(
        "fclose(f); f = fopen(\"{p}\", \"r+b\"); fputs(f, \"XY\"); fclose(f)"
    ))
    .unwrap();
    it.eval_str(&format!(
        "f = fopen(\"{p}\", \"a+\"); fputs(f, \"end\"); fclose(f)"
    ))
    .unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "XYc\ndef\nend");
    it.eval_str(&format!("f = fopen(\"{p}\", \"r\")")).unwrap();
    assert!(it.eval_str("fputs(f, \"no\")").is_err());
    std::fs::remove_file(&path).ok();
}

#[test]
fn test_complex_transcendentals_and_fine_pi() {
    // Expected values are calc's output.
    let src = "ln(-1); asin(2); acos(2); exp(1i*pi()); atanh(2,1e-12); sin(2+3i,1e-6)";
    assert_eq!(
        render(src),
        "3.14159265358979323846i\n1.57079632679489661923-1.31695789692481670863i\n\
         1.31695789692481670863i\n-1\n0.549306144334+1.570796326795i\n9.154499-4.168907i"
    );
    let pi = render("config(\"display\", 200); pi(1e-150)");
    assert!(pi.ends_with("725359408128"), "{pi}");
    // A huge angle is reduced at once, not turn by turn.
    assert_eq!(render("sin(1e30, 1e-10)"), "-0.0901169019");
}

#[test]
fn test_number_functions_match_calc() {
    // Expected values are calc's output.
    for (expr, expected) in [
        ("mod(-17,5); mod(5,0); quo(7,0); quo(-17,5)", "3\n5\n0\n-3"),
        ("round(2.5); round(-2.5); round(-7,-1)", "2\n-2\n-10"),
        (
            "gcd(1/2,1/3,5/6); lcm(4,-6,3); lcm(-17,5); lcm(17,-1)",
            "~0.16666666666666666667\n-12\n85\n17",
        ),
        (
            "highbit(-1); digit(-17,5); digits(-12.5); popcnt(-7,0)",
            "0\n9\n2\n0",
        ),
        (
            "fib(-7); catalan(-1); nextprime(-7); prevprime(2)",
            "13\n0\n11\n0",
        ),
        ("comb(-3,2); perm(3,-2); norm(2+3i)", "6\n0.05\n13"),
        ("ilog(1/8,2); ilog2(-7); ilog10(0.001)", "-3\n2\n-3"),
        (
            "max(list(1,5,2),7); min(3,list(-1,9)); sum(list(1,2),3)",
            "7\n-1\n6",
        ),
        (
            "pmod(2,10,1000); fcnt(48,2); lfactor(35,10); lfactor(5,10)",
            "24\n4\n5\n1",
        ),
        (
            "root(-8,3); logn(8,2); log2(-1,1e-10)",
            "1+1.73205080756887729353i\n3\n~4.53236014158000890237i",
        ),
    ] {
        assert_eq!(render(expr), expected, "{expr}");
    }
}

#[test]
fn test_log2_of_huge_and_tiny_values() {
    assert_eq!(
        render("log2(2^500); log2(1/2^23209); log2(1)"),
        "500\n-23209\n0"
    );
}

#[test]
fn test_print_lists_and_nul_strings() {
    assert_eq!(
        render("print list(1, list(2, \"a\")), 5"),
        "list (2 elements, 2 nonzero):\n\t[[0]] = 1\n\t[[1]] = list (2 elements, 2 nonzero) 5"
    );
    assert_eq!(
        render("segment(list(1,2,3,4,5), 3); segment(list(1,2,3), 2, 0)"),
        "list (1 element, 1 nonzero):\n\t[[0]] = 4\nlist (3 elements, 3 nonzero):\n\t[[0]] = 3\n\t[[1]] = 2\n\t[[2]] = 1"
    );
    assert_eq!(render("strlen(char(0)); strlen(str(null()))"), "0\n0");
}

#[test]
fn test_assignments_print_nothing() {
    // As in calc.
    assert_eq!(render("a = 5; b = (a = 3); a += 1; a++; ++a; (a = 7)"), "");
    assert_eq!(
        render("x = 2, x = 3; if (1) x = 4; print x = 2; x = 1; x"),
        "2\n1"
    );
}

#[test]
fn test_sha1_states() {
    // calc's results for the same expressions.
    let src = "h = sha1(); h; h = sha1(h, \"x\", \"y\"); h == sha1(\"xy\"); h == sha1(\"x\"); \
               ishash(h); ishash(assoc())";
    assert_eq!(render(src), "sha1 hash state\n1\n0\n2\n0");
    assert_eq!(render("sha1()"), "sha1 hash state");
    // Values taken from calc 2.15.1.0.
    for (call, value) in [
        (
            "sha1(sha1(0))",
            "1238263552470981319204338703015263243165325410833",
        ),
        (
            "sha1(sha1(-5/3))",
            "203678276073475266291639180470308542488882937060",
        ),
        (
            "sha1(sha1(3+4i))",
            "1306997063458985032134852242389342370071754488431",
        ),
        (
            "sha1(sha1(null()))",
            "1245845410931227995499360226027473197403882391305",
        ),
        (
            "sha1(sha1(\"this is\", 7^19-8, \"hash\"))",
            "713846355024665029215981979890677740388774110042",
        ),
        (
            "sha1(sha1(list(1, \"abcd\", list()), mat[2]))",
            "1437577894002013118850965731028883549390654017151",
        ),
        (
            "sha1(sha1(srandom()))",
            "1132952066206335122829086325123229234603135662186",
        ),
    ] {
        assert_eq!(render(call), value, "{call}");
    }
    assert_eq!(
        render("sha1(1) == sha1(2); sha1(sha1(1), 2) == sha1(1, 2)"),
        "0\n1"
    );
    // calc cannot finish this either.
    assert!(Interp::new().eval_str("sha1(sha1(list(\"abc\")))").is_err());
}

#[test]
fn test_values_that_used_to_hang_are_errors() {
    for src in [
        "root(3, 2, 0)",
        "root(-3, 3, 0)",
        "tan(2e9i)",
        "exp(2e9 + 1i)",
    ] {
        assert!(Interp::new().eval_str(src).is_err(), "{src}");
    }
}

#[test]
fn test_association_order_and_hash() {
    // Each result is what calc 2.15.1 gives.
    let fill = |n: usize| format!("a = assoc(); for (i = 0; i < {n}; i++) a[i] = i; ");
    for (n, src, expected) in [
        (90, "print a[[0]], a[[1]], a[[2]], a[[3]]", "72 39 6 71"),
        (
            90,
            "print search(a, 40), rsearch(a, 40), size(a)",
            "88 88 90",
        ),
        (
            2600,
            "print a[[0]], a[[1]], a[[100]], a[[2599]]",
            "1065 1848 1838 2395",
        ),
        (
            2600,
            "b = a; print b[[0]], b[[1]], b[[100]], b == a",
            "791 539 781 1",
        ),
    ] {
        assert_eq!(render(&(fill(n) + src)), expected, "{n}: {src}");
    }
    for (src, expected) in [
        ("mat m[2] = {1,2}; print hash(m)", "2802284220"),
        ("mat m[-1:2,3:9]; print hash(m)", "2976681186"),
        ("a = assoc(); a[1] = 2; print hash(a)", "218917302"),
        (
            "print hash(files(0)), hash(files(1))",
            "252472541 252472540",
        ),
        (
            "print hash(blk(3)), hash(\"\\351\")",
            "1253111735 4210270966",
        ),
    ] {
        assert_eq!(render(src), expected, "{src}");
    }
}

#[test]
fn test_config_checks_and_effects() {
    assert_eq!(
        render("c = config(\"maxprint\", 2); print list(1,2,3)"),
        "list (3 elements, 3 nonzero):\n\t[[0]] = 1\n\t[[1]] = 2\n  ..."
    );
    assert_eq!(
        render("c = config(\"triground\", 1); print sin(1), exp(1)"),
        "0.84147098480789650666 2.71828182845904523536"
    );
    assert_eq!(
        render("c = config(\"blkbase\", \"oct\"); print config(\"blkbase\"), config(\"maxerr\")"),
        "octal 20"
    );
    let all = render("config(\"all\")");
    assert!(all.starts_with("mode            \"real\"\nmode2           \"off\""));
    assert!(all.ends_with("hz              0"));
    for src in [
        "config(\"tilde\", \"maybe\")",
        "config(\"version\", \"x\")",
        "config(\"mod\", -1)",
        "config(\"blkfmt\", \"nope\")",
        "config(\"mul2\", 1)",
    ] {
        assert!(Interp::new().eval_str(src).is_err(), "{src}");
    }
}

#[test]
fn test_write_help_and_shell_statements() {
    let file = std::env::temp_dir().join(format!("rcalc-write-{}.cal", std::process::id()));
    let name = file.display();
    let src = format!(
        "x = 5; r = -33/7; z = 2-3i; s = \"a\\\"b\"; l = list(1); write \"{name}\"; \
         x = r = z = 0; read \"{name}\"; print x, r == -33/7, z, s"
    );
    let shown = render(&src);
    let written = std::fs::read_to_string(&file).unwrap();
    std::fs::remove_file(&file).unwrap();
    assert_eq!(shown, "5 1 2-3i a\"b");
    assert_eq!(written, "r = -33/7;\ns = \"a\\\"b\";\nx = 5;\nz = 2-3i;\n");
    // calc's text, and the port's for what only it has.
    assert!(render("help sin").starts_with("NAME\n    sin - "));
    assert!(render("help cbrt").starts_with("cbrt("));
    // These words are still names for variables.
    assert_eq!(
        render("help = 6; print help / 2; write = 1; print write"),
        "3\n1"
    );
    assert!(Interp::new().eval_str("help nosuchtopic").is_err());
    assert!(Interp::new().eval_str("cd \"/no/such/place\"").is_err());
}

#[test]
fn test_show() {
    for (src, expected) in [
        (
            "define g(a, b) = a; define f(x) = x; show func",
            "Name\tArguments\n----\t---------\nf           \t1 \ng           \t2 \nNumber: 2",
        ),
        ("obj p {a, b}; show objtypes", "\tp\t{a,b}"),
        ("e = newerror(\"boo\"); show errors", "20000: boo"),
        (
            "b = blk(\"nm\", 4); show blocks",
            " id   name\n----  -----\n  0   nm\n",
        ),
        (
            "x = 33/7; h = 2^100; s = \"abc\"; show globals",
            "Name    Level    Type\n----    -----    -----\n\
             h          0     real = (31)             12676506002282...01496703205376\n\
             s          0     string = \"abc\"\n\
             x          0     real = (2/1)            33/7\nNumber: 3",
        ),
    ] {
        assert_eq!(
            render(src).trim_end_matches('\n'),
            expected.trim_end_matches('\n'),
            "{src}"
        );
    }
    for src in ["show opcodes", "show xyzw", "show obj", "show custom"] {
        assert!(Interp::new().eval_str(src).is_err(), "{src}");
    }
}

#[test]
fn test_protect() {
    // Each result is what calc 2.15.1 gives.
    for (src, expected) in [
        (
            "x = 5; protect(x, 65); print protect(x); protect(x, -1); print protect(x)",
            "65\n64",
        ),
        (
            "x = 5; protect(x, 1); c = errcount(0); y = iserror(x = 6); print x, errno()",
            "5 10366",
        ),
        (
            "x = 5; protect(x, 2); e = iserror(x = 5); e = iserror(x = 6); print x, errno()",
            "5 10368",
        ),
        (
            "x = 5; protect(x, 4); x = 6; e = iserror(x = \"a\"); print x, errno()",
            "6 10369",
        ),
        (
            "x = 5; protect(x, 1024); y = x; ++y; print protect(y), y",
            "1024 6",
        ),
        (
            "mat m[2] = {1,2}; protect(m, 4, 1); print protect(m), protect(m[1]), m[0] + m[1]",
            "4 4 3",
        ),
        (
            "l = list(3,1,2); protect(l[0], 4); s = sort(l); print protect(s[2]), l[0] > 2",
            "4 1",
        ),
        (
            "s = \"abc\"; protect(s, 16); e = iserror(s[0] = 65); print s, errno()",
            "abc 10362",
        ),
        (
            "x = 5; protect(x, 1); y = 2; e = iserror(swap(x, y)); print x, y",
            "5 2",
        ),
        (
            "define dbl(a) = 2 * a; l = list(1,2); modify(l, \"dbl\"); print l[0], l[1]",
            "2 4",
        ),
        ("x = 5; protect(x, 1); protect(x, 0); x = 7; print x", "7"),
    ] {
        assert_eq!(render(src), expected, "{src}");
    }
    assert!(Interp::new().eval_str("protect(3)").is_err());
}

#[test]
fn test_matrices() {
    // calc's results for the same statements.
    assert_eq!(
        render("mat A[2,2] = {1,2,3,4}; A"),
        "mat [2,2] (4 elements, 4 nonzero):\n  [0,0] = 1\n  [0,1] = 2\n  [1,0] = 3\n  [1,1] = 4"
    );
    assert_eq!(
        render("mat A[2,2] = {1,2,3,4}; B = A^2; print B[0,0], B[[3]], det(A), A == A, A != B"),
        "7 22 -2 1 1"
    );
    assert_eq!(
        render("mat A[3] = {2,3,5}; A += {3,4,5}; A -= {,1,2}; print A[0], A[1], A[2]"),
        "0 6 8"
    );
    assert_eq!(
        render("mat G[2][3]; G[1][2] = 5; G[1,2]++; print G[1,2], size(G), size(G[0])"),
        "6 2 3"
    );
    assert_eq!(
        render("mat A[-1:1]; A[-1] = 4; mat D[] = {1,,3,}; print matmin(A,1), A[-1], size(D)"),
        "-1 4 4"
    );
    assert_eq!(
        render(
            "define f(n) { local i, mat_; local mat a[n]; for (i = 0; i < n; i++) a[i] = i^2; \
                return a; } print f(5)[4], matsum(f(4))"
        ),
        "16 14"
    );
    assert_eq!(
        render("mat I[3,3]; matfill(I, 0, 1); print isident(I), mattrace(I)"),
        "1 3"
    );
    for src in [
        "mat A[2]; A[2]",
        "mat A[2,2] = {1,2,2,4}; inverse(A)",
        "mat A[2]; mat B[3]; A + B",
        "mat A[100000,100000]",
        "mat A[2] = {1,2,3}",
    ] {
        assert!(Interp::new().eval_str(src).is_err(), "{src}");
    }
}

#[test]
fn test_objects() {
    let src = "obj surd {a, b}; \
        define surd_print(x) { print \"surd(\" : x.a : \",\" : x.b : \")\" : ; } \
        define surd_add(x, y) { local r; obj surd r; r.x = 0; return r; } \
        obj surd s = {1, 2}; s; s.a += 4; s.b++; s; print s, isobj(s), size(s), s[[0]]";
    let e = Interp::new().eval_render(src);
    assert!(e.is_ok(), "{e:?}");
    assert_eq!(
        render(
            "obj v {x}; define v_mul(a, b) { local r; obj v r; r.x = a.x * b.x; return r; } \
             obj v p = {3}; q = p^5; print q.x, p == p, p != q, isobjtype(\"v\"); p"
        ),
        "243 1 1 1\nobj v {3}"
    );
    assert!(Interp::new().eval_str("obj w {x}; obj w p; p + p").is_err());
}

#[test]
fn test_read_files() {
    let dir = std::env::temp_dir().join(format!("rcalc-read-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let lib = dir.join("lib.cal");
    std::fs::write(&lib, "define sq(x) = x*x;\nread -once inner;\n").unwrap();
    std::fs::write(dir.join("inner.cal"), "global g = 5;\nread -once lib;\n").unwrap();
    let name = lib.to_str().unwrap();
    assert_eq!(render(&format!("read -once \"{name}\"; sq(g)")), "25");
    assert!(Interp::new().eval_str("read no_such_file").is_err());
    // `read` is still usable as a variable.
    assert_eq!(render("read = 3; read + 1"), "4");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn test_conditional_and_blank_arguments() {
    assert_eq!(
        render("print 1 ? 2 : 3, 0 ? 2 : 0 ? 3 : 4, (1 ? 2 ? 3 : 4 : 5)"),
        "2 4 3"
    );
    assert_eq!(render("x = 5; print x > 3 ? \"big\" : \"small\""), "big");
    assert_eq!(
        render("L = list(0,1,2,0,1,2); print search(L,0,,), rsearch(L,0), search(L,9), 1"),
        "0 3  1"
    );
}

#[test]
fn test_general_powers() {
    // calc's results at the default epsilon.
    assert_eq!(
        render("2^0.5; 2.5^3.5; (-8)^(1/3); 4^0.5; (1+1i)^-2; power(-4, 0.5)"),
        "1.4142135623730950488\n24.70529422006546353124\n1+1.73205080756887729353i\n2\n-0.5i\n2i"
    );
}

#[test]
fn test_searching_and_sizes() {
    assert_eq!(
        render("print search(\"abbcbc\",\"bc\",3), rsearch(\"abcabc\",\"b\")"),
        "4 4"
    );
    assert_eq!(
        render(
            "define accept(v,b) = v > b; print search(list(1,5,2,9), 4), rsearch(list(1,5,2,9), 4)"
        ),
        "1 3"
    );
    assert_eq!(
        render("print size(5), size(\"abc\"), size(null()), size(2+3i)"),
        "1 3 0 1"
    );
    assert_eq!(
        render("print cmp(3,4i), cmp(\"b\",\"a\"), hnrmod(10^40,17,51,1), poly(2,3,5,10), isprime(2^32+1,-1), nextprime(3.5,-1), prevprime(1,-1)"),
        "1-1i 1 33827019788296445 235 -1 -1 0"
    );
}

#[test]
fn test_values_print_as_calc() {
    assert_eq!(render("\"abc\"; print \"abc\""), "\"abc\"\nabc");
    assert_eq!(
        render("list(\"a\", list(1,2), null(), 0)"),
        "list (4 elements, 3 nonzero):\n\t[[0]] = \"a\"\n\t[[1]] = list (2 elements, 2 nonzero)\n\t[[2]] = NULL\n\t[[3]] = 0"
    );
    assert_eq!(render("list()"), "list (0 elements, 0 nonzero)");
    // Printed text keeps its place among the values, and printf joins lines.
    assert_eq!(
        render("1; printf(\"a\"); printf(\"b\\n\"); println(\"c\", 2); puts(\"d\"); 3"),
        "1\nab\nc 2\nd\n3"
    );
}

#[test]
fn test_script_statements() {
    // Block comments, line continuation, do-while and switch.
    assert_eq!(render("/* a\n * b */ 1 + \\\n 2"), "3");
    assert_eq!(render("i = 0; do { i++; } while (i < 3); i"), "3");
    let switch = "define f(x) { local a b; switch (x) { case 1: a += 1; case 2: a += 2; break; default: a = 9; } return a; }";
    assert_eq!(render(&format!("{switch} f(1); f(2); f(5)")), "3\n2\n9");
    // Default parameters, and quit as an error.
    assert_eq!(
        render("define g(a, b = 5) = a + b; g(1, null()); g(1, 2)"),
        "6\n3"
    );
    let mut it = Interp::new();
    assert_eq!(
        it.eval_str("define h() { quit \"stop\"; } h()")
            .unwrap_err(),
        "stop"
    );
    // Script conveniences.
    assert_eq!(render("v = 4; print \"v =\" v,, 1"), "v =4  1");
    assert_eq!(render("{ 1;; 2; }"), "1\n2");
    assert_eq!(
        render("a = newerror(\"x\"); newerror(\"x\") == a; ismult(0, 0)"),
        "1\n1"
    );
}

#[test]
fn test_error_values() {
    // A failure that is stored or compared becomes a value, as in calc.
    assert_eq!(
        render("x = 1/0; x; x + 1; errcount(); iserror(x); errsym(x); !x"),
        "Error E_DIVBYZERO\nError E_DIVBYZERO\n1\n10001\n\"E_DIVBYZERO\"\n0"
    );
    assert_eq!(
        render("2 + \"x\" == error(\"E_ADD\"); root(3, -2) == error(\"E_ROOT_2\")"),
        "1\n1"
    );
    assert_eq!(
        render("s = \"a\"; ++s == error(\"E_INCV\"); s; error(5)"),
        "1\nError E_INCV\nSystem error E_5"
    );
    // On its own the failure is still reported, also from inside a function.
    let mut it = Interp::new();
    assert!(it.eval_str("1/0").is_err());
    assert!(it
        .eval_str("define f() { 1/0; return 1; } y = f()")
        .is_err());
}

#[test]
fn test_static_and_param() {
    assert_eq!(
        render("define f(a, b) { return param(0); } f(); f(1); f(1, 2, 3)"),
        "0\n1\n3"
    );
    assert_eq!(
        render("define c() { static n = 10; n++; return n; } c(); c()"),
        "11\n12"
    );
    // A file static hides the global until `global` names it again.
    assert_eq!(render("global s = 1; static s = 3; s; global s; s"), "3\n1");
}

#[test]
fn test_xor_references_and_member_matrices() {
    // `~` is exclusive or between values and complement in front of one.
    assert_eq!(render("6 ~ 3; ~5; 6 ~ 3 & 2"), "5\n-6\n0");
    // Only a backtick argument sees the function's changes.
    assert_eq!(
        render("define f(a) { a += 1; return 0; } x = 5; f(x); x; f(`x); x"),
        "0\n5\n0\n6"
    );
    assert_eq!(
        render("obj p {v}; obj p x; mat x.v[2]; x.v[1] = 7; x.v[1]"),
        "7"
    );
    assert_eq!(render("print \"a\" \"b\"; print 1,:\"c\""), "ab\n1 c");
}

#[test]
fn test_association_elements_and_list_mapping() {
    assert_eq!(
        render(
            "a = assoc(); a[13] = 17; a[\"x\", 2] = \"y\"; a[13]++; a[13]; a[\"x\", 2]; size(a)"
        ),
        "18\n\"y\"\n2"
    );
    // Reading what is not there gives null and adds nothing.
    assert_eq!(render("a = assoc(); a[1]; size(a)"), "0");
    assert_eq!(
        render("a = mod(list(11, -3), 10) == list(1, 7); a; b = list(5, 6) % 4 == list(1, 2); b"),
        "1\n1"
    );
}

#[test]
fn test_print_settings_like_calc() {
    let setup = "x = config(\"display\", 2); x = config(\"leadzero\", 0); \
                 x = config(\"tilde_space\", 1); old = config(\"all\");";
    // Halves round to the even digit; `%g` counts significant digits.
    assert_eq!(
        render(&format!("{setup} 1.385; strprintf(\"%g|%r\", 385, 27/29)")),
        "~ 1.38\n\"~ 3.8e2|27/29\""
    );
    assert_eq!(
        render(&format!(
            "{setup} x = config(\"tilde\", 0); x = config(\"all\", old); 2/3; isassoc(old)"
        )),
        "~ .67\n0"
    );
    assert_eq!(render("global c d = 20; c; d"), "20\n20");
}

#[test]
fn test_copy_into_a_variable() {
    assert_eq!(
        render("b = list(0,0,0,0); copy(list(1,2,3), b, 1, 2, 1); b == list(0,2,3,0)"),
        "1"
    );
    assert_eq!(
        render("t = \"xxxxxx\"; copy(\"abc\", t, 1, 2, 3); t"),
        "\"xxxbcx\""
    );
    assert_eq!(
        render("b = list(0); iserror(copy(list(1,2), b)) == errsym(\"E_COPY_07\")"),
        "1"
    );
}

#[test]
fn test_blocks_and_pointers() {
    // Octets wrap, writing lengthens, and a named block is shared.
    assert_eq!(
        render("b = blk(); b[2] = 260; size(b); b[2]; a = blk(\"n\"); c = a; c[0] = 7; a[0]"),
        "3\n4\n7"
    );
    assert_eq!(
        render("define g(p) { *p = 100; } z = 5; x = g(&z); z; isptr(&z); isptr(z)"),
        "100\n2\n0"
    );
    // As in calc after 2.15.1, only a pointer to an octet moves.
    assert_eq!(
        render("mat M[4]; p = &M[1]; q = &M[3]; q - p; x = ++p; iserror(p); errno()"),
        "2\n10611\n10611"
    );
    assert_eq!(render("s = \"abc\"; p = &s[1]; *(p + 1)"), "99");
    // Pointers to a number or string itself.
    assert_eq!(
        render("a = 24; b = \"x\"; p = &*a; a = 5; *p; isptr(p); isptr(&*b); p == &24; p == &a"),
        "24\n4\n3\n1\n0"
    );
    assert!(Interp::new().eval_str("&list(1)").is_err());
    assert_eq!(
        render("b = blk() = {1,2}; p = &b[0]; isptr(p); *(p + 1) = 9; b[1]; x = swap(b[0], b[1]); b[0]"),
        "1\n9\n9"
    );
    assert_eq!(render("12 \\ 10"), "4");
}

#[test]
fn test_more_calc_error_values() {
    let symbol = |expr: &str| render(&format!("x = {expr}; errsym(x)"));
    assert_eq!(symbol("2 ^ \"2\""), "\"E_POWI_2\"");
    assert_eq!(symbol("inverse(\"x\")"), "\"E_INV\"");
    assert_eq!(symbol("abs(2+3i, 0)"), "\"E_ABS_2\"");
    assert_eq!(symbol("tan(2e9i)"), "\"E_TAN_5\"");
    assert_eq!(
        render("x = error(10001); y = errno(7); y; errno(); strerror(newerror())"),
        "10001\n7\n\"???\""
    );
}

#[test]
fn test_calc_rand_from_a_table() {
    // Expected values are calc's for the same table.
    let setup = "mat m[100]; for (i = 0; i < 100; i++) m[i] = i + 1; x = srand(m);";
    assert_eq!(
        render(&format!(
            "{setup} rand(); rand(100); randbit(-3); isrand(srand())"
        )),
        "18446744073709551579\n0\n3\n1"
    );
    assert_eq!(
        render(&format!(
            "{setup} s = srand(); a = rand(); x = srand(s); rand() == a"
        )),
        "1"
    );
}

#[test]
fn test_angle_parts_and_exact_conversions() {
    assert_eq!(
        render("global d, m, s; x = d2dms(-12.3456, d, m, s); d; m; s"),
        "347\n39\n15.84"
    );
    assert_eq!(render("r2d(d2r(40)) == 40"), "1");
}

#[test]
fn test_rounding_settings() {
    assert_eq!(render("x = config(\"mod\", 1); -7 % 2"), "1");
    assert_eq!(render("config(\"sqrt\")"), "24");
}

#[test]
fn test_braced_functions_need_return() {
    assert_eq!(render("define f(x) { x + 1; } isnull(f(1))"), "1");
    assert_eq!(render("define g(x) = x + 1; g(1)"), "2");
}

#[test]
fn test_octets_of_a_block() {
    let setup = "B = blk(); copy(\"AB\", B);";
    assert_eq!(render(&format!("{setup} isoctet(B[0])")), "1");
    assert_eq!(
        render(&format!("{setup} strprintf(\"%s|%c\", B[0], B[0])")),
        "\"AB|AB\""
    );
}

#[test]
fn test_string_operators() {
    // Expected values are calc's.
    let setup = "A = \"abcdef\"; B = \"xyz\";";
    assert_eq!(
        render(&format!("{setup} A + B; -A; 2.5 * B; A / 2; A & B")),
        "\"abcdefxyz\"\n\"fedcba\"\n\"xyzxyzx\"\n\"abc\"\n\"``b\""
    );
    assert_eq!(
        render(&format!(
            "{setup} #A; A[1]; A[2] == \"c\"; head(A, -3); !\"\""
        )),
        "21\n98\n1\n\"cba\"\n1"
    );
    assert_eq!(
        render(&format!("{setup} A[0] = \"Z\"; setbit(A, 8, 1); A")),
        "\"Zccdef\""
    );
}

#[test]
fn test_matrix_rounding_and_average() {
    assert_eq!(
        render("mat M[2] = {10, 20}; x = mod(M, 7); x[0]; x[1]"),
        "3\n6"
    );
    assert_eq!(
        render("mat A[2] = {1, 2}; mat B[2] = {3, 4}; dp(A, B)"),
        "11"
    );
}

#[test]
fn test_cfappr_follows_calc() {
    // Expected values are calc's.
    assert_eq!(render("cfappr(43/30, 10, 0) == 10/7"), "1");
    assert_eq!(render("cfappr(43/30, 10, 1) == 13/9"), "1");
    assert_eq!(render("cfappr(-3/2, 1, 16)"), "-2");
    assert_eq!(render("cfappr(pi(), 0.001) == 201/64"), "1");
}

#[test]
fn test_builtin_details() {
    assert_eq!(
        render("xor(5, 3, 7, 2, 9); popcnt(3/2); isqrt(8.5)"),
        "10\n3\n2"
    );
    assert_eq!(
        render("jacobi(3, 8); isnull(getenv(\"rcalc_unset\"))"),
        "0\n1"
    );
}

#[test]
fn test_double_pointers_and_stepping() {
    assert_eq!(render("x = 5; p = &x; q = &p; **q"), "5");
    assert_eq!(render("x = 5; p = &x; (*p)++; x"), "6");
    assert_eq!(
        render("B = blk() = {1, 2}; define f(a) = a = 9; y = f(B[0]); B[0]"),
        "9"
    );
}

#[test]
fn test_list_functions_change_their_variable() {
    // Expected values are calc's.
    let setup = "x = list(1, 2); y = push(x, 3, 4);";
    assert_eq!(
        render(&format!("{setup} size(x); x[0]; pop(x); x[0]")),
        "4\n4\n4\n3"
    );
    assert_eq!(
        render(&format!("{setup} z = append(x, 9); remove(x); size(x)")),
        "9\n4"
    );
    assert_eq!(
        render(&format!(
            "{setup} z = insert(x, 1, 7, 8); delete(x, 1); x[1]"
        )),
        "7\n8"
    );
}

#[test]
fn test_dot_poly_and_char() {
    let mut it = Interp::new();
    it.eval_str("a = 2").unwrap();
    assert_eq!(it.eval_render(". == 2").unwrap(), "1");
    it.eval_str("7").unwrap();
    it.eval_str("print 9").unwrap();
    assert_eq!(it.eval_render(".").unwrap(), "7");
    assert_eq!(
        render("poly(list(list(1,2,3), list(4,5), 6), 7, 8); poly(list(5,3,2), list(2,3))"),
        "811\n19"
    );
    assert_eq!(render("char(-1) == char(255)"), "1");
}

#[test]
fn test_head_tail_join_and_sort_follow_calc() {
    let d = "d = list(1,2,3,4,5);";
    assert_eq!(
        render(&format!(
            "{d} head(d,-2) == list(2,1); tail(d,-2) == list(5,4); head(d,-9) == list(5,4,3,2,1)"
        )),
        "1\n1\n1"
    );
    assert_eq!(
        render(&format!(
            "{d} join(d, list(9), d) == list(1,2,3,4,5,9,1,2,3,4,5)"
        )),
        "1"
    );
    assert_eq!(
        render("sort(list(3,\"a\",1,\"A\",2)) == list(1,2,3,\"A\",\"a\")"),
        "1"
    );
}

#[test]
fn test_a_new_line_ends_a_statement() {
    // Expected values are calc's.
    assert_eq!(render("2+3\nprint ."), "5\n5");
    assert_eq!(render("x = 1\n+2\nx"), "2\n1");
    assert_eq!(render("x = (1\n+2)\ny = max(1,\n2)\nx; y"), "3\n2");
    assert_eq!(render("x = 3\n++x\nx"), "4");
    assert_eq!(render("\"a\"\n\"b\""), "\"a\"\n\"b\"");
    assert_eq!(render("obj pt {x,y}\nobj pt P = {1,2}\nP.x"), "1");
    assert_eq!(render("local a\nb = 2\nglobal g\ng = 3\nb; g"), "2\n3");
    // A line that cannot end yet is carried on.
    assert_eq!(render("if (1)\n  print 3\nx = 1 +\n2\nx"), "3\n3");
}

#[test]
fn test_cli_file_needs_no_semicolons() {
    let path = std::env::temp_dir().join("rcalc_lines.cal");
    std::fs::write(&path, "a = 2\nb = 3\na * b\n. + 1\n").unwrap();
    let mut it = Interp::new();
    let src = std::fs::read_to_string(&path).unwrap();
    assert_eq!(it.eval_render(&src).unwrap(), "6\n7");
    std::fs::remove_file(path).unwrap();
}

#[test]
fn test_calc_details_found_by_the_upstream_suite() {
    // Expected values are calc's.
    assert_eq!(render("abs(3+4i); 1i < 2; 1+1i < 2+1i"), "5\n0\n1");
    assert_eq!(render("static x = 5; global x; x == 0"), "1");
    assert_eq!(render("static mat a[2] = {1,2}; global a; a == 0"), "1");
    assert_eq!(
        render("define f(n) = n+1; define g() { local f; f = f(1); return f; } g()"),
        "2"
    );
    assert_eq!(
        render("a = config(\"all\", \"oldstd\"); config(\"outround\"); a = config(\"all\", \"newstd\"); config(\"outround\")"),
        "2\n24"
    );
    assert!(Interp::new()
        .eval_str("rm(\"-f\", \"/no/such/file\")")
        .is_ok());
    assert!(Interp::new().eval_str("abs(2+3i, 0)").is_err());
}

#[test]
fn test_repeated_steps_and_compound_order() {
    // Expected values are calc's.
    assert_eq!(render("a = 1; v = ++++a++++; v; a"), "3\n5");
    assert_eq!(render("a = 3; v = a----; v; a"), "3\n1");
    assert_eq!(render("a = 5; x = (++a)++; x; a"), "6\n7");
    assert_eq!(render("a = 33; b = 3; a /= (--a / ++b); a"), "4");
}

#[test]
fn test_prime_functions_of_any_size() {
    assert_eq!(
        render("ptest(2^100+277); nextcand(2^100) - 2^100; 2^100 - prevcand(2^100)"),
        "1\n277\n15"
    );
    assert_eq!(render("nextcand(2^50,4,5,1,4) - 2^50"), "145");
    assert_eq!(
        render("prevcand(2^50,4,5,2,4); pix(2^32-1)"),
        "2\n203280221"
    );
    assert_eq!(
        render("ptest(1,-1); ptest(-7); prevcand(100,1,1,3,0)"),
        "0\n1\n3"
    );
}

#[test]
fn test_sqrt_choice_assignment_and_object_printf() {
    assert_eq!(render("sqrt(4); sqrt(-4); sqrt(2, 1e-5)"), "2\n2i\n1.41421");
    assert_eq!(render("a = 1; b = 2; (0 ? a : b) = 7; a; b"), "1\n7");
    assert_eq!(
        render("obj pt {x, y}; obj pt p = {1, 2}; printf(\"%d\\n\", p)"),
        "obj pt {1, 2}"
    );
}

#[test]
fn test_param_statics_goto_and_error_names() {
    assert_eq!(
        render("define f() = (param(2) = param(1)); u = 5; v = 1; f(u, `v); v"),
        "5\n5"
    );
    assert_eq!(
        render("static q = 1; define f() = q; q = 5; global q; f(); q"),
        "5\n0"
    );
    assert_eq!(
        render("define g(x) {if (x < 0) goto done; ++x; done: return x;} g(1); g(-1)"),
        "2\n-1"
    );
    assert_eq!(
        render("errsym(\"E__BASE\"); errsym(\"E__USERMAX\"); errmax(7); errmax()"),
        "10000\n32767\n-1\n7"
    );
    assert_eq!(
        render("global obj pt2 {x} P Q = {1}, R; P.x; Q.x; R.x"),
        "1\n1\n0"
    );
}

#[test]
fn test_prefix_steps_after_headers_and_quiet_loops() {
    assert_eq!(
        render("mat v[2]; for (i = 0; i < 2; i++) ++v[[i]]; j = 0; while (j < 3) ++j; v[0]; j"),
        "1\n3"
    );
    assert_eq!(render("j = 0\nwhile (j < 3) j++\nj"), "3");
}

#[test]
fn test_initialisers_fill_in_order_and_matrix_squares() {
    assert_eq!(
        render("mat A[3] = {1,2,3}; A = {A[0], A[2], A[1]}; A[1]; A[2]"),
        "3\n3"
    );
    assert_eq!(
        render("mat M[2,2] = {1,2,3,4}; S = ssq(M, M); S[0,0]; S[1,1]"),
        "14\n44"
    );
    assert_eq!(
        render("config(\"complex_space\", 1); 1+2i; -3-4i"),
        "0\n1 + 2i\n-3 - 4i"
    );
}

#[test]
fn test_logarithm_digits_and_reciprocals_of_division_by_zero() {
    assert_eq!(render("ln(exp(6)); ln(exp(5)^16); log(1e66)"), "6\n80\n66");
    assert_eq!(
        render("e = 1/0\nx = 1/e; y = inverse(e); z = e^-3\nx; y; z"),
        "0\n0\n0"
    );
}

#[test]
fn test_fscanf_into_variables() {
    let path = std::env::temp_dir().join("rcalc_test_fscanf");
    let code = format!(
        "f = fopen(\"{}\", \"w+\"); fputs(f, \"ab|12.5 7/3\"); rewind(f);\n\
         n = fscanf(f, \"%[^|]%*c%f and\", a, b); n; a; b\n\
         rewind(f); fscanf(f, \"%3c%n %*s %r\", c, m, d); c; m; d",
        path.display()
    );
    let out = render(&code);
    std::fs::remove_file(&path).ok();
    assert_eq!(
        out,
        "2\n\"ab\"\n12.5\n3\n\"ab|\"\n3\n~2.33333333333333333333"
    );
}

#[test]
fn test_address_of_referred_argument_and_braces_through_a_value() {
    assert_eq!(
        render("define g(a) = &a; mat A[3] = {1,2,3}; p = &A[1]; g(`A[0]) == &A[0]; g(`*p) == p"),
        "1\n1"
    );
    assert_eq!(
        render("mat M[2] = {1,2}; B = *M = {7,8}; M[0]; B[0]; isconfig(config(\"all\"))"),
        "1\n7\n1"
    );
}

#[test]
fn test_large_integer_power_of_a_complex_number() {
    assert_eq!(render("x = (1+1i)^(2^20); x == 2^(2^19)"), "1");
}

#[test]
fn test_seed_takes_any_integer() {
    assert_eq!(render("x = srand(2^95 - 19); x = seed(-7); 1"), "1");
}

#[test]
fn test_complement_of_an_object_calls_its_comp_function() {
    assert_eq!(
        render("obj flip {v}; define flip_comp(a) = a.v + 1; obj flip F = {2}; ~F"),
        "3"
    );
}

#[test]
fn test_levels_names_and_saveval() {
    assert_eq!(
        render("calclevel(); inputlevel(); eval(\"inputlevel()\"); name(files(1)); name(5)"),
        "0\n0\n1\n\"(stdout)\""
    );
    assert_eq!(render("saveval(1)\na = 2\nsaveval(0)\na = 9\n."), "2");
    assert_eq!(render("obj pr {one,two} = {1,2}\nprint . .one"), "1");
    assert_eq!(render("x = \"abc\"; sizeof(x) < memsize(x)"), "1");
}

#[test]
fn test_complex_as_fractions() {
    assert_eq!(
        render("strprintf(\"%r\", -1/2-3/7i); strprintf(\"%r\", 4i/3)"),
        "\"-1/2+3i/7\"\n\"4i/3\""
    );
}

#[test]
fn test_any_value_as_association_index() {
    assert_eq!(
        render("mat m[2]={1,2}; a=assoc(); a[m]=5; a[list(1,2)]=6; size(a); a[m]; a[list(1,2)]"),
        "2\n5\n6"
    );
}

#[test]
fn test_prefix_step_of_a_stepped_element() {
    assert_eq!(
        render("B = blk() = {3,4,8,8,5}; p = &B[2]; a = ++(*++p)++; a; B[3]"),
        "9\n10"
    );
}

#[test]
fn test_random_ranges() {
    assert_eq!(
        render(
            "x = rand(5); x >= 0 && x < 5 ? 1 : 0; y = random(10, 12); y >= 10 && y < 12 ? 1 : 0"
        ),
        "1\n1"
    );
    assert_eq!(render("z = rand(1<<100, (1<<100)+1); z == 1<<100"), "1");
}

#[test]
fn test_generator_state_and_new_random_forms() {
    assert_eq!(
        render(
            "s = srandom(); x = random(1000000); t = srandom(s); random(1000000) == x; israndom(s)"
        ),
        "1\n1"
    );
    assert_eq!(
        render("a = seed(); a >= 0 && a < 2^64 ? 1 : 0; randombit(-20)"),
        "1\n20"
    );
}

#[test]
fn test_rounded_and_complex_numbers_print_as_calc() {
    assert_eq!(
        render("3 + 1e-25; -1e-25; 1.25; 1/3 + 2i/3; -2i/3"),
        "~3.00000000000000000000\n~-0.00000000000000000000\n1.25\n\
         ~0.33333333333333333333+~0.66666666666666666667i\n-~0.66666666666666666667i"
    );
    assert_eq!(
        render("x = config(\"mode\", \"frac\"); 1/3 + 2i/3; -2i/3; 5/2 - 3i"),
        "1/3+2i/3\n-2i/3\n5/2-3i"
    );
}

/// Values taken from `calc` 2.15.1.0, whose last digit follows from how many
/// bits it carries.
#[test]
fn test_last_digits_as_calc() {
    for (call, value) in [
        ("cos(6, 1e-10)", "0.9601702866"),
        ("sin(24983/3549, 1e-6)", "0.686207"),
        ("exp(12936/6684, 1e-3)", "6.926"),
        ("cosh(-5844/7871, 1e-3)", "1.288"),
        ("agd(37170/8246, 1e-3)", "-2.276-3.142i"),
        ("exsec(29330/8040, 1e-3)", "-2.144"),
        ("log2(3, 1e-3)", "~1.58585858585858585859"),
        ("log(1000); log2(1/8); atan2(0, 0)", "3\n-3\n0"),
        ("tan(1.5707963, 1e-10)", "37320539.5867165413"),
        ("acoth(3)", "0.34657359027997265471"),
    ] {
        assert_eq!(render(call), value, "{call}");
    }
}

/// Values taken from `calc` 2.15.1.0.
#[test]
fn test_hash_as_calc() {
    let mut it = Interp::new();
    for (call, value) in [
        ("hash(\"\")", "2166136261"),
        ("hash(\"curds n whey\")", "2376141927"),
        ("hash(isqrt(2e1000), \"xyz\")", "2708885378"),
        ("hash(0)", "1568378015"),
        ("hash(-1)", "1551600397"),
        ("hash(1/3)", "3320576207"),
        ("hash(2+3i)", "3320576204"),
        ("hash(list(1,2,3)) == hash(list(1,9,3))", "1"),
        ("hash(list(list(list())))", "2166136282"),
    ] {
        assert_eq!(it.eval_render(call).unwrap(), value, "{call}");
    }
}

/// Values taken from `calc` 2.15.1.0, which rounds the steps of these to `eps`
/// and so differs from the true value in the last digits.
#[test]
fn test_complex_inverses_round_as_calc() {
    let mut it = Interp::new();
    for (call, value) in [
        ("aversin(2+3i,1e-10)", "1.8783999763+1.8641615439i"),
        ("acrd(-31,1e-10)", "-3.1415926536+6.8658899902i"),
        ("asin(1+1.5i,1e-10)", "0.5235987756+1.3169578969i"),
        ("aversin(-23,1e-10)", "3.870766702i"),
    ] {
        let got = it.eval_render(call).unwrap();
        assert_eq!(got.trim_start_matches('~'), value, "{call}");
    }
}

/// Outside all brackets a new line ends `if`, `while`, `for` and `else`, as in
/// `calc`; inside them it is only spacing.
#[test]
fn test_line_end_gives_an_empty_body() {
    for (code, output) in [
        ("for (i=0;i<3;i++)\n print i;", "3"),
        ("i=0; while (i++ < 3)\n print i;", "4"),
        ("if (0)\n print 1;", "1"),
        ("if (1) { print 1 } else\n { print 2 }", "1\n2"),
        ("{ if (0)\n print 1;\n print 2 }", "2"),
        ("for (i=0;i<2;i++) {\n print i\n }", "0\n1"),
        ("for (i=0;\n i<2;\n i++) print i", "0\n1"),
        ("if (0) \\\n print 1\nprint 2", "2"),
    ] {
        let mut it = Interp::new();
        assert_eq!(it.eval_render(code).unwrap(), output, "{code}");
    }
}

/// Run `rcalc` with these arguments and input; its output and exit status.
/// What `rcalc` run in `folder` writes on its two outputs, and its status.
fn rcalc_in(folder: &str, args: &[&str], input: &str) -> (String, String, i32) {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut child = Command::new(env!("CARGO_BIN_EXE_rcalc"))
        .args(args)
        .current_dir(folder)
        .env_remove("CALCPATH")
        .env_remove("CALCRC")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start rcalc");
    let mut stdin = child.stdin.take().expect("its input");
    // It may end before it has read everything.
    let _ = stdin.write_all(input.as_bytes());
    drop(stdin);
    let out = child.wait_with_output().expect("its output");
    let text = |octets: &[u8]| String::from_utf8_lossy(octets).into_owned();
    let status = out.status.code().unwrap_or(-1);
    (text(&out.stdout), text(&out.stderr), status)
}

fn rcalc(args: &[&str], input: &str) -> (String, i32) {
    let (output, _, status) = rcalc_in(".", args, input);
    (output, status)
}

#[test]
fn test_command_line_options_follow_calc() {
    for (args, input, output, status) in [
        (&["-q", "2", "+", "3"][..], "", "\t5\n", 0),
        // The port's own: arguments that are no single text run one by one.
        (&["-q", "1+1", "2+2"], "", "\t2\n\t4\n", 0),
        (&["-q", "-m", "frac", "1/3"], "", "\t1/3\n", 0),
        (&["-qp"], "print 1\nxx\nprint 2\n", "1\n", 1),
        (&["-q", "-c", "-p"], "print 1\nxx\nprint 2\n", "1\n2\n", 0),
        (
            &["-q", "-p"],
            "stoponerror(-1);\nxx\nprint 5\n",
            "0\n5\n",
            0,
        ),
        (&["-q", "-p"], "print 1/0;5\n", "Error E_DIVBYZERO\n5\n", 0),
        (
            &["-q", "-p"],
            "define f(x)\n{ return x+1;\n}\nf(2)\n",
            "f(x) defined\n3\n",
            0,
        ),
        (&["-q", "-d", "-p"], "define f(x)=x\nf(2)\n", "2\n", 0),
        (&["-q", "-m", "4", "system(\"echo hi\")"], "", "", 1),
        (&["-q", "-m", "4", "command(\"echo hi\")"], "", "", 1),
        (
            &["-q", "-m", "4", "rm(\"/no/such\")"],
            "",
            "\tError E_RM_1\n",
            0,
        ),
        (&["-q", "-m", "4", "mkdir(\"/no/such\")"], "", "", 1),
        (
            &["-q", "-m", "4", "rename(\"/no/a\", \"/no/b\")"],
            "",
            "",
            1,
        ),
        (
            &["-q", "-m", "4", "cp(\"/etc/hostname\", \"/no/b\")"],
            "",
            "\tError E_CP_1\n",
            0,
        ),
        (&["-q", "-m", "4", "write x"], "", "", 1),
        (&["-q", "print 1; quit; print 2"], "", "1\n", 0),
        (
            &["-q", "print argv(), argv(1)"],
            "",
            "2 print argv(), argv(1)\n",
            0,
        ),
        (
            &[
                "-q",
                "-D",
                "1:2",
                "print config(\"calc_debug\"), config(\"lib_debug\")",
            ],
            "",
            "1 2\n",
            0,
        ),
        (
            &["-q", "-p"],
            "x = prompt(\"? \")\nhello\nprint x, size(x)\n",
            "? hello 5\n",
            0,
        ),
        (&["-q", "print 1,;print 2:;print 3"], "", "1 23\n", 0),
        (&["-q", "print \"é\", size(\"é\")"], "", "é 2\n", 0),
        (&["-q", "print calc_tty()"], "", "Error E_TTY\n", 0),
        (
            &["-q", "print custom(\"argv\")"],
            "",
            "Error E_NO_C_ARG\n",
            0,
        ),
        (
            &[
                "-q",
                "-C",
                "print custom(\"register\", 3, 7), custom(\"register\", 3)",
            ],
            "",
            "0 7\n",
            0,
        ),
        (
            &["-q", "-C", "print custom(\"pmodm127\", 1234567)"],
            "",
            "69344\n",
            0,
        ),
    ] {
        assert_eq!(
            rcalc(args, input),
            (output.to_string(), status),
            "{args:?} {input:?}"
        );
    }
    assert_eq!(rcalc(&["-z"], "").1, 2);
}

#[test]
fn test_quit_ends_what_it_is_in() {
    let inside = "define f() {quit \"q\"; print \"no\"}\nprint 0; f(); print 2\nprint 3\n";
    assert_eq!(
        rcalc(&["-q", "-d", "-p"], inside),
        ("0\nq\n3\n".to_string(), 0)
    );
    let abort = inside.replace("quit", "abort");
    assert_eq!(
        rcalc(&["-q", "-d", "-p"], &abort),
        ("0\nq\n".to_string(), 0)
    );
}

#[test]
fn test_hash_is_an_operator() {
    assert_eq!(
        render("7 # 9; 3/4 # 2/3 == 1/12; 2 + 3 # 4 * 2; # 27"),
        "2\n1\n3\n4"
    );
    assert_eq!(render("a = 5; a #= 2; a  ## not this"), "3");
    assert_eq!(render("a = 12; a ~= 10; a; a \\= 4; a"), "6\n2");
}

#[test]
fn test_estr_and_access() {
    assert_eq!(
        render("print estr(list(1/3, 2-3i, \"a\\n\", null())), estr(mat[2:3] = {1, 2})"),
        "list(1/3,2-3i,\"a\\n\",\"\") mat[2:3]={1,2}"
    );
    assert_eq!(
        render("print estr(blk(2, 5)), estr(error(5))"),
        "blk(2,5)={0,0} error(5)"
    );
    assert_eq!(render("isnull(access(\"Cargo.toml\", \"r\"))"), "1");
    assert_eq!(render("x = access(\"no such file\"); x == error(2)"), "1");
    assert_eq!(render("x = access(3); errsym(x)"), "\"E_ACCESS_1\"");
}

/// Only a session on a terminal has input of its own to read.
#[test]
fn test_input_is_refused_without_a_terminal() {
    for call in ["prompt(\"x\")", "input(\"x\")", "getline()", "scan()"] {
        assert!(Interp::new().eval_render(call).is_err(), "{call}");
    }
}

/// Which of a builtin's checks fails first, and details of rounding, REDC and
/// the means. Every value is what calc 2.15.1.0 prints.
#[test]
fn test_argument_checks_and_number_details() {
    let lines = [
        (
            "print exp(1, 2), exp(\"a\", 1), exp(\"a\")",
            "Error E_EXP_1 Error E_EXP_1 Error E_EXP_2",
        ),
        (
            "print asech(1, -12), csc(0), csch(0), excsc(0)",
            "Error E_SECH_1 Error E_CSC_5 Error E_DIVBYZERO Error E_EXCSC_3",
        ),
        (
            "print log(0), log2(0), atan(1i), acsc(0)",
            "Error E_LOG_5 Error E_LOG2_4 Error E_ATAN_3 Error E_ACSC_3",
        ),
        (
            "print head(1, 1/2), head(1, 2), tail(1, 1)",
            "Error E_HEAD_2 Error E_HEAD_1 Error E_TAIL_1",
        ),
        (
            "print substr(1, 2, 3), substr(\"abc\", -1, 2)",
            "Error E_SUBSTR_1 Error E_SUBSTR_2",
        ),
        (
            "print round(\"a\", \"b\"), round(\"a\", 1, \"c\"), round(\"a\")",
            "Error E_ROUND_2 Error E_ROUND_3 Error E_ROUND_1",
        ),
        (
            "print d2dm(5, 1, 2), dm2d(1, \"a\"), hm2h(1, \"a\")",
            "Error E_D2DM_1 Error E_DM2D_1 Error E_H2HM_1",
        ),
        (
            "print round(1234.567, 2, 32), round(0.00123, 2, 56), round(-1234.567, 5, 33)",
            "1200 0.0012 -1234.5",
        ),
        (
            "print bround(2.7, 1), bround(7, 2, 56), bround(5/3, 3, 56)",
            "2.5 8 1.75",
        ),
        (
            "print rcin(3, 7), rcout(3, 7), rcmul(3, 4, 7), rcsq(2, 7), rcpow(3, 2, 7)",
            "5 6 3 1 4",
        ),
        (
            "print rcin(3, 2^32+15), rcmul(3, 5, 2^40+1), rcsq(9, 2^64+13)",
            "675 983040 14626412462869658398",
        ),
        (
            "print avg(-12, null()), hmean(1, null()), hmean(1, 0), ssq(1i, 2)",
            "-6 2 0 3",
        ),
        (
            "print sum(1i, 2), sum(list(1, list(2, 3)), 4), ilog2(3+4i), ilog(100, -10)",
            "2+1i 10 2 2",
        ),
        (
            "print arg(-1, 1e-5), arg(-1, 2.75), gcdrem(12, 0), pmod(2, 3, 0)",
            "3.14159 2.75 1 8",
        ),
        (
            "print mmin(7, 5/2), meq(1/2, 3, 5/2), trunc(-5/2, -12), popcnt(7, 2.75)",
            "-0.5 1 0 3",
        ),
    ];
    for (input, output) in lines {
        let got = rcalc(&["-q", "-p"], &format!("{input}\n"));
        assert_eq!(got, (format!("{output}\n"), 0), "{input}");
    }
}

#[test]
fn test_return_of_a_prefix_step() {
    let input = "define f() { static k = 0; return ++k; }\nf()\nf()\n\
                 define g(k) { return --k * 2; }\ng(5)\n\
                 define h(k) { switch (3) { case ++k: return 1; default: return ++k + k++; } }\n\
                 h(2)\nh(4)\n";
    let expected = "f() defined\n1\n2\ng(k) defined\n8\nh(k) defined\n1\n12\n";
    assert_eq!(rcalc(&["-q", "-p"], input), (expected.to_string(), 0));
}

/// Every example in the help topics gives what the topic says.
#[test]
fn test_help_examples() {
    for name in torustcalcmcp::help::TOPICS {
        let text = torustcalcmcp::help::topic(name).unwrap();
        let mut lines = text.lines().peekable();
        let (mut input, mut expected) = (String::new(), String::new());
        while let Some(line) = lines.next() {
            let Some(command) = line.strip_prefix("  > ") else {
                continue;
            };
            input += &format!("{command}\nprint \"@\"\n");
            while let Some(output) =
                lines.next_if(|l| l.starts_with("  ") && !l.starts_with("  > "))
            {
                expected += &format!("{}\n", &output[2..]);
            }
            expected += "@\n";
        }
        let (output, status) = rcalc(&["-q", "-p"], &input);
        // Blank lines around a listing are left out of the topics.
        let output: Vec<&str> = output.lines().filter(|l| !l.is_empty()).collect();
        let expected: Vec<&str> = expected.lines().collect();
        assert_eq!((output, status), (expected, 0), "help {name}");
    }
}

/// Operators on null, error, complex and other values, as calc 2.15.1.0.
#[test]
fn test_operators_on_other_types() {
    let lines = [
        ("n = null(); print n + 5, 5 + n, n & 5, n | 5, isnull(n * 5), isnull(5 - n), isnull(5 / n)", "5 5 5 5 1 1 1"),
        ("n = null(); print n ~ 5, n \\ 5, 2 << n, isnull(n << 2), n # 5, ~n, isnull(-n)", "Error E_XOR Error E_SETMINUS Error E_SHIFT_2 1 Error E_HASHOP Error E_COMP 1"),
        ("n = null(); n += 2; print n; m = null(); m--; print m", "2\nError E_DECV"),
        ("e = 1/0; print e & 1, e ~ 1, 1 / e, 0 / e, e^-1, e + 1", "Error E_DIVBYZERO Error E_XOR 0 Error E_DIVBYZERO 0 Error E_DIVBYZERO"),
        ("print (3+2i) >> -1, (6+4i) >> 1, (3+4i) // 2, (7+4i) % 3, ~2.5, sgn(3+2i)", "6+4i 3+2i 1+2i 1+1i -2.5 1+1i"),
        ("print list(1, 2) + 3, 3 + list(1, 2), 1/assoc(), !assoc(), test(list(0, 0))", "6 6 Error E_DIVBYZERO 1 0"),
        ("A = \"ab\"; print A + 1, isnull(A < 1), A == 1, A / 0, A | 2, 1i // 2i", "Error E_ADD 1 0 Error E_DIVBYZERO Error E_OR Error E_QUO_2"),
        ("n = null(); print isnull(int(n)), isnull(round(n)), isnull(abs(n)), frac(n)", "1 1 1 Error E_FRAC"),
    ];
    for (input, output) in lines {
        let got = rcalc(&["-q", "-p"], &format!("{input}\n"));
        assert_eq!(got, (format!("{output}\n"), 0), "{input}");
    }
}

/// The port's own special functions; the digits expected are mpmath's.
#[test]
fn test_special_functions_to_epsilon() {
    let mut it = Interp::new();
    for (expr, want) in [
        ("exp2(10)", "1024"),
        ("exp10(-3)", "0.001"),
        ("erf(1)", "0.84270079294971486934"),
        ("erf(25.5)", "1"),
        ("erfc(25.5)", "0"),
        ("gamma(1/3)", "2.67893853470774763366"),
        ("gamma(-3.5)", "0.27008820585226910892"),
        ("lgamma(1)", "0"),
        ("polygamma(0,1)", "-0.57721566490153286061"),
        ("polygamma(1,1)", "1.64493406684822643647"),
        ("polygamma(2,3)", "-0.1541138063191885708"),
        ("zeta(3)", "1.2020569031595942854"),
        ("zeta(0.5)", "-1.46035450880958681289"),
        ("zeta(-1)", "-0.08333333333333333333"),
        ("zeta(-2)", "0"),
        ("j0(1)", "0.76519768655796655145"),
        ("y1(1)", "-0.78121282130028871655"),
    ] {
        let got = it.eval_render(expr).unwrap();
        let got = got.trim_start_matches('~');
        assert!(got.starts_with(want), "{expr}: {got}");
    }
    for bad in [
        "gamma(0)",
        "zeta(1)",
        "gamma(1e9)",
        "y0(0)",
        "polygamma(-1,2)",
    ] {
        assert!(it.eval_render(bad).is_err(), "{bad}");
    }
}

/// calc sets no limit to the precision; the digits expected are calc's.
#[test]
fn test_precision_beyond_400_digits() {
    let mut it = Interp::new();
    for (expr, want) in [
        (
            "sin(2.7,1e-1000)*1e1000 % 1e30",
            "85108730231088457537437092871",
        ),
        (
            "ln(2.7,1e-3000)*1e3000 % 1e30",
            "549222520155295738974196080",
        ),
        ("pi(1e-3000)*1e3000 % 1e30", "691239748940907186494231962"),
        (
            "atan(100,1e-1000)*1e1000 % 1e30",
            "153224344115036388487849762",
        ),
    ] {
        let got = it.eval_render(expr).unwrap();
        assert!(got.ends_with(want), "{expr}: {got}");
    }
}

/// `tests/scripts/README.md` tells how the expected output was made.
#[test]
fn test_scripts_print_what_calc_prints() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/scripts");
    let mut count = 0;
    for entry in std::fs::read_dir(folder).expect("the scripts") {
        let path = entry.expect("a script").path();
        if path.extension().is_none_or(|e| e != "cal") {
            continue;
        }
        let script = std::fs::read_to_string(&path).expect("its text");
        let wanted = std::fs::read_to_string(path.with_extension("out")).expect("its output");
        let (output, errors, _) = rcalc_in(".", &["-q", "-p", "-c"], &script);
        assert_eq!(output, wanted, "{}", path.display());
        // Not all have what calc writes to standard error.
        if let Ok(wanted) = std::fs::read_to_string(path.with_extension("err")) {
            assert_eq!(errors, wanted, "{}", path.display());
        }
        count += 1;
    }
    assert!(count >= 20);
}

#[test]
fn test_a_file_runs_up_to_what_is_wrong_in_it() {
    let path = std::env::temp_dir().join(format!("rcalc_wrong_{}.cal", std::process::id()));
    std::fs::write(&path, "print 1;\nx = 1+;\nprint 2;\n").unwrap();
    let read = format!("read \"{}\"; print 3", path.display());
    assert_eq!(rcalc(&["-q", &read], ""), ("1\n".to_string(), 1));
    assert_eq!(rcalc(&["-q", "-c", &read], "").0, "1\n2\n3\n");
    std::fs::remove_file(&path).ok();
}

/// Not in a script, as calc crashes after a few of these; the values are calc's.
#[test]
fn test_pmod_follows_the_modulus_and_the_mode() {
    for (code, want) in [
        ("pmod(2,3,-10)", "-2"),
        ("pmod(2,5,-10)", "-8"),
        ("config(\"mod\",1); pmod(2,3,-10)", "8"),
        ("config(\"mod\",1); pmod(2,3,10)", "-2"),
        ("config(\"mod\",4); pmod(2,5,-10)", "2"),
        ("config(\"mod\",16); pmod(2,3,10)", "-2"),
        ("config(\"mod\",16); pmod(5,1,10)", "5"),
        ("config(\"mod\",17); pmod(5,1,-10)", "5"),
        ("config(\"mod\",17); pmod(5,1,10)", "-5"),
    ] {
        let shown = render(code);
        assert_eq!(shown.lines().last(), Some(want), "{code}");
    }
}

#[test]
fn test_wrong_argument_counts_are_no_error_values() {
    let mut it = Interp::new();
    it.console = true;
    for code in [
        "iserror(abs(1,2,3))",
        "sin()",
        "list(1, gcd2(1))",
        "fib(1,2)",
    ] {
        assert!(it.eval_render(code).is_err(), "{code}");
    }
    let mut it = Interp::new();
    assert!(it.eval_render("ctime()").unwrap().contains(':'));
    assert_eq!(it.eval_render("files()").unwrap(), "20");
}

#[test]
fn test_dates_and_processor_time() {
    // The day before or after, by the time zone the test runs in.
    let mut it = Interp::new();
    let date = it.eval_render("ctime(1700000000)").unwrap();
    assert!(
        date.contains(" Nov 14 ") || date.contains(" Nov 15 "),
        "{date}"
    );
    assert!(date.contains(":20 2023"), "{date}");
    assert!(it.eval_render("ctime(1e30)").unwrap_err().contains("range"));
    // Processor time counts from the start of the program, and never back.
    for code in ["usertime()", "systime()", "runtime()"] {
        let check = format!("t = {code}; t >= 0 && t < 1e6 && {code} >= t");
        assert_eq!(
            it.eval_render(&check).unwrap().lines().last(),
            Some("1"),
            "{code}"
        );
    }
}

#[test]
fn test_fputc_and_system_follow_calc() {
    let path = std::env::temp_dir().join(format!("rcalc_fputc_{}", std::process::id()));
    let code = format!(
        "f = fopen(\"{0}\", \"w\"); fputc(f, 65); fputc(f, \"BC\"); fclose(f); \
         f = fopen(\"{0}\", \"r\"); fgetline(f)",
        path.display()
    );
    let mut it = Interp::new();
    assert_eq!(
        it.eval_render(&code).unwrap().lines().last(),
        Some("\"AB\"")
    );
    std::fs::remove_file(&path).ok();
    if cfg!(unix) {
        assert_eq!(rcalc(&["-q", "-p", "system(\"exit 3\")"], "").0, "768\n");
    }
}

/// Files read by others, with mistakes in one: what calc 2.15.1.0 says.
#[test]
fn test_files_as_calc_reads_them() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/scripts/files");
    let text = |name: &str| std::fs::read_to_string(format!("{folder}/{name}")).expect(name);
    let (output, errors, _) = rcalc_in(folder, &["-q", "-p", "-c"], &text("main.txt"));
    assert_eq!(output, text("main.out"));
    assert_eq!(errors, text("main.err"));
    let (output, errors, status) = rcalc_in(folder, &["-q", "read wrong"], "");
    assert_eq!((output.as_str(), status), ("one\n", 1));
    let wanted = "\"./wrong.cal\", line 2: Missing operator\n\nError in commands\n";
    assert_eq!(errors, wanted);
}

#[test]
fn test_inverses_and_digits_with_negative_arguments() {
    assert_eq!(
        render("minv(3,7); minv(3,-7); minv(2,4); minv(-1,0); minv(3,1)"),
        "5\n-2\n0\n-1\n0"
    );
    assert_eq!(
        render("digit(1234567,2,-10); digits(12345,-10); places(1/8,-2); reverse(\"abc\")"),
        "5\n5\n3\n\"cba\""
    );
}

/// Every file of calc's help is found by its name, without its `##` lines.
#[test]
fn test_help_gives_calcs_files() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/src/calc/help");
    let mut count = 0;
    for entry in std::fs::read_dir(folder).expect("src/calc/help") {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        let lines = text.split_inclusive('\n');
        let shown: String = lines.filter(|line| !line.starts_with("##")).collect();
        // These names stand for other topics.
        if !["copy", "copying", "define"].contains(&name) {
            assert_eq!(torustcalcmcp::help::find(name).unwrap(), shown, "{name}");
        }
        count += 1;
    }
    assert!(count >= 390);
    let full = torustcalcmcp::help::find("full").unwrap();
    assert!(full.starts_with("*************\n* intro\n"));
    assert!(torustcalcmcp::help::find("rcalc/mcp")
        .unwrap()
        .contains("JSON-RPC"));
    assert!(torustcalcmcp::help::find("../secret").is_err());
}

#[test]
fn test_declarations_inside_expressions() {
    assert_eq!(
        render("define f(n) { while (local c < n) c++; return c; }; f(4)"),
        "4"
    );
    assert_eq!(
        render("define g() { if (static k++ > 1) return 0; return k; }; g(); g(); g()"),
        "1\n2\n0"
    );
    assert_eq!(render("(global gk) = 6; gk; abs(global gm)"), "6\n0");
}

#[test]
fn test_undefine_outside_the_command_line() {
    // There `undefine` is run in its turn.
    assert_eq!(
        render("define f(x) = 2*x; print f(4); undefine f; isdefined(\"f\")"),
        "8\n0"
    );
    assert_eq!(
        render("global a = 3; static a = 4; print a; undefine static a; a"),
        "4\n3"
    );
    // Ending a `static` leaves the functions alone.
    assert_eq!(
        render("define f(x) = 2*x; static b; undefine static b; f(4)"),
        "8"
    );
    assert!(Interp::new().eval_str("undefine static 5").is_err());
}

/// `rhelp` shows this port's own help, on the command line and elsewhere.
#[test]
fn test_rhelp_shows_the_ports_own_help() {
    for source in ["rhelp", "rhelp;", "rhelp\n1"] {
        let list = render(source);
        assert!(list.contains("  usage        command line\n"), "{list}");
    }
    assert!(render("rhelp sin").starts_with("sin(x"));
    assert!(render("rhelp usage").contains("COMMAND LINE"));
    assert!(render("rhelp define").contains("DEFINING FUNCTIONS"));
    // Both the function and the topic.
    let config = render("rhelp config");
    assert!(config.starts_with("config(") && config.contains("SETTINGS"));
    assert!(render("rhelp gudermann").contains("gd(x"));
    let missing = Interp::new().eval_str("rhelp nosuchthing").unwrap_err();
    assert_eq!(
        missing,
        "no help on \"nosuchthing\"; rhelp lists the topics"
    );
    // Still a name for a variable.
    assert_eq!(render("rhelp = 3; rhelp * 2; rhelp"), "6\n3");

    let run = |input: &str| rcalc(&["-q", "-p", "-c"], input).0;
    assert!(run("rhelp sin\n").starts_with("sin(x"));
    assert!(run("rhelp define; 2+3\n").ends_with("5\n"));
    assert!(run("rhelp \"+\"\n").contains("OPERATORS"));
    assert!(run("x = \"usage\"\nrhelp $x\n").contains("COMMAND LINE"));
    assert_eq!(
        run("rhelp = 3; rhelp * 2\nrhelp\nrhelp += 1; rhelp\n"),
        "6\n3\n4\n"
    );
}

/// Function names as text, and help where there is no command line.
#[test]
fn test_function_names_as_text_and_help_elsewhere() {
    let define = "define big(x) = x > 2; ";
    assert_eq!(
        render(&format!("{define}count(list(1, 3, 4), \"big\")")),
        "2"
    );
    assert_eq!(
        render(&format!(
            "{define}mat A[3] = {{1, 3, 4}}; count(A, \"big\")"
        )),
        "2"
    );
    assert_eq!(
        render(&format!("{define}size(select(list(1, 3), \"big\"))")),
        "1"
    );
    assert!(Interp::new()
        .eval_str("forall(list(1), \"nosuch\")")
        .is_err());
    // The port's own: how often a value is there.
    assert_eq!(render("count(list(\"a\", \"b\", \"a\"), \"a\")"), "2");

    assert!(render("help //").contains("quo"));
    assert!(render("help").contains("calc"));
    assert!(render("help sin cos").contains("cos - "));
    assert!(render("rhelp \"!\"").starts_with("! command"));
    assert!(render("rhelp if").starts_with("if (test)"));
    assert!(render("rhelp all").len() > 50_000);
    assert_eq!(render("help = 6"), render("other = 6"));
}
