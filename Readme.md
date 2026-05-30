# Sample Code for Rust vs Python Performance Comparison

- [1. Usage](#1-usage)
  - [1.1. Generate Data for Measurement](#11-generate-data-for-measurement)
  - [1.2. Measure the Performance of the Python Analysis Program](#12-measure-the-performance-of-the-python-analysis-program)
  - [1.3. Measure the Performance of the Rust Analysis Program](#13-measure-the-performance-of-the-rust-analysis-program)
- [2. Summary of Measurement Results](#2-summary-of-measurement-results)

## 1. Usage

### 1.1. Generate Data for Measurement

Set up a Python virtual environment and generate the data to be used for performance measurement.
This only needs to be executed once at the beginning.

The following example assumes a Windows environment. For other operating systems, perform the equivalent steps as appropriate.

If the command succeeds, a CSV file named `large_log_test.csv`, approximately 357 MB in size, will be generated.
This is a large dataset consisting of 10 columns and 5 million rows.

```bash
$ cd python
$ python -m venv .venv
$ .\.venv\Scripts\activate
$ pip install -r requirements.txt
$ python sample_data_generator.py
100000 rows written...
200000 rows written...
...
4800000 rows written...
4900000 rows written...

```

### 1.2. Measure the Performance of the Python Analysis Program

Run the analysis process with Python and measure the execution time.
Return to the project root before running the following commands.

```bash
$ cd python
$ python analyze.py
========== Analysis Result ==========

Row count:
5000000

...

Detected anomaly count:
296390

Anomaly detection comparison:
true_positive_count : 24767
false_positive_count: 271623
false_negative_count: 0

...

========== Time ==========
CSV read time       : 4.679879 sec
Summary time        : 0.373261 sec
Groupby time        : 1.181436 sec
Anomaly detect time : 0.204125 sec
Total time          : 6.438705 sec

```

### 1.3. Measure the Performance of the Rust Analysis Program

Return to the project root before running the following command.

```bash
$ cargo run --release
...
Analyzing with full load...
========== Analysis Result ==========

Row count:
5000000

...
Detected anomaly count:
296390

...
========== Time ==========
CSV read time       : 2.813385 sec
Summary time        : 0.098087 sec
Groupby time        : 0.855721 sec
Anomaly detect time : 0.092675 sec
Total time          : 3.859869 sec

Analyzing with streaming...
========== Analysis Result ==========

Row count:
5000000

...

Detected anomaly count:
296390

Anomaly detection comparison:
true_positive_count : 24767
false_positive_count: 271623
false_negative_count: 0

...

========== Time ==========
CSV read + summary + groupby + anomaly detect time: 3.209032 sec
Total time                                    : 3.209032 sec
```

Make sure to run the program with a release build. Debug builds do not provide sufficient performance.

The Rust version includes two processing methods: a full load method, which is easier to compare with the Python/pandas version, and a streaming method, which prioritizes memory efficiency.

In the full load method, the entire CSV is first loaded into `Vec<LogRecord>`, and then aggregation, groupby processing, and anomaly detection are measured separately.

In the streaming method, each row of the CSV is read one at a time while aggregation, groupby processing, and anomaly detection are performed simultaneously.
Therefore, its measurement unit differs from that of the Python version and the Rust full load version.
For this reason, the streaming method is used to compare total processing time and memory efficiency.

## 2. Summary of Measurement Results

| Implementation  | Processing Method |     CSV Read |      Summary |      groupby | Anomaly Detection |        Total |
| --------------- | ----------------- | -----------: | -----------: | -----------: | ----------------: | -----------: |
| Python / pandas | full load         | 4.679879 sec | 0.373261 sec | 1.181436 sec |      0.204125 sec | 6.438705 sec |
| Rust            | full load         | 2.813385 sec | 0.098087 sec | 0.855721 sec |      0.092675 sec | 3.859869 sec |
| Rust            | streaming         |            - |            - |            - |                 - | 3.209032 sec |

```text
Python total: 6.438705 sec
Rust full load total: 3.859869 sec
Rust streaming total: 3.209032 sec
```

* The Rust full load version is approximately 1.67 times faster than the Python version.
* The Rust streaming version is approximately 2.04 times faster than the Python version.
