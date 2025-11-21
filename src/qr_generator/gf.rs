/// Huge thanks to https://dev.to/maxart2501/let-s-develop-a-qr-code-generator-part-iii-error-correction-1kbm

pub struct GF256 {
    exp: Vec<u8>,
    log: Vec<u8>,
}

impl GF256 {
    pub fn new() -> Self {
        let primitive: u16 = 0x11D;
        let fields_size = 256;

        let mut exp = vec![0; fields_size * 2];
        let mut log = vec![0; fields_size];

        let mut x: u16 = 1;
        for (i, e) in exp.iter_mut().enumerate().take(fields_size - 1) {
            *e = x as u8;
            log[x as usize] = i as u8;

            x <<= 1;
            if x & 0x100 != 0 {
                x ^= primitive;
            }
        }

        // Cyclic access
        for i in 0..fields_size - 1 {
            exp[i + fields_size - 1] = exp[i];
        }

        Self { exp, log }
    }

    fn mul(&self, a: u8, b: u8) -> u8 {
        if a == 0 || b == 0 {
            return 0;
        }

        self.exp[(self.log[a as usize] as usize + self.log[b as usize] as usize) % 255]
    }

    fn div(&self, a: u8, b: u8) -> u8 {
        self.exp[(self.log[a as usize] as usize + self.log[b as usize] as usize * 254usize) % 255]
    }

    fn poly_mul(&self, lhs: &[u8], rhs: &[u8]) -> Vec<u8> {
        let mut coeffs: Vec<u8> = vec![0; lhs.len() + rhs.len() - 1];

        for (idx, coeff) in coeffs.iter_mut().enumerate() {
            for p1_idx in 0..=idx {
                let p2_idx = idx - p1_idx;
                let mut a = 0;
                let mut b = 0;
                if p1_idx < lhs.len() {
                    a = lhs[p1_idx];
                }
                if p2_idx < rhs.len() {
                    b = rhs[p2_idx];
                }
                *coeff ^= self.mul(a, b);
            }
        }

        coeffs
    }

    pub fn poly_rest(&self, dividend: &[u8], divisor: &[u8]) -> Vec<u8> {
        let mut rest = dividend.to_vec();

        // Perform polynomial long division
        for i in 0..(dividend.len() - divisor.len() + 1) {
            // Skip if the leading coefficient of the remainder is 0
            if rest[i] == 0 {
                continue;
            }

            // Compute the factor to scale the divisor
            let factor = self.div(rest[i], divisor[0]);

            // Subtract the scaled divisor from the remainder
            for j in 0..divisor.len() {
                rest[i + j] ^= self.mul(divisor[j], factor);
            }
        }

        // Return the remainder (last len(divisor) - 1 bytes)
        rest[dividend.len() - divisor.len() + 1..].to_vec()
    }

    fn get_generator_poly(&self, degree: usize) -> Vec<u8> {
        let mut last_poly = vec![1];
        for i in 0..degree {
            last_poly = self.poly_mul(&last_poly, &[1, self.exp[i]]);
        }

        last_poly
    }

    pub fn get_ecc(&self, data: &[u8], codewords: usize) -> Vec<u8> {
        let mut ecc = vec![0; codewords];
        ecc[..data.len()].copy_from_slice(data);

        let degree = codewords - data.len();
        self.poly_rest(&ecc, &self.get_generator_poly(degree))
    }
}

impl Default for GF256 {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poly_mul_test() {
        let lhs = [1, 3, 2];
        let rhs = [2, 1, 7];
        let gf256 = GF256::new();

        let res = gf256.poly_mul(&lhs, &rhs);

        assert_eq!(res, vec![2, 7, 0, 11, 14]);
    }
}
