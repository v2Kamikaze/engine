//! Medidas que a ECU deriva da geometria do motor: cilindrada, volume da câmara, relação de
//! compressão, velocidade do pistão. Tudo sai das medidas (em mm), então mudar diâmetro, curso,
//! biela ou rotor muda a litragem na mesma hora. Sem raylib nem hecs.
//!
//! O que é geometria pura (cilindrada, volume ao longo do giro) tem teste contra integração
//! numérica independente. O que é escolha de modelo vem dos parâmetros (relação de compressão).

use std::f32::consts::PI;

/// 1 cm³ em mm³.
const CC: f32 = 1000.0;

/// Motor de pistão e biela, medidas em mm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PistonSpecs {
    pub cylinders: usize,
    pub bore: f32,
    /// Curso: o dobro do raio da manivela.
    pub stroke: f32,
    /// Comprimento da biela, de centro a centro.
    pub rod: f32,
    /// Relação de compressão: (volume deslocado + volume da câmara) / volume da câmara.
    pub compression: f32,
    /// Pressão de turbo desejada, kPa acima da atmosfera (0 = aspirado, sem turbo).
    pub boost_kpa: f32,
    /// Pressão do supercharger (compressor movido pelo motor), kPa de cada estágio sobre o que ele recebe (0 = sem).
    pub sc_kpa: f32,
}

impl PistonSpecs {
    /// Área do pistão, em mm².
    pub fn bore_area(&self) -> f32 {
        PI / 4.0 * self.bore * self.bore
    }

    /// Cilindrada de um cilindro, em mm³: área × curso. A biela não entra.
    pub fn swept_volume(&self) -> f32 {
        self.bore_area() * self.stroke
    }

    /// Cilindrada total, em cm³.
    pub fn displacement_cc(&self) -> f32 {
        self.swept_volume() * self.cylinders as f32 / CC
    }

    /// Volume da câmara de combustão com o pistão no PMS, em mm³, que dá a relação de compressão.
    pub fn clearance_volume(&self) -> f32 {
        self.swept_volume() / (self.compression - 1.0)
    }

    /// Volume do cilindro, em mm³, com a manivela `crank_deg` depois do PMS (0 = PMS, 180 = PMI).
    /// Biela-manivela: o pino do pistão está a `r cos θ + √(l² − r² sin² θ)` do eixo.
    pub fn volume_at(&self, crank_deg: f32) -> f32 {
        let (r, l) = (self.stroke / 2.0, self.rod);
        let (sin, cos) = crank_deg.to_radians().sin_cos();
        let pin_height = r * cos + (l * l - r * r * sin * sin).sqrt();
        self.clearance_volume() + self.bore_area() * (r + l - pin_height)
    }

    /// Comprimento da biela dividido pelo raio da manivela.
    pub fn rod_ratio(&self) -> f32 {
        self.rod / (self.stroke / 2.0)
    }

    pub fn bore_stroke_ratio(&self) -> f32 {
        self.bore / self.stroke
    }

    /// Velocidade média do pistão em m/s: `2 · curso · rpm / 60`.
    pub fn mean_piston_speed(&self, rpm: f32) -> f32 {
        2.0 * self.stroke / 1000.0 * rpm / 60.0
    }
}

/// Motor rotativo (Wankel): rotor de raio gerador `r`, excentricidade `e` e largura, em mm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RotarySpecs {
    pub rotors: usize,
    pub r: f32,
    pub e: f32,
    pub width: f32,
    /// Relação de compressão (volume máximo / volume mínimo da câmara).
    pub compression: f32,
    /// Pressão de turbo desejada, kPa acima da atmosfera (0 = aspirado, sem turbo).
    pub boost_kpa: f32,
    /// Pressão do supercharger (compressor movido pelo motor), kPa de cada estágio sobre o que ele recebe (0 = sem).
    pub sc_kpa: f32,
}

impl RotarySpecs {
    /// Volume que uma câmara desloca (máximo menos mínimo), em mm³: `3√3 · R · e · b`.
    pub fn chamber_volume(&self) -> f32 {
        3.0 * 3f32.sqrt() * self.r * self.e * self.width
    }

    /// Volume mínimo da câmara (na ignição), em mm³, que dá a relação de compressão.
    pub fn clearance_volume(&self) -> f32 {
        self.chamber_volume() / (self.compression - 1.0)
    }

