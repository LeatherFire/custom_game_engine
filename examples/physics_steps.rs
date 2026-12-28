//! The web probe exports the same function using wasm-bindgen.
use std::io::{Read, Write};
#[path = "support/circuit.rs"]
mod circuit;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let hz = args.next().ok_or("Missing frame rate")?.parse()?;
    let next = args.next();
    if next.as_deref() == Some("lap") {
        let mut doc = String::new();
        std::io::stdin().read_to_string(&mut doc)?;
        let key = args.next().ok_or("Missing car")?;
        let inputs = circuit::lap(&doc, &key, hz)?;
        println!("{}", serde_json::to_string(&inputs)?);
        return Ok(());
    }
    if next.as_deref() == Some("vehicle") {
        let mut line = String::new();
        std::io::stdin().read_to_string(&mut line)?;
        let (doc, inputs) = line.split_once('\n').ok_or("Missing inputs")?;
        let trace =
            luma_engine::vehicle_trace(doc, &args.next().ok_or("Missing key")?, hz, inputs)?;
        println!("{trace}");
        return Ok(());
    }
    let shift = match next.as_deref() {
        Some("0") => false,
        Some("1") => true,
        _ => return Err("Expected shift flag 0 or 1".into()),
    };
    let mut bytes = Vec::new();
    std::io::stdin().read_to_end(&mut bytes)?;
    if !bytes.len().is_multiple_of(4) {
        return Err("Incomplete packet".into());
    }
    let packet: Vec<_> = bytes
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
        .collect();
    let trace = luma_engine::physics_trace(&packet, hz, shift)?;
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for value in trace {
        out.write_all(&value.to_le_bytes())?;
    }
    out.flush()?;
    Ok(())
}
