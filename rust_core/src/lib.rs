use jni::objects::{JClass, JString};
use jni::sys::{jint, jstring};
use jni::JNIEnv;
use num_bigint::{BigInt, Sign};
use num_traits::{One, Signed, ToPrimitive, Zero};
use std::panic::{catch_unwind, AssertUnwindSafe};

#[derive(Clone, Debug)]
struct Dec {
    val: BigInt,
    scale: usize,
}

fn pow10(n: usize) -> BigInt {
    let mut r = BigInt::one();
    let base = BigInt::from(10u32);
    for _ in 0..n {
        r *= &base;
    }
    r
}

impl Dec {
    fn from_i64(n: i64, scale: usize) -> Self {
        Self {
            val: BigInt::from(n) * pow10(scale),
            scale,
        }
    }

    fn zero(scale: usize) -> Self {
        Self {
            val: BigInt::zero(),
            scale,
        }
    }

    fn one(scale: usize) -> Self {
        Self::from_i64(1, scale)
    }

    fn is_zero(&self) -> bool {
        self.val.is_zero()
    }

    fn is_neg(&self) -> bool {
        self.val.is_negative()
    }

    fn abs(&self) -> Self {
        Self {
            val: self.val.abs(),
            scale: self.scale,
        }
    }

    fn neg(&self) -> Self {
        Self {
            val: -self.val.clone(),
            scale: self.scale,
        }
    }

    fn add(&self, other: &Self) -> Self {
        Self {
            val: &self.val + &other.val,
            scale: self.scale,
        }
    }

    fn sub(&self, other: &Self) -> Self {
        Self {
            val: &self.val - &other.val,
            scale: self.scale,
        }
    }

    fn mul(&self, other: &Self) -> Self {
        let p = &self.val * &other.val;
        let d = pow10(self.scale);
        Self {
            val: p / d,
            scale: self.scale,
        }
    }

    fn div(&self, other: &Self) -> Result<Self, String> {
        if other.val.is_zero() {
            return Err("Pembagian dengan nol".into());
        }
        let num = &self.val * pow10(self.scale);
        Ok(Self {
            val: num / &other.val,
            scale: self.scale,
        })
    }

    fn mul_i64(&self, k: i64) -> Self {
        Self {
            val: &self.val * BigInt::from(k),
            scale: self.scale,
        }
    }

    fn div_i64(&self, k: i64) -> Result<Self, String> {
        if k == 0 {
            return Err("Pembagian dengan nol".into());
        }
        Ok(Self {
            val: &self.val / BigInt::from(k),
            scale: self.scale,
        })
    }

    fn rem(&self, other: &Self) -> Result<Self, String> {
        if other.val.is_zero() {
            return Err("Modulo dengan nol".into());
        }
        let q = &self.val / &other.val;
        Ok(Self {
            val: &self.val - q * &other.val,
            scale: self.scale,
        })
    }

    fn parse_str(s: &str, scale: usize) -> Result<Self, String> {
        let s = s.trim();
        let (neg, body) = if let Some(rest) = s.strip_prefix('-') {
            (true, rest)
        } else if let Some(rest) = s.strip_prefix('+') {
            (false, rest)
        } else {
            (false, s)
        };
        let parts: Vec<&str> = body.split('.').collect();
        if parts.len() > 2 {
            return Err(format!("Angka tidak valid: {s}"));
        }
        let int_str = if parts[0].is_empty() { "0" } else { parts[0] };
        let frac_str = if parts.len() == 2 { parts[1] } else { "" };
        if !int_str.chars().all(|c| c.is_ascii_digit()) || !frac_str.chars().all(|c| c.is_ascii_digit()) {
            return Err(format!("Angka tidak valid: {s}"));
        }
        let mut combined = String::with_capacity(int_str.len() + scale);
        combined.push_str(int_str);
        if frac_str.len() >= scale {
            combined.push_str(&frac_str[..scale]);
        } else {
            combined.push_str(frac_str);
            for _ in 0..(scale - frac_str.len()) {
                combined.push('0');
            }
        }
        let mut val = BigInt::parse_bytes(combined.as_bytes(), 10)
            .ok_or_else(|| format!("Gagal parse angka: {s}"))?;
        if neg && !val.is_zero() {
            val = -val;
        }
        Ok(Self { val, scale })
    }

