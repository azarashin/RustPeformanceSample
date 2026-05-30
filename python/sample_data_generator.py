import csv
import random
from datetime import datetime, timedelta
from pathlib import Path


def generate_large_log_csv(file_path: str, row_count: int) -> None:
    output_path = Path(file_path)

    random.seed(42)

    start_time = datetime(2026, 1, 1, 0, 0, 0)

    user_groups = ["A", "B", "C", "D", "E"]
    areas = ["tokyo", "osaka", "fukuoka", "nagoya", "sapporo"]
    event_types = ["enter", "exit", "move", "stay"]

    with output_path.open("w", newline="", encoding="utf-8") as file:
        writer = csv.writer(file)

        # 10列
        writer.writerow([
            "record_id",
            "timestamp",
            "user_group",
            "area",
            "event_type",
            "duration_sec",
            "distance_meter",
            "speed_mps",
            "sensor_value",
            "is_anomaly",
        ])

        for i in range(row_count):
            timestamp = start_time + timedelta(seconds=i)

            user_group = random.choice(user_groups)
            area = random.choice(areas)
            event_type = random.choice(event_types)

            duration_sec = random.randint(1, 600)
            distance_meter = random.uniform(0.0, 2000.0)

            if duration_sec > 0:
                speed_mps = distance_meter / duration_sec
            else:
                speed_mps = 0.0

            sensor_value = random.gauss(50.0, 10.0)

            is_anomaly = 0

            # 約0.5%の行に異常値を混ぜる
            if random.random() < 0.005:
                anomaly_type = random.choice(["speed", "sensor_high", "sensor_low", "duration"])

                if anomaly_type == "speed":
                    speed_mps = random.uniform(50.0, 150.0)
                elif anomaly_type == "sensor_high":
                    sensor_value = random.uniform(150.0, 300.0)
                elif anomaly_type == "sensor_low":
                    sensor_value = random.uniform(-100.0, -20.0)
                elif anomaly_type == "duration":
                    duration_sec = random.randint(10_000, 50_000)

                is_anomaly = 1

            writer.writerow([
                i,
                timestamp.isoformat(),
                user_group,
                area,
                event_type,
                duration_sec,
                round(distance_meter, 3),
                round(speed_mps, 6),
                round(sensor_value, 3),
                is_anomaly,
            ])

            if i > 0 and i % 100_000 == 0:
                print(f"{i} rows written...")


def main() -> None:
    generate_large_log_csv(
        file_path="large_log_test.csv",
        row_count=5_000_000,
    )

    print("CSV generation completed.")


if __name__ == "__main__":
    main()
