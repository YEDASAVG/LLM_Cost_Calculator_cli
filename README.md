# LLM Cost Calculator

A command-line tool built in Rust to calculate and compare API costs for various Large Language Model (LLM) providers including OpenAI and Anthropic.

## Features

- 💰 Calculate costs for input and output tokens
- 🔄 Support for batch request cost estimation
- ⚠️ Context window validation
- 🎯 Multiple model support (GPT-4, GPT-3.5, Claude 3 family)
- 📊 Clean, formatted output

## Installation

### Prerequisites

- Rust 1.70 or higher
- Cargo (comes with Rust)

### Build from Source

```bash
# Clone the repository
git clone <repository-url>
cd llm_cost_calculator

# Build the project
cargo build --release

# The binary will be available at target/release/llm_cost_calculator
```

## Usage

### Basic Command

```bash
cargo run -- --model <MODEL_NAME> --input <INPUT_TOKENS> --output <OUTPUT_TOKENS>
```

### Options

- `-m, --model <MODEL>` - Model name (required)
- `-i, --input <TOKENS>` - Number of input tokens (required)
- `-o, --output <TOKENS>` - Number of output tokens (required)
- `-r, --requests <COUNT>` - Number of requests (default: 1)

### Examples

**Calculate cost for a single GPT-4 request:**
```bash
cargo run -- --model gpt-4 --input 1000 --output 500
```

**Calculate cost for Claude 3 Sonnet:**
```bash
cargo run -- --model claude-3-sonnet --input 1000 --output 500
```

**Calculate batch costs for multiple requests:**
```bash
cargo run -- --model gpt-4-turbo --input 1000 --output 500 --requests 100
```

**Using the release binary:**
```bash
./target/release/llm_cost_calculator --model gpt-3.5-turbo --input 500 --output 200
```

## Supported Models

### OpenAI Models

| Model | Input Price (per 1M tokens) | Output Price (per 1M tokens) | Context Window |
|-------|----------------------------|------------------------------|----------------|
| gpt-4 | $30.00 | $60.00 | 8,192 |
| gpt-4-turbo | $10.00 | $30.00 | 128,000 |
| gpt-3.5-turbo | $0.50 | $1.50 | 16,385 |

### Anthropic Claude Models

| Model | Input Price (per 1M tokens) | Output Price (per 1M tokens) | Context Window |
|-------|----------------------------|------------------------------|----------------|
| claude-3-opus | $15.00 | $75.00 | 200,000 |
| claude-3-sonnet | $3.00 | $15.00 | 200,000 |
| claude-3-haiku | $0.25 | $1.25 | 200,000 |

## Example Output

```
=== LLM cost calculator ===

Model: claude-3-sonnet
Input Tokens: 1000 -> $0.0030
Output Tokens: 500 -> $0.0075
─────────────────────────────
Cost per requests: $0.0105
Total requests: 1
─────────────────────────────
Total cost: $0.01
```

## Project Structure

```
llm_cost_calculator/
├── src/
│   ├── main.rs          # CLI entry point and argument parsing
│   ├── model.rs         # Model definitions and pricing data
│   ├── calculator.rs    # Cost calculation logic
│   └── formatter.rs     # Output formatting
├── Cargo.toml           # Project dependencies
└── README.md            # This file
```

## Dependencies

- `clap` - Command-line argument parsing
- `anyhow` - Error handling
- `colored` - Terminal colored output

## Contributing

Contributions are welcome! Feel free to:
- Add more LLM models
- Improve cost calculations
- Enhance output formatting
- Add new features

## License

This project is open source and available under the MIT License.

## Notes

- Prices are based on publicly available pricing as of the build date
- Always verify current pricing on the official provider websites
- Batch cost calculations assume uniform token usage across all requests
- Context window warnings help prevent failed API requests