    fn to_exact_i64(&self) -> Option<i64> {
        let factor = pow10(self.scale);
        let q = &self.val / &factor;
        let r = &self.val % &factor;
        if r.is_zero() {
            q.to_i64()
        } else {
            None
        }
    }

    fn floor(&self) -> Self {
        let factor = pow10(self.scale);
        let mut q = &self.val / &factor;
        let r = &self.val % &factor;
        if r.is_negative() {
            q -= BigInt::one();
        }
        Self {
            val: q * factor,
            scale: self.scale,
        }
    }

    fn ceil(&self) -> Self {
        let factor = pow10(self.scale);
        let mut q = &self.val / &factor;
        let r = &self.val % &factor;
        if r.is_positive() {
            q += BigInt::one();
        }
        Self {
            val: q * factor,
            scale: self.scale,
        }
    }

    fn format_precision(&self, prec: usize) -> String {
        let neg = self.val.sign() == Sign::Minus;
        let abs = self.val.abs();
        let diff = self.scale.saturating_sub(prec);
        let rounded = if diff > 0 {
            let d = pow10(diff);
            let half = &d / BigInt::from(2u32);
            (abs + half) / d
        } else {
            abs * pow10(prec - self.scale)
        };
        let digits = rounded.to_str_radix(10);
        if prec == 0 {
            return if neg && !rounded.is_zero() {
                format!("-{digits}")
            } else {
                digits
            };
        }
        let (int_part, frac_part) = if digits.len() <= prec {
            let mut z = String::with_capacity(prec);
            for _ in 0..(prec - digits.len()) {
                z.push('0');
            }
            z.push_str(&digits);
            ("0".to_string(), z)
        } else {
            let split = digits.len() - prec;
            (digits[..split].to_string(), digits[split..].to_string())
        };
        let frac_trimmed = frac_part.trim_end_matches('0');
        let prefix = if neg && !rounded.is_zero() { "-" } else { "" };
        if frac_trimmed.is_empty() {
            format!("{prefix}{int_part}")
        } else {
            format!("{prefix}{int_part}.{frac_trimmed}")
        }
    }
}

fn dec_sqrt(x: &Dec) -> Result<Dec, String> {
    if x.is_neg() {
        return Err("Akar kuadrat dari bilangan negatif".into());
    }
    if x.is_zero() {
        return Ok(Dec::zero(x.scale));
    }
    let scaled = &x.val * pow10(x.scale);
    let mut r = scaled.sqrt();
    // 1 Newton step safeguard
    if !r.is_zero() {
        r = (&r + &scaled / &r) / BigInt::from(2u32);
    }
    Ok(Dec {
        val: r,
        scale: x.scale,
    })
}

fn dec_cbrt(x: &Dec) -> Result<Dec, String> {
    if x.is_zero() {
        return Ok(Dec::zero(x.scale));
    }
    let neg = x.is_neg();
    let ax = x.abs();
    let target = &ax.val * pow10(ax.scale) * pow10(ax.scale);
    let mut g = BigInt::one() << (target.bits() / 3 + 1);
    for _ in 0..80 {
        let g2 = &g * &g;
        if g2.is_zero() {
            break;
        }
        let next = (BigInt::from(2u32) * &g + &target / &g2) / BigInt::from(3u32);
        if next == g {
            break;
        }
        g = next;
    }
    Ok(Dec {
        val: if neg { -g } else { g },
        scale: x.scale,
    })
}

fn dec_atan_recip(k: i64, scale: usize) -> Dec {
    let k2 = k * k;
    let mut term = Dec::one(scale).div_i64(k).unwrap();
    let mut sum = term.clone();
    let mut n: i64 = 1;
    loop {
        term = term.div_i64(k2).unwrap();
        let add = term.div_i64(2 * n + 1).unwrap();
        if add.is_zero() {
            break;
        }
        if n % 2 == 1 {
            sum = sum.sub(&add);
        } else {
            sum = sum.add(&add);
        }
        n += 1;
        if n > 2000 {
            break;
        }
    }
    sum
}

