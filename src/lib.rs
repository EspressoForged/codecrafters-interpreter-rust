// src/lib.rs

mod error;
mod scanner;
mod token;

// For now, the Runner just orchestrates scanning.
// It will grow as we add more stages.
pub struct Runner {
    had_error: bool,
    // No had_runtime_error needed yet
}

impl Runner {
    pub fn new() -> Self {
        Self { had_error: false }
    }

    pub fn run_tokenize(&mut self, source: &str) {
        let scanner = scanner::Scanner::new(source);
        let (tokens, errors) = scanner.scan_tokens();

        if !errors.is_empty() {
            self.had_error = true;
            for err in errors {
                eprintln!("{}", err);
            }
        }
        
        // Note: The prompt requires printing valid tokens even if errors occurred.
        for token in tokens {
            println!("{}", token);
        }
    }

    // Getter for main.rs to check for exit codes
    pub fn had_error(&self) -> bool {
        self.had_error
    }
    
    // This can be a no-op for now
    pub fn had_runtime_error(&self) -> bool {
        false
    }

    // Stubs for commands we aren't implementing yet
    pub fn run_parse(&mut self, _source: &str) { panic!("Parsing not implemented"); }
    pub fn run_evaluate(&mut self, _source: &str) { panic!("Evaluation not implemented"); }
    pub fn run_file(&mut self, _source: &str) { panic!("Running not implemented"); }
}