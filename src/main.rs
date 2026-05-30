mod analyzer_load_all;
mod analyzer_stream;

fn main() {
    let file_path = "./python/large_log_test.csv";

    println!("Analyzing with full load...");
    analyzer_load_all::analyze_all_load(file_path);

    println!("\nAnalyzing with streaming...");
    analyzer_stream::analyze_all_streaming(file_path);
}