fn dec_pi(scale: usize) -> Dec {
    // Machin's formula: pi = 16*atan(1/5) - 4*atan(1/239)
    let a = dec_atan_recip(5, scale).mul_i64(16);
    let b = dec_atan_recip(239, scale).mul_i64(4);
    a.sub(&b)
}

fn dec_exp(x: &Dec) -> Result<Dec, String> {
    let scale = x.scale;
    if x.is_zero() {
        return Ok(Dec::one(scale));
    }
    // Range reduction: e^x = (e^(x/2^m))^(2^m)
    let abs_x = x.abs();
    let int_est = (&abs_x.val / pow10(scale)).to_i64().unwrap_or(1000);
    if int_est > 10000 {
        return Err("Hasil exp() terlalu besar (overflow)".into());
    }
    let mut m = 0u32;
    let mut r = abs_x.clone();
    while r.val > pow10(scale) / BigInt::from(2u32) {
        r = r.div_i64(2)?;
        m += 1;
        if m > 20 {
            break;
        }
    }
    let mut term = Dec::one(scale);
    let mut sum = term.clone();
    let mut n = 1i64;
    loop {
        term = term.mul(&r).div_i64(n)?;
        if term.is_zero() {
            break;
        }
        sum = sum.add(&term);
        n += 1;
        if n > 1000 {
            break;
        }
    }
    for _ in 0..m {
        sum = sum.mul(&sum);
    }
    if x.is_neg() {
        Dec::one(scale).div(&sum)
    } else {
        Ok(sum)
    }
}

fn dec_ln(x: &Dec) -> Result<Dec, String> {
    if x.is_neg() || x.is_zero() {
        return Err("ln() hanya terdefinisi untuk bilangan > 0".into());
    }
    let scale = x.scale;
    let one = Dec::one(scale);
    let mut v = x.clone();
    let mut k = 0i64;
    // Reduce v into [0.5, 2] using powers of 2
    let two = Dec::from_i64(2, scale);
    let half = one.div_i64(2)?;
    while v.val > two.val {
        v = v.div(&two)?;
        k += 1;
    }
    while v.val < half.val {
        v = v.mul(&two);
        k -= 1;
    }
    // Further reduce using sqrt so |v - 1| is tiny
    let mut s = 0u32;
    for _ in 0..8 {
        v = dec_sqrt(&v)?;
        s += 1;
    }
    // atanh series: ln(v) = 2 * sum_{n>=0} y^(2n+1)/(2n+1), y = (v-1)/(v+1)
    let y = v.sub(&one).div(&v.add(&one))?;
    let y2 = y.mul(&y);
    let mut term = y.clone();
    let mut sum = term.clone();
    let mut n = 1i64;
    loop {
        term = term.mul(&y2);
        let add = term.div_i64(2 * n + 1)?;
        if add.is_zero() {
            break;
        }
        sum = sum.add(&add);
        n += 1;
        if n > 1500 {
            break;
        }
    }
    let mut ln_v = sum.mul_i64(2);
    for _ in 0..s {
        ln_v = ln_v.mul_i64(2);
    }
    if k == 0 {
        return Ok(ln_v);
    }
    // Compute ln(2) once via same sqrt reduction
    let mut v2 = two;
    for _ in 0..8 {
        v2 = dec_sqrt(&v2)?;
    }
    let y2_base = v2.sub(&one).div(&v2.add(&one))?;
    let y2_sq = y2_base.mul(&y2_base);
    let mut t2 = y2_base.clone();
    let mut s2 = t2.clone();
    let mut m = 1i64;
    loop {
        t2 = t2.mul(&y2_sq);
        let add = t2.div_i64(2 * m + 1)?;
        if add.is_zero() {
            break;
        }
        s2 = s2.add(&add);
        m += 1;
        if m > 1500 {
            break;
        }
    }
    let mut ln2 = s2.mul_i64(2);
    for _ in 0..8 {
        ln2 = ln2.mul_i64(2);
    }
    Ok(ln_v.add(&ln2.mul_i64(k)))
}

