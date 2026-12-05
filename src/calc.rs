//! 数値計算（ニュートン法）。

/// ニュートン法が収束しなかったエラー
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("JDE {jde:.6} 付近でニュートン法が収束しませんでした")]
pub(crate) struct NotConverged {
    /// 最後に評価したJDE
    pub(crate) jde: f64,
}

/// ニュートン法でf(x) = 0の解を求める（最大50回反復、|f(x)| < 1e-8で収束）。
///
/// - `jde: f64` — 初期推定値
/// - `f: F`     — 評価関数（`Fn(f64) -> Result<f64, E>`）
/// - returns: 収束した解。`f`がエラーを返した場合はそのエラー。
///   50回で収束しないか、微分がほぼ0で進めないときは`NotConverged`を`E`に変換して返す。
pub(crate) fn newton<E, F>(jde: f64, f: F) -> Result<f64, E>
where
    E: From<NotConverged>,
    F: Fn(f64) -> Result<f64, E>,
{
    const H: f64 = 0.0001; // 数値微分刻み幅 (日)
    const MAX_ITER: usize = 50;
    let mut jde = jde;
    for _ in 0..MAX_ITER {
        let fx = f(jde)?;
        if fx.abs() < 1e-8 {
            return Ok(jde);
        }
        let dfx = (f(jde + H)? - fx) / H;
        if dfx.abs() < 1e-12 || !dfx.is_finite() {
            break;
        }
        jde -= fx / dfx;
    }
    Err(NotConverged { jde }.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newton_finds_root() {
        let root = newton(1.0, |x| Ok::<_, NotConverged>(x * x - 2.0)).unwrap();
        assert!((root - 2.0_f64.sqrt()).abs() < 1e-8);
    }

    /// 根のない関数（x² + 1）は、黙って値を返さずにエラーになる
    #[test]
    fn newton_reports_no_root() {
        assert!(newton(1.0, |x| Ok::<_, NotConverged>(x * x + 1.0)).is_err());
    }

    /// 微分が0の点から始めるとエラーになる
    #[test]
    fn newton_reports_flat_derivative() {
        assert!(newton(0.0, |_| Ok::<_, NotConverged>(1.0)).is_err());
    }
}
