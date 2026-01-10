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


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_cost() {
        let tokens = 2000;
        let price = 30.0;
        let result = calculate_cost(tokens, price);

        assert_eq!(result, 0.06);
    }

    #[test]
    fn test_calculate_total_cost() {
        let model = ModelPricing {
            name: "test-model".to_string(),
            input_price: 10.0,
            output_price: 20.0,
            context_window: 8192,
        };

        let (input, output, total) = calculate_total_cost(1000, 5000, &model);

        
        assert_eq!(input, 0.01);
        assert_eq!(output, 0.10);
        assert_eq!(total, 0.11);
    }
}