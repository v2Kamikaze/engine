//! Ignição. Cada motor diz como o seu virabrequim e o seu comando ficam; aqui só se **calcula** o
//! que daí resulta. Não há busca: não existe regra geral de ignição, ela é do motor (e do cabeçote).
//!
//! Num 4 tempos o ciclo dura 720° de virabrequim. Cada cilindro tem uma **fase** (o ângulo do seu
//! moente no virabrequim) e uma **volta do ciclo** (0 ou 1: em qual das duas voltas ele está, que é
//! o que o comando de válvulas decide). Dois cilindros que sobem e descem juntos, como o 1 e o 4 de
//! um em linha 4, disparam com 360° de diferença só por causa disso.
//!
//! Um motor declara a ignição de uma de duas formas ([`FiringSpec`]):
//!
//! * [`FiringSpec::Order`]: a ordem de ignição (a que o fabricante publica) com disparos uniformes.
//!   As fases dos moentes saem da ordem e da geometria. Se cilindros do mesmo moente exigem fases
//!   diferentes, o moente é **dividido** (como no W8 e no W12); o plano informa quanto.
//! * [`FiringSpec::Crank`]: o virabrequim dado (fase de cada moente e volta de cada cilindro). Os
//!   intervalos saem dele e podem ser irregulares, como no V2 a 90° (270°/450°).
//!
//! O resultado é um [`FiringPlan`], calculado uma vez por `AssemblyLine`, consumido pelas estações
//! e mostrado na interface.

mod basis;
mod geometry;
mod plan;
mod spec;

pub use basis::Basis;
pub use geometry::FiringGeometry;
#[cfg(test)]
pub use plan::assert_one_at_a_time;
pub use plan::FiringPlan;
pub use spec::FiringSpec;
