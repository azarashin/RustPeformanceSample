use serde::Deserialize;
use std::collections::HashMap;
use std::error::Error;
use std::path::Path;
use std::time::Instant;

#[derive(Debug, Deserialize)]
struct LogRecord {
    record_id: u64,
    timestamp: String,
    user_group: String,
    area: String,
    event_type: String,
    duration_sec: f64,
    distance_meter: f64,
    speed_mps: f64,
    sensor_value: f64,
    is_anomaly: u8,
}

#[derive(Debug, Clone)]
struct NumericStats {
    count: u64,
    sum: f64,
    min: f64,
    max: f64,
    sum_squares: f64,
}

impl NumericStats {
    fn new() -> Self {
        Self {
            count: 0,
            sum: 0.0,
            min: f64::INFINITY,
            max: f64::NEG_INFINITY,
            sum_squares: 0.0,
        }
    }

    fn add(&mut self, value: f64) {
        self.count += 1;
        self.sum += value;
        self.sum_squares += value * value;

        if value < self.min {
            self.min = value;
        }

        if value > self.max {
            self.max = value;
        }
    }

    fn mean(&self) -> f64 {
        if self.count == 0 {
            return 0.0;
        }

        self.sum / self.count as f64
    }

    fn std_dev(&self) -> f64 {
        if self.count <= 1 {
            return 0.0;
        }

        let mean = self.mean();
        let variance = (self.sum_squares / self.count as f64) - (mean * mean);

        variance.sqrt()
    }
}

#[derive(Debug, Clone)]
struct GroupStats {
    count: u64,
    duration_sum: f64,
    duration_max: f64,
    distance_sum: f64,
    speed_sum: f64,
    speed_max: f64,
    sensor_sum: f64,
    anomaly_count: u64,
}

impl GroupStats {
    fn new() -> Self {
        Self {
            count: 0,
            duration_sum: 0.0,
            duration_max: f64::NEG_INFINITY,
            distance_sum: 0.0,
            speed_sum: 0.0,
            speed_max: f64::NEG_INFINITY,
            sensor_sum: 0.0,
            anomaly_count: 0,
        }
    }

    fn add(&mut self, record: &LogRecord) {
        self.count += 1;
        self.duration_sum += record.duration_sec;
        self.distance_sum += record.distance_meter;
        self.speed_sum += record.speed_mps;
        self.sensor_sum += record.sensor_value;
        self.anomaly_count += record.is_anomaly as u64;

        if record.duration_sec > self.duration_max {
            self.duration_max = record.duration_sec;
        }

        if record.speed_mps > self.speed_max {
            self.speed_max = record.speed_mps;
        }
    }

    fn avg_duration(&self) -> f64 {
        self.duration_sum / self.count as f64
    }

    fn avg_distance(&self) -> f64 {
        self.distance_sum / self.count as f64
    }

    fn avg_speed(&self) -> f64 {
        self.speed_sum / self.count as f64
    }

    fn avg_sensor(&self) -> f64 {
        self.sensor_sum / self.count as f64
    }
}

#[derive(Debug)]
struct AnalysisResult {
    row_count: u64,

    duration_stats: NumericStats,
    distance_stats: NumericStats,
    speed_stats: NumericStats,
    sensor_stats: NumericStats,

    anomaly_label_count: u64,

    group_by_user_group: HashMap<String, GroupStats>,
    group_by_area_event: HashMap<(String, String), GroupStats>,

    detected_anomaly_count: u64,
    true_positive_count: u64,
    false_positive_count: u64,
    false_negative_count: u64,

    first_detected_anomalies: Vec<LogRecord>,
}

impl AnalysisResult {
    fn new() -> Self {
        Self {
            row_count: 0,

            duration_stats: NumericStats::new(),
            distance_stats: NumericStats::new(),
            speed_stats: NumericStats::new(),
            sensor_stats: NumericStats::new(),

            anomaly_label_count: 0,

            group_by_user_group: HashMap::new(),
            group_by_area_event: HashMap::new(),

            detected_anomaly_count: 0,
            true_positive_count: 0,
            false_positive_count: 0,
            false_negative_count: 0,

            first_detected_anomalies: Vec::new(),
        }
    }
}

fn is_detected_anomaly(record: &LogRecord) -> bool {
    record.speed_mps > 30.0
        || record.sensor_value > 120.0
        || record.sensor_value < 0.0
        || record.duration_sec > 5000.0
}

