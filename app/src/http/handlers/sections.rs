use laravel::inertia::{self, Page, props};

// Sections that arrive with later milestones render an honest placeholder until then...

pub async fn endpoints() -> Page {
    coming("Endpoints", "Register and inspect the endpoints you monitor.", "M4")
}

pub async fn compare() -> Page {
    coming("Compare", "The same workload across models and providers.", "M8")
}

pub async fn benchmarks() -> Page {
    coming("Benchmarks", "On-demand load tests with spend limits.", "M7")
}

pub async fn analytics() -> Page {
    coming("Analytics", "Long-range trends from rollups.", "M8")
}

fn coming(title: &str, summary: &str, milestone: &str) -> Page {
    inertia::render("ComingSoon", props! { title, summary, milestone })
}
