//! Calculator state shared by the main view and the panels.

use std::path::Path;

use oxicalc_core::{CalcError, ExactDomain, Expr, FloatDomain, Number, parse};

use crate::config::Config;
use crate::constants;
use crate::format::{err_message, format_number, format_result};
use crate::graph::Graph;
use crate::history::History;
use crate::lists::Lists;
use crate::matrices::Matrices;
use crate::plot::{Curve, Plot};
use crate::storage::Stored;
use crate::variables::Variables;

pub struct Model {
    pub config: Stored<Config>,
    pub variables: Stored<Variables>,
    pub lists: Stored<Lists>,
    pub matrices: Stored<Matrices>,
    pub graph: Stored<Graph>,
    pub plot: Plot,
    pub history: History,
    /// The last finite result, which expressions refer to as `ans`.
    pub ans: Option<Number>,
}

impl Model {
    /// Load the state files in `dir`.
    pub fn load(dir: Option<&Path>) -> Self {
        let graph = Stored::<Graph>::load(dir, "graph.toml");
        Self {
            config: Stored::load(dir, "config.toml"),
            variables: Stored::load(dir, "variables.toml"),
            lists: Stored::load(dir, "lists.toml"),
            matrices: Stored::load(dir, "matrices.toml"),
            plot: Plot::new(graph.window),
            graph,
            history: History::default(),
            ans: None,
        }
    }

    /// Evaluate with the current settings, `ans` and the stored variables.
    pub fn evaluate(&self, expression: &str) -> Result<Number, CalcError> {
        oxicalc_core::evaluate::<ExactDomain>(expression, self.config.evaluation(), &|name| {
            self.value_of(name)
        })
    }

    /// Parse a function of x. Everything else it refers to is filled in now. It is
    /// meant to be evaluated thousands of times, which only floats are fit for.
    pub fn function(&self, expression: &str) -> Result<Expr<f64>, CalcError> {
        let mut function = parse::<FloatDomain>(expression, self.config.max_expression_depth())?;
        let value = |name: &str| self.value_of(name).map(|value| value.to_f64());
        function.bind(&|name| (name != "x").then(|| value(name)).flatten());
        function.check_variables(&|name| name == "x")?;
        Ok(function)
    }

    /// Parse the functions again if anything they depend on has changed.
    pub fn update_plot(&mut self) {
        let settings = self.config.evaluation();
        let functions = &self.graph.functions;
        let sources = (
            functions.clone(),
            settings,
            self.variables.clone(),
            self.ans.clone(),
        );
        if self.plot.is_made_from(&sources) {
            return;
        }
        let curves = functions
            .iter()
            .enumerate()
            .filter(|(_, function)| function.enabled && !function.expression.trim().is_empty())
            .map(|(slot, function)| {
                let parsed = self.function(&function.expression);
                let parsed = parsed.map_err(|error| err_message(&error).to_string());
                Curve::new(slot, parsed, settings.angle)
            })
            .collect();
        self.plot.set_curves(curves, sources);
    }

    fn value_of(&self, name: &str) -> Option<Number> {
        if name == "ans" {
            return self.ans.clone();
        }
        match name.strip_prefix('{').and_then(|n| n.strip_suffix('}')) {
            Some(constant) => constants::value(constant).map(Number::Float),
            None => self.variables.get(name).cloned(),
        }
    }

    /// Evaluate a form field, which must come out as a number in the range of
    /// floats. Exact ones can exceed it.
    pub fn value(&self, expression: &str) -> Result<Number, String> {
        let value = self
            .evaluate(expression)
            .map_err(|error| err_message(&error).to_string())?;
        let nearest = value.to_f64();
        if nearest.is_finite() {
            Ok(value)
        } else {
            Err(self.format(nearest))
        }
    }

    /// [`Model::value`] for numerical methods.
    pub fn number(&self, expression: &str) -> Result<f64, String> {
        self.value(expression).map(|value| value.to_f64())
    }

    /// Render the value of an expression in the configured notation.
    pub fn format_number(&self, value: &Number) -> String {
        let (notation, number_format) = self.config.display();
        format_number(value, notation, number_format)
    }

    /// Render the result of a numerical method in the configured notation.
    pub fn format(&self, value: f64) -> String {
        let (notation, number_format) = self.config.display();
        format_result(value, notation, number_format)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::INPUT_LENGTH_LIMIT;

    fn model() -> Model {
        let mut config = Config::default();
        config.set_limits(usize::MAX, usize::MAX);
        Model {
            config: Stored::in_memory(config),
            variables: Stored::in_memory(Variables::default()),
            lists: Stored::in_memory(Lists::default()),
            matrices: Stored::in_memory(Matrices::default()),
            graph: Stored::in_memory(Graph::default()),
            plot: Plot::default(),
            history: History::default(),
            ans: Some(2.0.into()),
        }
    }

    #[test]
    fn names_resolve_to_ans_and_variables() {
        let mut model = model();
        model.variables.update(|v| {
            v.set("x", 5.0.into());
        });
        assert_eq!(model.number("Ans*X"), Ok(10.0));
        assert_eq!(model.number("y"), Err("ERR: UNDEFINED".into()));
        assert_eq!(model.number("1E300*1E300"), Err("ERR: OVERFLOW".into()));
    }

    #[test]
    fn constants_need_braces_and_multiply_what_is_next_to_them() {
        let mut model = model();
        model.variables.update(|v| {
            v.set("c", 5.0.into());
        });
        assert_eq!(model.number("2{c}"), Ok(599_584_916.0));
        assert_eq!(model.number("{c}c/{c}"), Ok(5.0));
        assert_eq!(model.number("{d360}/{monthly}"), Ok(30.0));
        assert_eq!(model.number("{C}"), Err("ERR: UNDEFINED".into()));
    }

    #[test]
    fn functions_keep_x_free_and_fill_in_the_rest() {
        let mut model = model();
        model.variables.update(|v| {
            v.set("x", 5.0.into());
            v.set("a", 3.0.into());
        });
        let function = model.function("a*X+ans").unwrap();
        let at = |x| function.eval::<FloatDomain>(oxicalc_core::AngleUnit::Rad, &|_| Some(x));
        assert_eq!(at(10.0), Ok(32.0));
        assert!(model.function("x+b").is_err());
    }

    /// The largest limits must not let any input overflow the stack.
    #[test]
    fn longest_inputs_fit_the_stack() {
        let model = model();
        let sum = format!("1{}", "+1".repeat(INPUT_LENGTH_LIMIT / 2 - 1));
        assert_eq!(model.number(&sum), Ok((INPUT_LENGTH_LIMIT / 2) as f64));
        let postfix = format!("1{}", "%".repeat(INPUT_LENGTH_LIMIT - 1));
        assert_eq!(model.number(&postfix), Ok(0.0));
        let roots = format!("{}2", "√".repeat(500));
        assert_eq!(model.number(&roots), Ok(1.0));
        let nested = "sin(".repeat(INPUT_LENGTH_LIMIT / 4);
        assert!(model.evaluate(&nested).is_err());
    }
}
