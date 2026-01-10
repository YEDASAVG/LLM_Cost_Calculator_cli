pub struct ModelPricing {
    pub name: String,
    pub input_price: f64, // per 1M tokens
    pub output_price: f64,  // per 1M tokens
    pub context_window: usize,
}

pub fn get_models() -> Vec<ModelPricing> {
    vec![
        ModelPricing {
            name: "gpt-4".to_string(),
            input_price: 30.00,
            output_price: 60.00,
            context_window: 8192,
            
        },
        ModelPricing {
            name: "gpt-4-turbo".to_string(),
            input_price: 10.00,
            output_price: 30.00,
            context_window: 128000,
            
        },
        ModelPricing {
            name: "gpt-3.5-turbo".to_string(),
            input_price: 0.50,
            output_price: 1.50,
            context_window: 16385,
            
        },
        ModelPricing {
            name: "claude-3-opus".to_string(),
            input_price: 15.00,
            output_price: 75.00,
            context_window: 200000,
            
        },
        ModelPricing {
            name: "claude-3-sonnet".to_string(),
            input_price: 3.00,
            output_price: 15.00,
            context_window: 200000,
            
        },
        ModelPricing {
            name: "claude-3-haiku".to_string(),
            input_price: 0.25,
            output_price: 1.25,
            context_window: 200000,
            
        },
    ]
}

pub fn find_model(name: &str) -> Option<ModelPricing> {
    get_models().into_iter().find(|model: &ModelPricing| model.name == name)
}

#[cfg(test)]

mod tests {
    use super::*;

    #[test]
    fn test_find_exisiting_model() {
        let result = find_model("gpt-4");

        assert!(result.is_some()); // check if model exist or not
        let model = result.unwrap();
        assert_eq!(model.name, "gpt-4"); // check if model name is right or not
        assert_eq!(model.input_price, 30.0); // check if model price is correct or not
        assert_eq!(model.context_window, 8192);
    }

    #[test]
    fn test_find_non_exisiting_model() {
        let result = find_model("fake-model");

        assert!(result.is_none()); //should not find fake model that way it will be successful
    }
}