use crate::ast::{Expr, Stmt};
use crate::error::ParseError;
use crate::token::{LiteralValue, Token, TokenType};

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, current: 0 }
    }

    pub fn parse_statements(&mut self) -> Result<Vec<Stmt>, ParseError> {
        let mut statements = Vec::new();
        while !self.is_at_end() {
            statements.push(self.declaration()?);
        }
        Ok(statements)
    }

    pub fn parse_expression(&mut self) -> Result<Expr, ParseError> {
        self.expression()
    }

    // Grammar Rules (Statements)

    fn declaration(&mut self) -> Result<Stmt, ParseError> {
        if self.match_types(&[TokenType::Var]) {
            self.var_declaration()
        } else {
            self.statement()
        }
    }

    fn statement(&mut self) -> Result<Stmt, ParseError> {
        if self.match_types(&[TokenType::For]) { self.for_statement() }
        else if self.match_types(&[TokenType::If]) { self.if_statement() }
        else if self.match_types(&[TokenType::Print]) { self.print_statement() }
        else if self.match_types(&[TokenType::While]) { self.while_statement() }
        else if self.match_types(&[TokenType::LeftBrace]) { Ok(Stmt::Block { statements: self.block()? }) }
        else { self.expression_statement() }
    }

    fn for_statement(&mut self) -> Result<Stmt, ParseError> {
        self.consume(TokenType::LeftParen, "Expect '(' after 'for'.")?;

        let initializer = if self.match_types(&[TokenType::Semicolon]) {
            None
        } else if self.match_types(&[TokenType::Var]) {
            Some(self.var_declaration()?)
        } else {
            Some(self.expression_statement()?)
        };

        let condition = if !self.check(TokenType::Semicolon) {
            self.expression()?
        } else {
            Expr::Literal { value: LiteralValue::Boolean(true) }
        };
        self.consume(TokenType::Semicolon, "Expect ';' after loop condition.")?;

        let increment = if !self.check(TokenType::RightParen) {
            Some(self.expression()?)
        } else {
            None
        };
        self.consume(TokenType::RightParen, "Expect ')' after for clauses.")?;

        let mut body = self.statement()?;

        if let Some(inc) = increment {
            body = Stmt::Block { statements: vec![body, Stmt::Expression(inc)] };
        }

        let while_loop = Stmt::While { condition, body: Box::new(body) };

        if let Some(init) = initializer {
            Ok(Stmt::Block { statements: vec![init, while_loop] })
        } else {
            Ok(while_loop)
        }
    }

    fn if_statement(&mut self) -> Result<Stmt, ParseError> {
        self.consume(TokenType::LeftParen, "Expect '(' after 'if'.")?;
        let condition = self.expression()?;
        self.consume(TokenType::RightParen, "Expect ')' after if condition.")?;

        let then_branch = Box::new(self.statement()?);
        let else_branch = if self.match_types(&[TokenType::Else]) {
            Some(Box::new(self.statement()?))
        } else {
            None
        };

        Ok(Stmt::If { condition, then_branch, else_branch })
    }
    
    fn while_statement(&mut self) -> Result<Stmt, ParseError> {
        self.consume(TokenType::LeftParen, "Expect '(' after 'while'.")?;
        let condition = self.expression()?;
        self.consume(TokenType::RightParen, "Expect ')' after condition.")?;
        let body = Box::new(self.statement()?);

        Ok(Stmt::While { condition, body })
    }

    fn block(&mut self) -> Result<Vec<Stmt>, ParseError> {
        let mut statements = Vec::new();
        while !self.check(TokenType::RightBrace) && !self.is_at_end() {
            statements.push(self.declaration()?);
        }
        self.consume(TokenType::RightBrace, "Expect '}' after block.")?;
        Ok(statements)
    }

    fn print_statement(&mut self) -> Result<Stmt, ParseError> {
        let value = self.expression()?;
        self.consume(TokenType::Semicolon, "Expect ';' after value.")?;
        Ok(Stmt::Print(value))
    }

    fn var_declaration(&mut self) -> Result<Stmt, ParseError> {
        let name = self.consume(TokenType::Identifier, "Expect variable name.")?.clone();
        let initializer = if self.match_types(&[TokenType::Equal]) {
            Some(self.expression()?)
        } else {
            None
        };
        self.consume(TokenType::Semicolon, "Expect ';' after variable declaration.")?;
        Ok(Stmt::Var { name, initializer })
    }
    
    fn expression_statement(&mut self) -> Result<Stmt, ParseError> {
        let expr = self.expression()?;
        self.consume(TokenType::Semicolon, "Expect ';' after expression.")?;
        Ok(Stmt::Expression(expr))
    }
    
    // Grammar Rules (Expressions)
    
    fn expression(&mut self) -> Result<Expr, ParseError> {
        self.assignment()
    }

    fn assignment(&mut self) -> Result<Expr, ParseError> {
        let expr = self.logic_or()?;
        if self.match_types(&[TokenType::Equal]) {
            let equals = self.previous().clone();
            let value = self.assignment()?;
            if let Expr::Variable { name } = expr {
                return Ok(Expr::Assign { name, value: Box::new(value) });
            }
            return Err(ParseError::new(&equals, "Invalid assignment target."));
        }
        Ok(expr)
    }

    fn logic_or(&mut self) -> Result<Expr, ParseError> {
        self.logical_op(Self::logic_and, TokenType::Or)
    }
    
    fn logic_and(&mut self) -> Result<Expr, ParseError> {
        self.logical_op(Self::equality, TokenType::And)
    }

    fn equality(&mut self) -> Result<Expr, ParseError> {
        self.binary_op(Self::comparison, &[TokenType::BangEqual, TokenType::EqualEqual])
    }

    fn comparison(&mut self) -> Result<Expr, ParseError> {
        self.binary_op(Self::term, &[TokenType::Greater, TokenType::GreaterEqual, TokenType::Less, TokenType::LessEqual])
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
            return Ok(Expr::Unary { operator, right: Box::new(right) });
        }
        self.primary()
    }

    fn primary(&mut self) -> Result<Expr, ParseError> {
        if self.match_types(&[TokenType::False]) { return Ok(Expr::Literal { value: LiteralValue::Boolean(false) }); }
        if self.match_types(&[TokenType::True]) { return Ok(Expr::Literal { value: LiteralValue::Boolean(true) }); }
        if self.match_types(&[TokenType::Nil]) { return Ok(Expr::Literal { value: LiteralValue::Null }); }
        if self.match_types(&[TokenType::Number, TokenType::String]) { return Ok(Expr::Literal { value: self.previous().literal.clone() }); }
        if self.match_types(&[TokenType::Identifier]) { return Ok(Expr::Variable { name: self.previous().clone() }); }
        if self.match_types(&[TokenType::LeftParen]) {
            let expr = self.expression()?;
            self.consume(TokenType::RightParen, "Expect ')' after expression.")?;
            return Ok(Expr::Grouping { expression: Box::new(expr) });
        }
        Err(ParseError::new(self.peek(), "Expect expression."))
    }

    // Helpers
    
    fn logical_op(
        &mut self,
        next_rule: fn(&mut Self) -> Result<Expr, ParseError>,
        token_type: TokenType,
    ) -> Result<Expr, ParseError> {
        let mut expr = next_rule(self)?;
        while self.match_types(&[token_type]) {
            let operator = self.previous().clone();
            let right = next_rule(self)?;
            expr = Expr::Logical { left: Box::new(expr), operator, right: Box::new(right) };
        }
        Ok(expr)
    }

    fn binary_op(
        &mut self,
        next_rule: fn(&mut Self) -> Result<Expr, ParseError>,
        types: &[TokenType],
    ) -> Result<Expr, ParseError> {
        let mut expr = next_rule(self)?;
        while self.match_types(types) {
            let operator = self.previous().clone();
            let right = next_rule(self)?;
            expr = Expr::Binary { left: Box::new(expr), operator, right: Box::new(right) };
        }
        Ok(expr)
    }

    fn match_types(&mut self, types: &[TokenType]) -> bool {
        for t in types { if self.check(*t) { self.advance(); return true; } }
        false
    }

    fn consume(&mut self, token_type: TokenType, message: &str) -> Result<&Token, ParseError> {
        if self.check(token_type) { Ok(self.advance()) } else { Err(ParseError::new(self.peek(), message)) }
    }

    fn check(&self, token_type: TokenType) -> bool { !self.is_at_end() && self.peek().token_type == token_type }
    fn advance(&mut self) -> &Token { if !self.is_at_end() { self.current += 1; } self.previous() }
    fn is_at_end(&self) -> bool { self.peek().token_type == TokenType::Eof }
    fn peek(&self) -> &Token { &self.tokens[self.current] }
    fn previous(&self) -> &Token { &self.tokens[self.current - 1] }
}