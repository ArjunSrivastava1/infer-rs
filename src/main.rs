use anyhow::Result;
use clap::Parser;
use serde_json::json;
use std::path::Path;

/// Simple ML inference tool - Phase 1: CLI Skeleton
#[derive(Parser, Debug)]
#[command(name = "infer-rs")]
#[command(about = "Simple ML inference tool")]
#[command(version = "0.1.0")]
struct Args {
    /// Path to model file
    #[arg(short, long)]
    model: Option<String>,
    
    /// Input file
    #[arg(short, long)]
    input: Option<String>,
    
    /// Show verbose output
    #[arg(short, long, default_value_t = false)]
    verbose: bool,
    
    /// List example models
    #[arg(short, long, default_value_t = false)]
    examples: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();
    
    println!("🚀 infer-rs v0.1.0");
    println!("📦 CLI Skeleton - ML inference coming soon!");
    
    if args.examples {
        show_examples();
        return Ok(());
    }
    
    // Check if model file exists (if provided)
    if let Some(model) = &args.model {
        if Path::new(model).exists() {
            println!("✅ Model file exists: {}", model);
        } else {
            println!("⚠️  Model file not found: {}", model);
            println!("💡 Download example: https://example.com/model.onnx");
        }
    }
    
    // Check if input file exists (if provided)
    if let Some(input) = &args.input {
        if Path::new(input).exists() {
            println!("✅ Input file exists: {}", input);
            
            // Show file type
            if input.ends_with(".jpg") || input.ends_with(".png") {
                println!("📷 Image file detected");
            } else if input.ends_with(".wav") || input.ends_with(".mp3") {
                println!("🎵 Audio file detected");
            } else if input.ends_with(".txt") {
                println!("📄 Text file detected");
            }
        } else {
            println!("⚠️  Input file not found: {}", input);
        }
    }
    
    if args.verbose {
        println!("\n📊 System Information:");
        println!("   Rust version: {}", env!("CARGO_PKG_VERSION"));
        println!("   OS: {}", std::env::consts::OS);
        println!("   Architecture: {}", std::env::consts::ARCH);
    }
    
    // Show what WOULD happen with ML
    println!("\n🎯 Inference simulation:");
    println!("{}", json!({
        "status": "cli_skeleton_complete",
        "next_step": "add_ml_inference",
        "supported_formats": ["onnx", "tflite"],
        "example_command": "infer-rs --model model.onnx --input image.jpg"
    }));
    
    Ok(())
}

fn show_examples() {
    println!("\n📚 Example commands:");
    println!("  $ infer-rs --model mobilenet.onnx --input cat.jpg");
    println!("  $ infer-rs --model whisper.onnx --input audio.wav");
    println!("  $ infer-rs --model bert.onnx --input text.txt");
    println!("\n📦 Example model URLs:");
    println!("  • SqueezeNet: https://github.com/onnx/models/raw/main/vision/classification/squeezenet/model/squeezenet1.1-7.onnx");
    println!("  • MobileNet: https://github.com/onnx/models/raw/main/vision/classification/mobilenet/model/mobilenetv2-7.onnx");
    println!("  • Whisper tiny: https://huggingface.co/onnx-community/whisper-tiny.en");
}