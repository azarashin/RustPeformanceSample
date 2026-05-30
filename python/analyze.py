import time
from pathlib import Path

import pandas as pd


def analyze_csv(file_path: str) -> None:
    csv_path = Path(file_path)

    if not csv_path.exists():
        raise FileNotFoundError(f"CSV file not found: {csv_path}")

    total_start_time = time.perf_counter()

    # -----------------------------
    # 1. CSV読み込み
    # -----------------------------
    read_start_time = time.perf_counter()

    df = pd.read_csv(csv_path)

    read_end_time = time.perf_counter()

    # -----------------------------
    # 2. 基本集計
    # -----------------------------
    summary_start_time = time.perf_counter()

    row_count = len(df)

    numeric_summary = df[
        [
            "duration_sec",
            "distance_meter",
            "speed_mps",
            "sensor_value",
        ]
    ].agg(
        [
            "count",
            "mean",
            "min",
            "max",
            "std",
        ]
    )

    anomaly_label_count = int(df["is_anomaly"].sum())

    summary_end_time = time.perf_counter()

    # -----------------------------
    # 3. groupby集計
    # -----------------------------
    groupby_start_time = time.perf_counter()

    group_by_user_group = (
        df.groupby("user_group")
        .agg(
            count=("record_id", "count"),
            avg_duration=("duration_sec", "mean"),
            max_duration=("duration_sec", "max"),
            avg_distance=("distance_meter", "mean"),
            avg_speed=("speed_mps", "mean"),
            max_speed=("speed_mps", "max"),
            avg_sensor=("sensor_value", "mean"),
            anomaly_count=("is_anomaly", "sum"),
        )
        .reset_index()
    )

    group_by_area_event = (
        df.groupby(["area", "event_type"])
        .agg(
            count=("record_id", "count"),
            avg_duration=("duration_sec", "mean"),
            max_duration=("duration_sec", "max"),
            avg_speed=("speed_mps", "mean"),
            max_speed=("speed_mps", "max"),
            avg_sensor=("sensor_value", "mean"),
            anomaly_count=("is_anomaly", "sum"),
        )
        .reset_index()
    )

    groupby_end_time = time.perf_counter()

    # -----------------------------
    # 4. 異常値検出
    # -----------------------------
    anomaly_start_time = time.perf_counter()

    detected_anomalies = df[
        (df["speed_mps"] > 30.0)
        | (df["sensor_value"] > 120.0)
        | (df["sensor_value"] < 0.0)
        | (df["duration_sec"] > 5000)
    ]

    detected_anomaly_count = len(detected_anomalies)

    # 生成時の is_anomaly と検出結果を比較するための列
    detected_mask = (
        (df["speed_mps"] > 30.0)
        | (df["sensor_value"] > 120.0)
        | (df["sensor_value"] < 0.0)
        | (df["duration_sec"] > 5000)
    )

    true_positive_count = int(((df["is_anomaly"] == 1) & detected_mask).sum())
    false_positive_count = int(((df["is_anomaly"] == 0) & detected_mask).sum())
    false_negative_count = int(((df["is_anomaly"] == 1) & ~detected_mask).sum())

    anomaly_end_time = time.perf_counter()

    total_end_time = time.perf_counter()

    # -----------------------------
    # 5. 結果表示
    # -----------------------------
    print("========== Analysis Result ==========")

    print()
    print("Row count:")
    print(row_count)

    print()
    print("Numeric summary:")
    print(numeric_summary)

    print()
    print("Anomaly label count:")
    print(anomaly_label_count)

    print()
    print("Group by user_group:")
    print(group_by_user_group)

    print()
    print("Group by area and event_type:")
    print(group_by_area_event)

    print()
    print("Detected anomaly count:")
    print(detected_anomaly_count)

    print()
    print("Anomaly detection comparison:")
    print(f"true_positive_count : {true_positive_count}")
    print(f"false_positive_count: {false_positive_count}")
    print(f"false_negative_count: {false_negative_count}")

    print()
    print("First detected anomalies:")
    print(detected_anomalies.head(10))

    print()
    print("========== Time ==========")
    print(f"CSV read time       : {read_end_time - read_start_time:.6f} sec")
    print(f"Summary time        : {summary_end_time - summary_start_time:.6f} sec")
    print(f"Groupby time        : {groupby_end_time - groupby_start_time:.6f} sec")
    print(f"Anomaly detect time : {anomaly_end_time - anomaly_start_time:.6f} sec")
    print(f"Total time          : {total_end_time - total_start_time:.6f} sec")


def main() -> None:
    analyze_csv("large_log_test.csv")


if __name__ == "__main__":
    main()