    /// Cilindrada geométrica: uma câmara por rotor, em cm³ (1,3 L no 13B).
    pub fn displacement_cc(&self) -> f32 {
        self.chamber_volume() * self.rotors as f32 / CC
    }

    /// Convenção de competição, que dobra a geométrica (2,6 L no 13B).
    pub fn equivalent_cc(&self) -> f32 {
        2.0 * self.displacement_cc()
    }

    /// Convenção termodinâmica, que conta as três câmaras de cada rotor (3,9 L no 13B).
    pub fn thermodynamic_cc(&self) -> f32 {
        3.0 * self.displacement_cc()
    }

    /// Razão `R / e` (a "relação K" da geometria do Wankel).
    pub fn k_ratio(&self) -> f32 {
        self.r / self.e
    }
}

/// As medidas de um motor, do tipo dele.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Specs {
    Piston(PistonSpecs),
    Rotary(RotarySpecs),
}

impl Specs {
    /// A cilindrada que o motor anuncia, em cm³ (a geométrica, no rotativo).
    pub fn displacement_cc(&self) -> f32 {
        match self {
            Specs::Piston(p) => p.displacement_cc(),
            Specs::Rotary(r) => r.displacement_cc(),
        }
    }

    pub fn compression(&self) -> f32 {
        match self {
            Specs::Piston(p) => p.compression,
            Specs::Rotary(r) => r.compression,
        }
    }

    /// Pressão de turbo desejada, kPa acima da atmosfera (0 = aspirado).
    pub fn boost_kpa(&self) -> f32 {
        match self {
            Specs::Piston(p) => p.boost_kpa,
            Specs::Rotary(r) => r.boost_kpa,
        }
    }

