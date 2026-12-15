pub fn trial_division(n: u128) -> Option<(u128, u128)> {
    if n < 4 {
        return None;
    }

    if n % 2 == 0 {
        return Some((2, n / 2));
    }

    let mut d: u128 = 3;
    while d.saturating_mul(d) <= n {
        if n % d == 0 {
            return Some((d, n / d));
        }
        d += 2;
    }

    None
}

fn add_mod(a: u128, b: u128, m: u128) -> u128 {
    let a = a % m;
    let b = b % m;
    if b >= m - a {
        b - (m - a)
    } else {
        a + b
    }
}

fn mul_mod(mut a: u128, mut b: u128, m: u128) -> u128 {
    let mut res: u128 = 0;
    a %= m;
    while b > 0 {
        if b & 1 == 1 {
            res = add_mod(res, a, m);
        }
        a = add_mod(a, a, m);
        b >>= 1;
    }
    res
}


fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

pub fn pollards_rho(n: u128) -> Option<(u128, u128)> {
    if n < 4 {
        return None;
    }
    if n % 2 == 0 {
        return Some((2, n / 2));
    }

    for c in [1_u128, 3_u128, 5_u128, 7_u128, 11_u128] {
        let mut x: u128 = 2;
        let mut y: u128 = 2;
        let mut d: u128 = 1;

        let f = |val: u128| -> u128 {
            let sq = mul_mod(val, val, n);
            add_mod(sq, c, n)
        };

        while d == 1 {
            x = f(x);
            y = f(f(y));
            let diff = x.abs_diff(y);
            d = gcd(diff, n);
        }

        if d > 1 && d < n {
            return Some((d, n / d));
        }
    }

    None
}