# Retrofit lab | AI data center power

## Independent job scheduling experiment

NVIDIA describes synchronized changes in GPU demand between computation and communication in its [power smoothing guide](https://docs.nvidia.com/dccpu/vera-mn-perf-tuning-guide/power-thermals.html). This experiment changes launch times across eight independent jobs. It never shifts ranks inside a synchronized job.

    cargo run -- --power > trace.csv
    python power_check.py target/debug/retrofit.exe

On Unix omit the .exe suffix. Running the Python script alone computes the independent reference. The Rust trace reports modeled incremental IT demand in kW every 10 ms, with a zero baseline outside job execution. Each job repeats 120 ms at 100 kW and 80 ms at 40 kW for 50 periods. Start offsets in milliseconds are 0, 20, 50, 70, 100, 120, 150 and 170. The entire batch finishes 170 ms later.

| Mode | Peak kW | Interior peak-to-peak kW | Max sampled ramp kW/s | Energy kWh |
| --- | ---: | ---: | ---: | ---: |
| Simultaneous | 800 | 480 | 80000 | 1.689 |
| Staggered | 620 | 60 | 10000 | 1.689 |

Interior spans 210 through 10000 ms inclusive, when all jobs are running. Peak, maximum absolute ramp and energy include startup and shutdown. Rust and Python matched on 1022 samples. No energy saving is implied. Identical repeat periods favor staggering. Phase drift, a shared barrier, a single dominant job or different deadlines can erase the benefit. The model omits UPS dynamics, cooling demand and grid response. It measures load variation and cannot diagnose electrical resonance.

For a site study, compare time-aligned job boundaries and measured rack input power, recording sample bandwidth, gaps, permitted start delays and synchronization groups. Test variable phase lengths and failure cases offline before evaluating any scheduling changes. No hardware connections are implemented.

## Separate autoscaling experiment

Offline Rust experiment for reviewing AI server capacity changes. Use synthetic data only. This package has no clinical function, patient data support, live device driver, actuator output or deployment integration.

![System interfaces](docs/interfaces.svg)

## Run

From the project directory with stable Rust and Python 3 installed, run

    cargo test
    cargo build
    cargo run -- kits/load.csv
    python evaluate.py

On Windows you can also pass the executable path to evaluate.py. Output rows go to stdout and summary counts go to stderr. The program validates the entire file before emitting rows. Use small local captures because the reader holds the full input in memory.

## Replay kits

| Kit | Header | Second field |
| --- | --- | --- |
| Decimal export | tick,load_pct | Whole percent 0 through 100 |
| Legacy word export | tick,word_hex | Four hex digits, most significant first, 003C represents 60 percent |

Use UTF-8, one sample per line, consecutive ticks starting at zero and a fixed sampling interval. Both example files describe the same 40 samples. A word represents an already exported value. No transport framing, register addresses or vendor protocol are assumed.

To qualify another export, document vendor, model, firmware, signal unit, scale, byte order, missing-value codes and sample period. Add a decoder and a golden capture with expected engineering units. Test gaps, stale values, invalid ranges and device restart. Never treat missing data as zero. Keep unrelated signals such as RPM out of this percent channel.

## Interpretation

The baseline proposes one step up above 60 percent and one down below 60. The experimental policy initializes its exponential moving average with the first sample and gives each later measurement 25 percent weight. Three consecutive averages above 75 or below 45 produce a review recommendation. Five subsequent samples are excluded from the streak while smoothing continues. These are illustrative parameters. A positive delta means consider adding capacity and a negative delta means consider removing capacity.

A separate online model learns the average next load following each ten-point bin. Until a bin has history it predicts the current load. This is a narrow statistical predictor with no agency or general intelligence. It resets on each replay. On the bundled trace, the predictor has 3.31 percentage points of mean absolute error versus 3.10 for repeating the last observation. The simpler baseline wins.

Fewer recommendations can hide slow response. This trace has no feedback from actions, provisioning delays, queue depth, latency budget or failure model. It cannot establish closed-loop stability. Evaluate those factors with representative traces before considering a server integration.

## Hardware scope

The drawing shows information flow. Wiring, isolation components, power ratings, connectors, mechanical tolerances and mounting details remain unspecified. Obtain vendor interface documents, enclosure dimensions and time-aligned measurements before designing a physical kit. Electrical ripple, vibration and workload cycling require different measurements. The replay kits address only workload cycling.

