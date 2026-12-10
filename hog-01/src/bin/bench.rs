use std::env;
use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;
use std::sync::{Arc, Barrier};
use std::thread;
use std::time::{Duration, Instant};

const ADDRESS: &str = "127.0.0.1:9000";

const REQUEST: &[u8] = b"ADD 1001 200 10\n";
const EXPECTED_PREFIX: &[u8] = b"OK 1001 ";

const WARMUP_COUNT: usize = 1000;

struct WorkerResult {
    samples: Vec<u64>,
    started: Instant,
    finished: Instant,
}

// 完成一次 Request / Response 交互
fn round_trip(
    reader: &mut BufReader<TcpStream>,
    response: &mut Vec<u8>,
) -> io::Result<()> {
    // 通过同一连接写入请求
    reader.get_mut().write_all(REQUEST)?;

    // 复用响应缓冲区，避免每次请求重新分配 Vec
    response.clear();

    // 读取至 '\n'，得到完整的一条响应
    let n = reader.read_until(b'\n', response)?;

    if n == 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "server disconnected",
        ));
    }

    let seq = response
        .strip_prefix(EXPECTED_PREFIX)
        .and_then(|bytes| bytes.strip_suffix(b"\n"))
        .and_then(|bytes| std::str::from_utf8(bytes).ok())
        .and_then(|text| text.parse::<u64>().ok());

    if !matches!(seq, Some(value) if value > 0) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "unexpected response",
        ));
    }

    Ok(())
}

// 创建连接并执行预热
fn prepare_connection() -> io::Result<BufReader<TcpStream>> {
    let stream = TcpStream::connect(ADDRESS)?;

    // 关闭 Nagle 算法，减少小消息的发送等待
    stream.set_nodelay(true)?;

    let mut reader = BufReader::new(stream);
    let mut response = Vec::with_capacity(64);

    for _ in 0..WARMUP_COUNT {
        round_trip(&mut reader, &mut response)?;
    }

    Ok(reader)
}

// 工作线程：对一个连接连续发送请求
fn run_worker(
    mut reader: BufReader<TcpStream>,
    request_count: usize,
    barrier: Arc<Barrier>,
) -> io::Result<WorkerResult> {
    let mut response = Vec::with_capacity(64);
    let mut samples = Vec::with_capacity(request_count);

    // 等待所有 Worker 准备完毕
    barrier.wait();

    let started = Instant::now();

    for _ in 0..request_count {
        let request_start = Instant::now();

        round_trip(&mut reader, &mut response)?;

        let latency_ns = request_start.elapsed().as_nanos();

        samples.push(
            u64::try_from(latency_ns).expect("latency overflow")
        );
    }

    let finished = Instant::now();

    Ok(WorkerResult {
        samples,
        started,
        finished,
    })
}

// Nearest Rank 百分位数
fn percentile(sorted: &[u64], p: f64) -> u64 {
    let rank = (sorted.len() as f64 * p / 100.0).ceil() as usize;
    let index = rank.saturating_sub(1).min(sorted.len() - 1);

    sorted[index]
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 命令行：
    // bench [connections] [requests_per_connection]
    let connections: usize = env::args()
        .nth(1)
        .unwrap_or_else(|| "1".to_string())
        .parse()?;

    let requests_per_connection: usize = env::args()
        .nth(2)
        .unwrap_or_else(|| "100000".to_string())
        .parse()?;

    if connections == 0 || requests_per_connection == 0 {
        return Err("connections and requests must be positive".into());
    }

    println!("connections = {connections}");
    println!("requests per connection = {requests_per_connection}");
    println!("warmup per connection = {WARMUP_COUNT}");

    // 先建立全部连接并预热，避免把建连耗时计入正式测试
    let mut readers = Vec::with_capacity(connections);

    for _ in 0..connections {
        readers.push(prepare_connection()?);
    }

    // +1 是 Main Thread，也参与同步
    let barrier = Arc::new(Barrier::new(connections + 1));
    let mut handles = Vec::with_capacity(connections);

    for reader in readers {
        let worker_barrier = Arc::clone(&barrier);

        let handle = thread::spawn(move || {
            run_worker(
                reader,
                requests_per_connection,
                worker_barrier,
            )
        });

        handles.push(handle);
    }

    // 同时释放所有工作线程，正式开始测试
    barrier.wait();

    let mut all_samples = Vec::new();
    let mut earliest_start: Option<Instant> = None;
    let mut latest_finish: Option<Instant> = None;

    for handle in handles {
        let worker_result = handle.join().expect("worker panicked")?;

        earliest_start = Some(match earliest_start {
            Some(value) => value.min(worker_result.started),
            None => worker_result.started,
        });

        latest_finish = Some(match latest_finish {
            Some(value) => value.max(worker_result.finished),
            None => worker_result.finished,
        });

        all_samples.extend(worker_result.samples);
    }

    let elapsed: Duration =
        latest_finish.unwrap().duration_since(earliest_start.unwrap());

    let total = all_samples.len();
    let throughput = total as f64 / elapsed.as_secs_f64();

    // 排序后计算延迟分位数
    all_samples.sort_unstable();

    let sum: u128 = all_samples.iter()
        .map(|&value| value as u128)
        .sum();

    let avg = sum as f64 / total as f64;

    println!();
    println!("========== Benchmark ==========");
    println!("total requests = {total}");
    println!("elapsed = {:.3} s", elapsed.as_secs_f64());
    println!("throughput = {:.0} req/s", throughput);

    println!();
    println!("min   = {} ns", all_samples[0]);
    println!("avg   = {:.0} ns", avg);
    println!("p50   = {} ns", percentile(&all_samples, 50.0));
    println!("p95   = {} ns", percentile(&all_samples, 95.0));
    println!("p99   = {} ns", percentile(&all_samples, 99.0));
    println!("p99.9 = {} ns", percentile(&all_samples, 99.9));
    println!("max   = {} ns", all_samples[total - 1]);

    Ok(())
}
