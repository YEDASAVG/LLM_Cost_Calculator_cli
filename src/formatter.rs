use crate::model::ModelPricing;

pub fn display_single_result(model: &ModelPricing, input_tokens: usize, output_tokens: usize, requests: usize, input_cost: f64, output_cost: f64, total_cost: f64, batch_cost: f64) {
    println!("\n=== LLM cost calculator ===\n");

    println!("Model: {}", model.name);

    println!("Input Tokens: {} -> ${:.4}", input_tokens, input_cost);
    println!("Output Tokens: {} -> ${:.4}", output_tokens, output_cost);

    println!("─────────────────────────────");

    println!("Cost per requests: ${:.4}", total_cost);
    println!("Total requests: {}", requests);

    println!("─────────────────────────────");
    println!("Total cost: ${:.2}", batch_cost);
}