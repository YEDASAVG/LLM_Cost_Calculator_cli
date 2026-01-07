use anyhow::Result;
use clap::Parser;


mod calculator;
mod formatter;
mod model;

#[derive(Parser)]
#[command(name = "llm-cost-calc")]
#[command(about = "Calculate and compare LLM API costs")]

struct Args {
    #[arg(short, long)]
    model: String,

    #[arg(short, long)]
    input: usize,

    #[arg(short, long)]
    output: usize,

    #[arg(short, long, default_value = "1")]
    requests: usize,
}

fn main() -> Result<()> {
    let args = Args::parse();

    let model = model::find_model(&args.model)
        .ok_or_else(|| anyhow::anyhow!("Model '{}' not found", args.model))?;

    let total_tokens = args.input + args.output;
    if total_tokens > model.context_window {
        println!(
            "⚠️  Warning: Total tokens ({}) exceed {} context window ({})",
            total_tokens, model.name, model.context_window
        );
        println!("    This request will likely fail!\n");
    }
    let (input_cost, output_cost, total_cost) =
        calculator::calculate_total_cost(args.input, args.output, &model);

    let batch_cost =
        calculator::calculate_batch_cost(args.input, args.output, args.requests, &model);

    formatter::display_single_result(
        &model,
        args.input,
        args.output,
        args.requests,
        input_cost,
        output_cost,
        total_cost,
        batch_cost,
    );
    Ok(())
}
