# Rust vs Python 性能比較用サンプルコード

- [1. 使い方](#1-使い方)
  - [1.1. 計測対象のデータを生成する](#11-計測対象のデータを生成する)
  - [1.2. python 版分析プログラムの性能計測](#12-python-版分析プログラムの性能計測)
  - [1.3. Rust 版分析プログラムの性能計測](#13-rust-版分析プログラムの性能計測)
- [2. 計測結果の概要](#2-計測結果の概要)


## 1. 使い方

### 1.1. 計測対象のデータを生成する

python の仮想環境を構築し、計測対象のデータを生成する。
最初に一度だけ実行すること。

なお、下記はWindows 環境での実行例である。他OSの場合は適宜同等の処理を実施すること。

実行に成功すると、`large_log_test.csv` という357MB程度のCSVファイルが生成される。
これは10列500万行の巨大データである。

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

### 1.2. python 版分析プログラムの性能計測

python で分析処理を実施し、実行にかかった時間を計測する。
プロジェクトルートに戻ってから下記を実行する。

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

### 1.3. Rust 版分析プログラムの性能計測

プロジェクトルートに戻ってから下記を実行する。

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

release ビルドで実行すること。debug ビルドでは性能が出ない。

Rust 版には、Python/pandas 版と比較しやすい full load 方式と、
メモリ効率を重視した streaming 方式の2種類がある。

full load 方式は、CSVを一度 Vec<LogRecord> に全件読み込んでから、
集計・groupby・異常値検出を個別に計測する。

streaming 方式は、CSVを1行ずつ読み込みながら各処理を同時に行うため、
Python版やRust full load版とは計測単位が異なる。
そのため、総処理時間とメモリ効率の比較に使う。

## 2. 計測結果の概要

| 実装 | 処理方式 | CSV読み込み | 集計 | groupby | 異常検出 | 合計 |
|---|---|---:|---:|---:|---:|---:|
| Python / pandas | full load | 4.679879 sec | 0.373261 sec | 1.181436 sec | 0.204125 sec | 6.438705 sec |
| Rust | full load | 2.813385 sec | 0.098087 sec | 0.855721 sec | 0.092675 sec | 3.859869 sec |
| Rust | streaming | - | - | - | - | 3.209032 sec |

```
Python total: 6.438705 sec
Rust full load total: 3.859869 sec
Rust streaming total: 3.209032 sec
```

- Rust full load版はPython版に対しておおよそ 1.67倍速い。
- Rust streaming版はPython版に対しておおよそ 2.04倍速い。