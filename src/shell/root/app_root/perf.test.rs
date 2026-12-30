use std::time::Duration;

use gpui_kit::TestAppContext;

use crate::app_state::AppConfig;
use crate::page::Page;
use crate::platform::clock::Instant;
use crate::routes::AppRoute;

use super::state::create_page;
use super::state_test::{install_app_globals, open_root};

const SAMPLES: usize = 7;

fn median(mut samples: Vec<Duration>) -> Duration {
    samples.sort_unstable();
    samples[samples.len() / 2]
}

#[gpui_kit::test]
#[ignore = "wall-clock numbers vary between hosts; run via `just perf`"]
fn startup_and_root_frame_costs(cx: &mut TestAppContext) {
    install_app_globals(AppConfig::default(), cx);
    let mut opens = Vec::new();
    for _ in 0..SAMPLES {
        let started = Instant::now();
        let _ = open_root(cx);
        opens.push(started.elapsed());
    }
    println!("open_root: median {:?}", median(opens));

    let (root, mut vcx) = open_root(cx);
    for &page in Page::all() {
        let samples = (0..SAMPLES)
            .map(|_| {
                vcx.update(|window, cx| {
                    root.update(cx, |_, cx| {
                        let started = Instant::now();
                        let view = create_page(page, window, cx);
                        let elapsed = started.elapsed();
                        assert!(view.is_some());
                        elapsed
                    })
                })
            })
            .collect();
        println!("create_page {page:?}: median {:?}", median(samples));
    }

    for &page in Page::all() {
        let first_visit = {
            let started = Instant::now();
            vcx.update(|window, cx| {
                root.update(cx, |root, cx| {
                    root.set_route(AppRoute::page(page), window, cx)
                })
            });
            started.elapsed()
        };
        let frames = (0..SAMPLES)
            .map(|_| {
                let started = Instant::now();
                vcx.update(|_, cx| root.update(cx, |_, cx| cx.notify()));
                started.elapsed()
            })
            .collect();
        println!(
            "visit {page:?}: first {first_visit:?}, root repaint median {:?}",
            median(frames)
        );
    }
}
