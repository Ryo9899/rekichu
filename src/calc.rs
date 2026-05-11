/// ニュートン法で f(x) = 0 の解を求める（最大50回反復、|f(x)| < 1e-8 で収束）。
///
/// - `jde: f64` — 初期推定値
/// - `f: F`     — 評価関数（`Fn(f64) -> Result<f64, E>`）
/// - returns: 収束した解。`f` がエラーを返した場合はそのエラー。
pub(crate) fn newton<E, F>(mut jde: f64, f: F) -> Result<f64, E>
where
    F: Fn(f64) -> Result<f64, E>,
{
    const H: f64 = 0.0001; // 数値微分刻み幅 (日)
    for _ in 0..50 {
        let fx = f(jde)?;
        if fx.abs() < 1e-8 {
            break;
        }
        let dfx = (f(jde + H)? - fx) / H;
        if dfx.abs() < 1e-12 {
            break;
        }
        jde -= fx / dfx;
    }
    Ok(jde)
}
