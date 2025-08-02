use crate::ast::Expr;
use crate::error::ParseError;
use crate::token::{LiteralValue, Token, TokenType};

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser {
            tokens,
            current: 0,
        }
    }

    /// The main entry point for the parser.
    /// It tries to parse a single expression and ensures no tokens are left over.
    pub fn parse(&mut self) -> Result<Expr, ParseError> {
        let expr = self.expression()?;
        if !self.is_at_end() {
            // This case can happen if there are extra tokens,
            // like in `1 2`. We can make this error more specific if needed.
            return Err(ParseError::new(self.peek(), "Expect end of expression."));
        }
        Ok(expr)
    }

    // Grammar rule implementations, from lowest to highest precedence.

    fn expression(&mut self) -> Result<Expr, ParseError> {
        self.equality()
    }

    fn equality(&mut self) -> Result<Expr, ParseError> {
        self.binary_op(Self::comparison, &[TokenType::BangEqual, TokenType::EqualEqual])
    }

    fn comparison(&mut self) -> Result<Expr, ParseError> {
        self.binary_op(
            Self::term,
            &[TokenType::Greater, TokenType::GreaterEqual, TokenType::Less, TokenType::LessEqual],
        )
    }

    fn term(&mut self) -> Result<Expr, ParseError> {
        self.binary_op(Self::factor, &[TokenType::Minus, TokenType::Plus])
    }

    fn factor(&mut self) -> Result<Expr, ParseError> {
        self.binary_op(Self::unary, &[TokenType::Slash, TokenType::Star])
    }

    fn unary(&mut self) -> Result<Expr, ParseError> {
        if self.match_types(&[TokenType::Bang, TokenType::Minus]) {
            let operator = self.previous().clone();
            let right = self.unary()?;
            return Ok(Expr::Unary {
                operator,
                right: Box::new(right),
            });
        }
        self.primary()
    }

    fn primary(&mut self) -> Result<Expr, ParseError> {
        if self.match_types(&[TokenType::False]) {
            return Ok(Expr::Literal { value: LiteralValue::Boolean(false) });
        }
        if self.match_types(&[TokenType::True]) {
            return Ok(Expr::Literal { value: LiteralValue::Boolean(true) });
        }
        if self.match_types(&[TokenType::Nil]) {
            return Ok(Expr::Literal { value: LiteralValue::Null });
        }
        if self.match_types(&[TokenType::Number, TokenType::String]) {
            return Ok(Expr::Literal { value: self.previous().literal.clone() });
        }

        if self.match_types(&[TokenType::LeftParen]) {
            let expr = self.expression()?;
            self.consume(TokenType::RightParen, "Expect ')' after expression.")?;
            return Ok(Expr::Grouping { expression: Box::new(expr) });
        }

        Err(ParseError::new(self.peek(), "Expect expression."))
    }

    // Helper method to handle all left-associative binary operators.
    fn binary_op(
        &mut self,
        next_rule: fn(&mut Self) -> Result<Expr, ParseError>,
        types: &[TokenType],
    ) -> Result<Expr, ParseError> {
        let mut expr = next_rule(self)?;

        while self.match_types(types) {
            let operator = self.previous().clone();
            let right = next_rule(self)?;
            expr = Expr::Binary {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    // Helper functions for consuming and checking tokens.

    /// Checks if the current token matches any of the given types.
    /// If so, it consumes the token and returns true.
    fn match_types(&mut self, types: &[TokenType]) -> bool {
        for t in types {
            if self.check(*t) {
                self.advance();
                return true;
            }
        }
        false
    }

    /// Checks if the next token is of the expected type and consumes it.
    /// Returns an error if the token is not what was expected.
    fn consume(&mut self, token_type: TokenType, message: &str) -> Result<&Token, ParseError> {
        if self.check(token_type) {
            Ok(self.advance())
        } else {
            Err(ParseError::new(self.peek(), message))
        }
    }

    /// Checks if the current token is of the given type without consuming it.
    fn check(&self, token_type: TokenType) -> bool {
        !self.is_at_end() && self.peek().token_type == token_type
    }

    /// Consumes and returns the current token.
    fn advance(&mut self) -> &Token {
        if !self.is_at_end() {
            self.current += 1;
        }
        self.previous()
    }

    fn is_at_end(&self) -> bool {
        self.peek().token_type == TokenType::Eof
    }

    /// Returns the current token without consuming it.
    fn peek(&self) -> &Token {
        &self.tokens[self.current]
    }

    /// Returns the previous token.
    fn previous(&self) -> &Token {
        &self.tokens[self.current - 1]
    }
}