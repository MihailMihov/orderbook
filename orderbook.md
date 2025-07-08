## Challenge: High-Performance Order Book

### Background  
Build a component that represent an orderbook and consumes events from binance book depth stream. 
https://developers.binance.com/docs/binance-spot-api-docs

### Objectives  
- The solution needs to handle updates correctly
- Maintain all levels in order for both sides  
- Maintain best price for both sides
- Solution should handle different book sizes well
- The code should be heavily optimized for latency and memory usage

### Requirements  
- Test suite for correctness  
- Benchmarks that measure throughput, memory consumptions and other relevant metrics
- Clear instructions on how to build and run set benchmarks

### Tips
1. **Make sure to explicitly outline in great detail how you compared and selected optimisation strategies and data structures**.  
1. Benchmarks and tests can be crafted around the happy path - a snapshot followed by updates without gaps in sequence number
1. Rust and other low level languages are a plus

Bonus: Live running example with connection handling, snapshot sync and error handling on missed sequence numbers

### Sample Event Formats
```json
// Initial snapshot
{
  "bids": [["100000.0","3.14"],["99990.0","1.0"]],
  "asks": [["100010.0","5.0"],["1000020","15.0"]]
}

// Example update
{
  "e": "depthUpdate",
  "s": "BTCUSDT",
  "b": [["100000.0","5.2"]],
  "a": [["100010.0","0"]]
}
