use laravel::model::update;
use laravel::queue::{Queueable, job};

use crate::actions;
use crate::models::{Benchmark, BenchmarkStatus};

#[derive(Queueable)]
pub struct RunBenchmark {
    pub benchmark_id: u64,
}

#[job(timeout = 30.minutes())]
impl RunBenchmark {
    pub async fn handle(self) -> laravel::Result<()> {
        let Some(mut benchmark) = Benchmark::find(self.benchmark_id).await? else {
            return Ok(());
        };

        if benchmark.status != BenchmarkStatus::Queued {
            return Ok(());
        }

        if benchmark.abort_requested {
            update!(benchmark {
                status: BenchmarkStatus::Aborted,
                finished_at: laravel::now()
            })
            .await?;

            return Ok(());
        }

        if let Err(error) = actions::benchmarks::run(&mut benchmark).await {
            update!(benchmark {
                status: BenchmarkStatus::Failed,
                error: error.to_string(),
                finished_at: laravel::now(),
            })
            .await?;
        }

        Ok(())
    }
}
