# Environment Noise 

Bu proje, çevredeki seslerin 1 hafta boyunca 5 dakikalık aralıklarla kaydedilip desibel (dB) seviyelerinin ölçülmesi ve linear regression ile bir günün desibelini tahmin etmeye yöneliktir. Modelin Rust ile yazılmış implementasyonu Python (pyo3) üzerinden kullanılır ve sonuçlar sklearn ile karşılaştırılmıştır.
## Proje Özeti

- Kayıt aralığı: 5 dakika
- Süre: 1 hafta 
- Amaç: Verilen özelliklerden bir günün desibel seviyesini tahmin etmek
- Model: Simple Linear Regression (normal equation / QR çözümü) — Rust ile implementasyon
- Karşılaştırma: sklearn.linear_model.LinearRegression (Python)

## Mimari

- `src/regression.rs` — Rust ile yazılmış `LinearRegression` sınıfı. pyo3 ile Python tarafında `rust_ml` modülü altında `LinearRegression` sınıfı olarak kullanılır.
- `src/lib.rs` — pyo3 Python modül tanımı (`rust_ml`).
- `pyproject.toml` — Python paketleme (maturin) için yapılandırma (var ise).

## Gereksinimler

- Rust (stable) ve Cargo
- Python 3.10.19
- Maturin 
- NumPy, scikit-learn 

## Maturin
- `maturin init` ile proje hem Python hem Rust tarafında gerekli başlangıç dosyalarını (src) oluşturabilirsiniz.
- `maturin develop` komutu, aktif venv içine derlenmiş paketi otomatik olarak yükler; böylece sistem genelinde pip kullanmadan geliştirme yaparsınız.
- Eğer dağıtım için wheel (.whl) gerekiyorsa `maturin build --release` çalıştırarak wheel paketleri üretebilirsiniz.