fn dec_sin_cos(x: &Dec) -> (Dec, Dec) {
    let scale = x.scale;
    let pi = dec_pi(scale);
    let two_pi = pi.mul_i64(2);
    let mut r = x.rem(&two_pi).unwrap_or_else(|_| x.clone());
    if r.val > pi.val {
        r = r.sub(&two_pi);
    } else if r.val < -pi.val.clone() {
        r = r.add(&two_pi);
    }
    let mut s_term = r.clone();
    let mut sin_sum = s_term.clone();
    let mut c_term = Dec::one(scale);
    let mut cos_sum = c_term.clone();
    let r2 = r.mul(&r);
    let mut n = 1i64;
    loop {
        s_term = s_term.mul(&r2).neg().div_i64((2 * n) * (2 * n + 1)).unwrap();
        c_term = c_term.mul(&r2).neg().div_i64((2 * n - 1) * (2 * n)).unwrap();
        if s_term.is_zero() && c_term.is_zero() {
            break;
        }
        sin_sum = sin_sum.add(&s_term);
        cos_sum = cos_sum.add(&c_term);
        n += 1;
        if n > 1000 {
            break;
        }
    }
    (sin_sum, cos_sum)
}

fn dec_atan(x: &Dec) -> Dec {
    let scale = x.scale;
    let one = Dec::one(scale);
    let pi = dec_pi(scale);
    let half_pi = pi.div_i64(2).unwrap();
    if x.is_neg() {
        return dec_atan(&x.abs()).neg();
    }
    if x.val > one.val {
        let inv = one.div(x).unwrap();
        return half_pi.sub(&dec_atan(&inv));
    }
    // Argument reduction: atan(x) = 2*atan(x / (1 + sqrt(1 + x^2)))
    let mut v = x.clone();
    let mut reductions = 0u32;
    let threshold = one.div_i64(4).unwrap();
    while v.val > threshold.val && reductions < 10 {
        let denom = one.add(&dec_sqrt(&one.add(&v.mul(&v))).unwrap());
        v = v.div(&denom).unwrap();
        reductions += 1;
    }
    let v2 = v.mul(&v);
    let mut term = v.clone();
    let mut sum = term.clone();
    let mut n = 1i64;
    loop {
        term = term.mul(&v2).neg();
        let add = term.div_i64(2 * n + 1).unwrap();
        if add.is_zero() {
            break;
        }
        sum = sum.add(&add);
        n += 1;
        if n > 1500 {
            break;
        }
    }
    for _ in 0..reductions {
        sum = sum.mul_i64(2);
    }
    sum
}

fn dec_pow(base: &Dec, exp: &Dec) -> Result<Dec, String> {
    let scale = base.scale;
    if let Some(n) = exp.to_exact_i64() {
        if n == 0 {
            return Ok(Dec::one(scale));
        }
        let mut p = n.abs();
        let mut result = Dec::one(scale);
        let mut b = base.clone();
        while p > 0 {
            if p & 1 == 1 {
                result = result.mul(&b);
            }
            p >>= 1;
            if p > 0 {
                b = b.mul(&b);
            }
        }
        return if n < 0 {
            Dec::one(scale).div(&result)
        } else {
            Ok(result)
        };
    }
    if base.is_zero() {
        return if exp.is_neg() {
            Err("0 pangkat negatif tidak terdefinisi".into())
        } else {
            Ok(Dec::zero(scale))
        };
    }
    let ln_b = dec_ln(base)?;
    dec_exp(&exp.mul(&ln_b))
}

fn dec_factorial(x: &Dec) -> Result<Dec, String> {
    let scale = x.scale;
    let n = x.to_exact_i64().ok_or("Faktorial hanya untuk bilangan bulat")?;
    if n < 0 || n > 1000 {
        return Err("Faktorial didukung untuk 0..1000".into());
    }
    let mut acc = BigInt::one();
    for i in 2..=n {
        acc *= BigInt::from(i);
    }
    Ok(Dec {
        val: acc * pow10(scale),
        scale,
    })
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
    scale: usize,
}

