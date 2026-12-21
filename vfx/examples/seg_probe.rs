// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Load an ONNX segmentation model, show its inputs and outputs, and time it
//! (a debugging aid): `cargo run --release -p ost-vfx --example seg_probe --
//! model.onnx [N H W C | N C H W]`.
use std::time::Instant;
use tract_onnx::prelude::*;

fn main() -> TractResult<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let model = tract_onnx::onnx()
        .with_ignore_output_shapes(true)
        .with_ignore_value_info(true)
        .model_for_path(&args[0])?;
    for (i, o) in model.input_outlets()?.iter().enumerate() {
        println!(
            "input {i}: {:?} {:?}",
            model.node(o.node).name,
            model.outlet_fact(*o)?
        );
    }
    for (i, o) in model.output_outlets()?.iter().enumerate() {
        println!(
            "output {i}: {:?} {:?}",
            model.node(o.node).name,
            model.outlet_fact(*o)?
        );
    }
    if args.len() < 5 {
        return Ok(());
    }
    let shape: Vec<usize> = args[1..5].iter().map(|s| s.parse().unwrap()).collect();
    let model = model
        .with_input_fact(0, f32::fact(&shape).into())?
        .into_optimized()?
        .into_runnable()?;
    let n: usize = shape.iter().product();
    let input: Tensor = tract_ndarray::Array::from_shape_vec(shape.clone(), vec![0.5f32; n])?
        .into_dyn()
        .into();
    let _ = model.run(tvec!(input.clone().into()))?;
    let t = Instant::now();
    let mut out = None;
    for _ in 0..50 {
        out = Some(model.run(tvec!(input.clone().into()))?);
    }
    println!("{:.2} ms a run", t.elapsed().as_secs_f64() * 1000.0 / 50.0);
    for o in out.unwrap().iter() {
        println!("out shape {:?}", o.shape());
    }
    Ok(())
}
