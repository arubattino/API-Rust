use criterion::{
    criterion_group, criterion_main, Criterion,
    async_executor::AsyncExecutor,
};
use tokio::runtime::Runtime;
use std::future::Future;
use std::time::Duration;
use reqwest::Client;

struct TokioExecutor {
    rt: Runtime,
}

impl TokioExecutor {
    fn new() -> Self {
        Self {
            rt: Runtime::new().unwrap(),
        }
    }
}

// Adjust the trait implementation to the current signature:
impl AsyncExecutor for TokioExecutor {
    fn block_on<T>(&self, future: impl Future<Output = T>) -> T {
        self.rt.block_on(future)
    }
}

fn bench_create_user_endpoint(c: &mut Criterion) {
    let client = Client::new();
    let mut group = c.benchmark_group("user_endpoints");
    group.measurement_time(Duration::from_secs(5));

    group.bench_function("create_user", |b| {
        // We use our custom TokioExecutor
        b.to_async(TokioExecutor::new())
            .iter(|| async {
                let payload = serde_json::json!({
                    "name": "BenchmarkUser",
                    "email": "bench@example.com",
                    "age": 30
                });

                let resp = client
                    .post("http://127.0.0.1:3000/users")
                    .json(&payload)
                    .send()
                    .await
                    .unwrap();

                let _body = resp.text().await.unwrap();
            })
    });

    group.finish();
}

criterion_group!(benches, bench_create_user_endpoint);
criterion_main!(benches);