fn analyze_csv(file_path: &str) -> Result<(), Box<dyn Error>> {
    if !Path::new(file_path).exists() {
        return Err(format!("CSV file not found: {}", file_path).into());
    }

    let total_start = Instant::now();

    // Rust版では pandas のように DataFrame 全体を一度メモリに持たず、
    // CSVを1行ずつ読みながら集計する。
    let read_and_analyze_start = Instant::now();

    let mut reader = csv::Reader::from_path(file_path)?;

    let mut result = AnalysisResult::new();

    for csv_result in reader.deserialize() {
        let record: LogRecord = csv_result?;

        result.row_count += 1;

        // -----------------------------
        // 1. 基本集計
        // -----------------------------
        result.duration_stats.add(record.duration_sec);
        result.distance_stats.add(record.distance_meter);
        result.speed_stats.add(record.speed_mps);
        result.sensor_stats.add(record.sensor_value);

        result.anomaly_label_count += record.is_anomaly as u64;

        // -----------------------------
        // 2. groupby: user_group
        // -----------------------------
        result
            .group_by_user_group
            .entry(record.user_group.clone())
            .or_insert_with(GroupStats::new)
            .add(&record);

        // -----------------------------
        // 3. groupby: area + event_type
        // -----------------------------
        result
            .group_by_area_event
            .entry((record.area.clone(), record.event_type.clone()))
            .or_insert_with(GroupStats::new)
            .add(&record);

        // -----------------------------
        // 4. 異常値検出
        // -----------------------------
        let detected = is_detected_anomaly(&record);
        let actual = record.is_anomaly == 1;

        if detected {
            result.detected_anomaly_count += 1;

            if result.first_detected_anomalies.len() < 10 {
                result.first_detected_anomalies.push(record);
                continue;
            }
        }

        if detected && actual {
            result.true_positive_count += 1;
        } else if detected && !actual {
            result.false_positive_count += 1;
        } else if !detected && actual {
            result.false_negative_count += 1;
        }
    }

    let read_and_analyze_elapsed = read_and_analyze_start.elapsed();
    let total_elapsed = total_start.elapsed();

    print_result(&result);

    println!();
    println!("========== Time ==========");
    println!(
        "CSV read + summary + groupby + anomaly detect time: {:.6} sec",
        read_and_analyze_elapsed.as_secs_f64()
    );
    println!("Total time                                    : {:.6} sec", total_elapsed.as_secs_f64());

    Ok(())
}

fn print_result(result: &AnalysisResult) {
    println!("========== Analysis Result ==========");

    println!();
    println!("Row count:");
    println!("{}", result.row_count);

    println!();
    println!("Numeric summary:");
    print_numeric_summary("duration_sec", &result.duration_stats);
    print_numeric_summary("distance_meter", &result.distance_stats);
    print_numeric_summary("speed_mps", &result.speed_stats);
    print_numeric_summary("sensor_value", &result.sensor_stats);

    println!();
    println!("Anomaly label count:");
    println!("{}", result.anomaly_label_count);

    println!();
    println!("Group by user_group:");
    print_group_by_user_group(&result.group_by_user_group);

    println!();
    println!("Group by area and event_type:");
    print_group_by_area_event(&result.group_by_area_event);

    println!();
    println!("Detected anomaly count:");
    println!("{}", result.detected_anomaly_count);

    println!();
    println!("Anomaly detection comparison:");
    println!("true_positive_count : {}", result.true_positive_count);
    println!("false_positive_count: {}", result.false_positive_count);
    println!("false_negative_count: {}", result.false_negative_count);

    println!();
    println!("First detected anomalies:");
    for record in &result.first_detected_anomalies {
        println!("{:?}", record);
    }
}

fn print_numeric_summary(name: &str, stats: &NumericStats) {
    println!(
        "{}: count={}, mean={:.6}, min={:.6}, max={:.6}, std={:.6}",
        name,
        stats.count,
        stats.mean(),
        stats.min,
        stats.max,
        stats.std_dev()
    );
}

fn print_group_by_user_group(group_map: &HashMap<String, GroupStats>) {
    let mut keys: Vec<&String> = group_map.keys().collect();
    keys.sort();

    println!(
        "{:<12} {:>10} {:>15} {:>15} {:>15} {:>15} {:>15} {:>15}",
        "user_group",
        "count",
        "avg_duration",
        "max_duration",
        "avg_distance",
        "avg_speed",
        "max_speed",
        "anomaly_count"
    );

    for key in keys {
        let stats = &group_map[key];

        println!(
            "{:<12} {:>10} {:>15.3} {:>15.3} {:>15.3} {:>15.6} {:>15.6} {:>15}",
            key,
            stats.count,
            stats.avg_duration(),
            stats.duration_max,
            stats.avg_distance(),
            stats.avg_speed(),
            stats.speed_max,
            stats.anomaly_count
        );
    }
}

fn print_group_by_area_event(group_map: &HashMap<(String, String), GroupStats>) {
    let mut keys: Vec<&(String, String)> = group_map.keys().collect();

    keys.sort_by(|a, b| {
        let area_order = a.0.cmp(&b.0);

        if area_order == std::cmp::Ordering::Equal {
            return a.1.cmp(&b.1);
        }

        area_order
    });

    println!(
        "{:<12} {:<12} {:>10} {:>15} {:>15} {:>15} {:>15} {:>15}",
        "area",
        "event_type",
        "count",
        "avg_duration",
        "max_duration",
        "avg_speed",
        "max_speed",
        "anomaly_count"
    );

    for key in keys {
        let stats = &group_map[key];

        println!(
            "{:<12} {:<12} {:>10} {:>15.3} {:>15.3} {:>15.6} {:>15.6} {:>15}",
            key.0,
            key.1,
            stats.count,
            stats.avg_duration(),
            stats.duration_max,
            stats.avg_speed(),
            stats.speed_max,
            stats.anomaly_count
        );
    }
}

pub fn analyze_all_streaming(path: &str) {
    if let Err(error) = analyze_csv(path) {
        eprintln!("Error: {}", error);
        std::process::exit(1);
    }
}
