use crate::model::ModelPricing;

pub fn calculate_cost(tokens: usize, price: f64) -> f64 {
    (tokens as f64 / 1_000_000.0) * price 
}

pub fn calculate_total_cost(input_tokens: usize, output_tokens: usize, model: &ModelPricing) -> (f64, f64, f64) {
    let input_cost = calculate_cost(input_tokens, model.input_price);
    let output_cost = calculate_cost(output_tokens, model.output_price);
    let total_cost = input_cost + output_cost;
    (input_cost, output_cost, total_cost)
}

pub fn calculate_batch_cost(input_tokens: usize, output_tokens: usize, requests: usize, model: &ModelPricing) -> f64 {
    let (_, _, total_cost) = calculate_total_cost(input_tokens, output_tokens, model);

    let batch_cost = requests as f64 * total_cost ;
    batch_cost

}