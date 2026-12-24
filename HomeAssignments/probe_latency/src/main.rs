const ONE_THOUSAND_MILLISECONDS: u32 =  1000;
const THREE_THOUSAND_MILLISECONDS: u32 = 3000;

fn main() {
    let  input_seconds = 3100;
    let (seconds, status) = probe_latency(input_seconds);
    println!("Seconds: {seconds}, Status: {status}");
}

fn probe_latency (milliseconds : u32) -> (f64, char)
{
    let status = match milliseconds {
        u32::MIN..ONE_THOUSAND_MILLISECONDS => 'N',
        ONE_THOUSAND_MILLISECONDS..THREE_THOUSAND_MILLISECONDS => 'W',
        THREE_THOUSAND_MILLISECONDS..=u32::MAX => 'T',
    };

    let milliseconds : f64 = f64::from(milliseconds) / 1000.0;
    (milliseconds, status)
}