    /// Pressão do supercharger, kPa sobre a pressão que ele recebe (0 = sem supercharger).
    pub fn sc_kpa(&self) -> f32 {
        match self {
            Specs::Piston(p) => p.sc_kpa,
            Specs::Rotary(r) => r.sc_kpa,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piston(cylinders: usize, bore: f32, stroke: f32, rod: f32, compression: f32) -> PistonSpecs {
        PistonSpecs {
            cylinders,
            bore,
            stroke,
            rod,
            compression,
            boost_kpa: 0.0,
            sc_kpa: 0.0,
        }
    }

    fn close(a: f32, b: f32, rel: f32) -> bool {
        (a - b).abs() <= rel * a.abs().max(b.abs())
    }

    /// Exemplo à mão: 4 cilindros de 78 x 76 mm = 4 · π/4 · 7,8² · 7,6 cm³ = 1,812 L.
    #[test]
    fn displacement_matches_a_hand_calculation() {
        let p = piston(4, 78.0, 76.0, 130.0, 10.0);
        let by_hand = 4.0 * std::f64::consts::PI / 4.0 * 7.8f64.powi(2) * 7.6;
        assert!(
            close(p.displacement_cc(), by_hand as f32, 1e-5),
            "{} vs {by_hand}",
            p.displacement_cc()
        );
    }

    #[test]
    fn displacement_scales_with_each_dimension() {
        let base = piston(4, 78.0, 76.0, 130.0, 10.0);
        // dobrar o diâmetro quadruplica, dobrar o curso ou os cilindros dobra, a biela não conta
        assert!(close(
            piston(4, 156.0, 76.0, 130.0, 10.0).displacement_cc(),
            4.0 * base.displacement_cc(),
            1e-5
        ));
        assert!(close(
            piston(4, 78.0, 152.0, 130.0, 10.0).displacement_cc(),
            2.0 * base.displacement_cc(),
            1e-5
        ));
        assert!(close(
            piston(8, 78.0, 76.0, 130.0, 10.0).displacement_cc(),
            2.0 * base.displacement_cc(),
            1e-5
        ));
        assert_eq!(
            piston(4, 78.0, 76.0, 170.0, 10.0).displacement_cc(),
            base.displacement_cc()
        );
        assert_eq!(
            piston(4, 78.0, 76.0, 130.0, 13.0).displacement_cc(),
            base.displacement_cc()
        );
    }

    /// O volume pela biela-manivela, integrado de novo a partir da posição do pistão em passos
    /// pequenos, tem de dar a cilindrada entre o PMS e o PMI, e a relação de compressão pedida.
    #[test]
    fn the_slider_crank_volume_gives_the_displacement_and_the_compression_ratio() {
        for (bore, stroke, rod, compression) in [
            (78.0, 76.0, 130.0, 10.0),
            (64.0, 90.0, 100.0, 8.0),
            (86.0, 60.0, 180.0, 14.0),
            (80.0, 80.0, 120.0, 10.5),
        ] {
            let p = piston(1, bore, stroke, rod, compression);
            let (tdc, bdc) = (p.volume_at(0.0), p.volume_at(180.0));
            assert!(
                close(bdc - tdc, p.swept_volume(), 1e-4),
                "{bore}x{stroke}x{rod}: swept {} vs {}",
                bdc - tdc,
                p.swept_volume()
            );
            assert!(
                close(bdc / tdc, compression, 1e-4),
                "{bore}x{stroke}x{rod}: ratio {}",
                bdc / tdc
            );
            // o volume nunca passa dos extremos, e é simétrico em volta do PMS
            for deg in 0..=360 {
                let v = p.volume_at(deg as f32);
                assert!(
                    v >= tdc * (1.0 - 1e-5) && v <= bdc * (1.0 + 1e-5),
                    "{deg} deg out of range"
                );
                assert!(close(v, p.volume_at(360.0 - deg as f32), 1e-4));
            }
        }
    }

    /// Integral independente: o volume varrido é a integral de `área · dx` ao longo do curso do pistão.
    #[test]
    fn the_swept_volume_is_the_integral_of_the_piston_travel() {
        let p = piston(1, 78.0, 76.0, 130.0, 10.0);
        let n = 3600;
        let mut swept = 0.0f64;
        for i in 0..n {
            let (a, b) = (
                180.0 * i as f32 / n as f32,
                180.0 * (i + 1) as f32 / n as f32,
            );
            swept += (p.volume_at(b) - p.volume_at(a)) as f64;
        }
        assert!(close(swept as f32, p.swept_volume(), 1e-4));
    }

    #[test]
    fn mean_piston_speed_is_twice_the_stroke_per_turn() {
        let p = piston(4, 78.0, 76.0, 130.0, 10.0);
        // 76 mm de curso a 6000 rpm: 2 · 0,076 · 100 rev/s = 15,2 m/s
        assert!(close(p.mean_piston_speed(6000.0), 15.2, 1e-5));
    }

    #[test]
    fn ratios() {
        let p = piston(4, 78.0, 76.0, 133.0, 10.0);
        assert!(close(p.rod_ratio(), 3.5, 1e-6));
        assert!(close(p.bore_stroke_ratio(), 78.0 / 76.0, 1e-6));
    }

    /// 13B: R = 105, e = 15, b = 80 (Wikipedia): 654,7 cc por rotor; 1,3 L, 2,6 L e 3,9 L com 2 rotores.
    #[test]
    fn the_13b_matches_the_published_displacement() {
        let r = RotarySpecs {
            rotors: 2,
            r: 105.0,
            e: 15.0,
            width: 80.0,
            compression: 9.0,
            boost_kpa: 0.0,
            sc_kpa: 0.0,
        };
        assert!(
            close(r.chamber_volume() / CC, 654.7, 1e-3),
            "{}",
            r.chamber_volume() / CC
        );
        assert!(close(r.displacement_cc(), 1309.0, 1e-3));
        assert!(close(r.equivalent_cc(), 2618.0, 1e-3));
        assert!(close(r.thermodynamic_cc(), 3927.0, 1e-3));
        assert!(close(r.k_ratio(), 7.0, 1e-6));
    }

    #[test]
    fn rotary_displacement_scales_with_each_dimension() {
        let base = RotarySpecs {
            rotors: 2,
            r: 105.0,
            e: 15.0,
            width: 80.0,
            compression: 9.0,
            boost_kpa: 0.0,
            sc_kpa: 0.0,
        };
        for (a, b) in [
            (RotarySpecs { r: 210.0, ..base }, 2.0),
            (RotarySpecs { e: 30.0, ..base }, 2.0),
            (
                RotarySpecs {
                    width: 160.0,
                    ..base
                },
                2.0,
            ),
            (RotarySpecs { rotors: 3, ..base }, 1.5),
        ] {
            assert!(close(a.displacement_cc(), b * base.displacement_cc(), 1e-5));
        }
        assert_eq!(
            RotarySpecs {
                compression: 11.0,
                ..base
            }
            .displacement_cc(),
            base.displacement_cc()
        );
        let r = RotarySpecs {
            compression: 9.0,
            ..base
        };
        assert!(close(
            (r.chamber_volume() + r.clearance_volume()) / r.clearance_volume(),
            9.0,
            1e-5
        ));
    }
}