impl Parser {
    fn new(input: &str, scale: usize) -> Self {
        let normalized = input
            .replace('×', "*")
            .replace('÷', "/")
            .replace('−', "-")
            .replace('π', "pi")
            .replace('φ', "phi")
            .replace('τ', "tau")
            .replace('√', "sqrt")
            .replace('∛', "cbrt")
            .replace(',', ".");
        Self {
            chars: normalized.chars().collect(),
            pos: 0,
            scale,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.chars.len() && self.chars[self.pos].is_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&mut self) -> Option<char> {
        self.skip_ws();
        self.chars.get(self.pos).copied()
    }

    fn next_ch(&mut self) -> Option<char> {
        self.skip_ws();
        let c = self.chars.get(self.pos).copied()?;
        self.pos += 1;
        Some(c)
    }

    fn parse_expr(&mut self) -> Result<Dec, String> {
        let mut left = self.parse_term()?;
        while let Some(c) = self.peek() {
            match c {
                '+' => {
                    self.next_ch();
                    let right = self.parse_term()?;
                    left = left.add(&right);
                }
                '-' => {
                    self.next_ch();
                    let right = self.parse_term()?;
                    left = left.sub(&right);
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_term(&mut self) -> Result<Dec, String> {
        let mut left = self.parse_pow()?;
        while let Some(c) = self.peek() {
            match c {
                '*' => {
                    self.next_ch();
                    let right = self.parse_pow()?;
                    left = left.mul(&right);
                }
                '/' => {
                    self.next_ch();
                    let right = self.parse_pow()?;
                    left = left.div(&right)?;
                }
                '%' => {
                    self.next_ch();
                    let right = self.parse_pow()?;
                    left = left.rem(&right)?;
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_pow(&mut self) -> Result<Dec, String> {
        let base = self.parse_unary()?;
        if let Some('^') = self.peek() {
            self.next_ch();
            let exp = self.parse_pow()?;
            return dec_pow(&base, &exp);
        }
        Ok(base)
    }

    fn parse_unary(&mut self) -> Result<Dec, String> {
        match self.peek() {
            Some('+') => {
                self.next_ch();
                self.parse_unary()
            }
            Some('-') => {
                self.next_ch();
                Ok(self.parse_unary()?.neg())
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Result<Dec, String> {
        let mut v = self.parse_primary()?;
        while let Some('!') = self.peek() {
            self.next_ch();
            v = dec_factorial(&v)?;
        }
        Ok(v)
    }

    fn parse_primary(&mut self) -> Result<Dec, String> {
        match self.peek() {
            Some('(') => {
                self.next_ch();
                let v = self.parse_expr()?;
                if self.next_ch() != Some(')') {
                    return Err("Kurung tutup ')' hilang".into());
                }
                Ok(v)
            }
            Some(c) if c.is_ascii_digit() || c == '.' => self.parse_number(),
            Some(c) if c.is_ascii_alphabetic() || c == '_' => self.parse_ident(),
            Some(c) => Err(format!("Karakter tidak dikenal: {c}")),
            None => Err("Ekspresi tidak lengkap".into()),
        }
    }

    fn parse_number(&mut self) -> Result<Dec, String> {
        self.skip_ws();
        let start = self.pos;
        while self.pos < self.chars.len()
            && (self.chars[self.pos].is_ascii_digit() || self.chars[self.pos] == '.')
        {
            self.pos += 1;
        }
        let s: String = self.chars[start..self.pos].iter().collect();
        Dec::parse_str(&s, self.scale)
    }

    fn parse_ident(&mut self) -> Result<Dec, String> {
        self.skip_ws();
        let start = self.pos;
        while self.pos < self.chars.len()
            && (self.chars[self.pos].is_ascii_alphanumeric() || self.chars[self.pos] == '_')
        {
            self.pos += 1;
        }
        let name: String = self.chars[start..self.pos].iter().collect();
        let lower = name.to_lowercase();
        let scale = self.scale;

        match lower.as_str() {
            "pi" => return Ok(dec_pi(scale)),
            "tau" => return Ok(dec_pi(scale).mul_i64(2)),
            "e" => return dec_exp(&Dec::one(scale)),
            "phi" => {
                let sqrt5 = dec_sqrt(&Dec::from_i64(5, scale))?;
                return Dec::one(scale).add(&sqrt5).div_i64(2);
            }
            _ => {}
        }

        if self.peek() != Some('(') {
            return Err(format!("Simbol/fungsi tidak dikenal: {name}"));
        }
        self.next_ch(); // '('
        let arg = self.parse_expr()?;
        if lower == "mod" {
            if self.next_ch() != Some(';') {
                return Err("Gunakan mod(a; b) untuk modulo".into());
            }
            let b = self.parse_expr()?;
            if self.next_ch() != Some(')') {
                return Err("Kurung tutup ')' hilang".into());
            }
            return arg.rem(&b);
        }
        if self.next_ch() != Some(')') {
            return Err("Kurung tutup ')' hilang".into());
        }

        match lower.as_str() {
            "sqrt" => dec_sqrt(&arg),
            "cbrt" => dec_cbrt(&arg),
            "abs" => Ok(arg.abs()),
            "floor" => Ok(arg.floor()),
            "ceil" => Ok(arg.ceil()),
            "exp" => dec_exp(&arg),
            "ln" => dec_ln(&arg),
            "log" | "log10" => dec_ln(&arg)?.div(&dec_ln(&Dec::from_i64(10, scale))?),
            "log2" => dec_ln(&arg)?.div(&dec_ln(&Dec::from_i64(2, scale))?),
            "sin" => Ok(dec_sin_cos(&arg).0),
            "cos" => Ok(dec_sin_cos(&arg).1),
            "tan" => {
                let (s, c) = dec_sin_cos(&arg);
                s.div(&c)
            }
            "asin" => {
                let one = Dec::one(scale);
                if arg.abs().val > one.val {
                    return Err("asin() butuh nilai dalam [-1, 1]".into());
                }
                if arg.abs().val == one.val {
                    let hp = dec_pi(scale).div_i64(2)?;
                    return Ok(if arg.is_neg() { hp.neg() } else { hp });
                }
                let denom = dec_sqrt(&one.sub(&arg.mul(&arg)))?;
                Ok(dec_atan(&arg.div(&denom)?))
            }
            "acos" => {
                let one = Dec::one(scale);
                if arg.abs().val > one.val {
                    return Err("acos() butuh nilai dalam [-1, 1]".into());
                }
                let hp = dec_pi(scale).div_i64(2)?;
                if arg.abs().val == one.val {
                    return Ok(if arg.is_neg() { dec_pi(scale) } else { Dec::zero(scale) });
                }
                let denom = dec_sqrt(&one.sub(&arg.mul(&arg)))?;
                Ok(hp.sub(&dec_atan(&arg.div(&denom)?)))
            }
            "atan" => Ok(dec_atan(&arg)),
            "sinh" => {
                let ep = dec_exp(&arg)?;
                let em = dec_exp(&arg.neg())?;
                ep.sub(&em).div_i64(2)
            }
            "cosh" => {
                let ep = dec_exp(&arg)?;
                let em = dec_exp(&arg.neg())?;
                ep.add(&em).div_i64(2)
            }
            "tanh" => {
                let ep = dec_exp(&arg)?;
                let em = dec_exp(&arg.neg())?;
                ep.sub(&em).div(&ep.add(&em))
            }
            "fact" => dec_factorial(&arg),
            "gamma" => {
                let one = Dec::one(scale);
                dec_factorial(&arg.sub(&one))
            }
            _ => Err(format!("Fungsi tidak dikenal: {name}")),
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_android_calculator2_RustCore_evalHighPrecision(
    mut env: JNIEnv,
    _class: JClass,
    expr: JString,
    precision: jint,
) -> jstring {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let input: String = match env.get_string(&expr) {
            Ok(s) => s.into(),
            Err(_) => return "Error: input tidak valid".to_string(),
        };
        let prec = precision.clamp(5, 120) as usize;
        let guard_scale = prec + 12;
        let mut parser = Parser::new(&input, guard_scale);
        match parser.parse_expr() {
            Ok(val) => {
                if parser.peek().is_some() {
                    "Error: karakter sisa tidak valid".to_string()
                } else {
                    val.format_precision(prec)
                }
            }
            Err(e) => format!("Error: {e}"),
        }
    }))
    .unwrap_or_else(|_| "Error: panic internal rust_core".to_string());

    env.new_string(result)
        .expect("Couldn't create Java string")
        .into_raw()
}
