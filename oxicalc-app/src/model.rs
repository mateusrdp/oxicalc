//! Calculator state shared by the main view and the panels.

use std::path::Path;

use oxicalc_core::{
    AngleUnit, CalcError, ComplexDomain, Domain, Effort, ExactDomain, Expr, FloatDomain, Number,
    Scope, parse,
};

use crate::Command;
use crate::config::Config;
use crate::constants;
use crate::format::{err_message, format_number, format_result};
use crate::graph::{Function, Graph, View};
use crate::graphing::Sources;
use crate::history::History;
use crate::lists::Lists;
use crate::matrices::Matrices;
use crate::plot::{Curve, Plot};
use crate::space::{Sheet, SpacePlot};
use crate::storage::Stored;
use crate::variables::Variables;

/// What the functions of a plot depend on.
pub const PLANE_VARIABLES: &[&str] = &["x"];
pub const SPACE_VARIABLES: &[&str] = &["x", "y"];

pub struct Model {
    pub config: Stored<Config>,
    pub variables: Stored<Variables>,
    pub lists: Stored<Lists>,
    pub matrices: Stored<Matrices>,
    pub graph: Stored<Graph>,
    /// The graph topic in 2D and in 3D.
    pub plot: Plot,
    pub space: SpacePlot,
    pub history: History,
    /// The last finite result, which expressions refer to as `ans`.
    pub ans: Option<Number>,
    /// What derivatives and integrals may still take until the next command. A panel can
    /// hold hundreds of them.
    pub effort: Effort,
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
            space: SpacePlot::new(graph.space),
            graph,
            history: History::default(),
            ans: None,
            effort: Effort::default(),
        }
    }

    /// Evaluate with the current settings, `ans` and the stored variables.
    pub fn evaluate(&self, expression: &str) -> Result<Number, CalcError> {
        if self.config.is_complex() {
            return self.evaluate_in::<ComplexDomain>(expression);
        }
        match self.evaluate_in::<ExactDomain>(expression)? {
            // A variable or `ans` from when complex results were on.
            Number::Complex(_) => Err(CalcError::NonReal),
            value => Ok(value),
        }
    }

    fn evaluate_in<D: Domain<Constant = Number, Value = Number>>(
        &self,
        expression: &str,
    ) -> Result<Number, CalcError> {
        let settings = self.config.evaluation();
        parse::<D>(expression, settings.max_depth)?.eval::<D>(&Scope {
            angle: settings.angle,
            variables: &|name| self.value_of(name),
            effort: &self.effort,
        })
    }

    /// Parse a function of these variables. Everything else it refers to is filled in now,
    /// so y stays a variable like any other in a function of x. It is meant to be evaluated
    /// thousands of times, which only floats are fit for.
    pub fn function(&self, expression: &str, open: &[&str]) -> Result<Expr<f64>, CalcError> {
        let mut function = parse::<FloatDomain>(expression, self.config.max_expression_depth())?;
        let is_real = |name: &str| !matches!(self.value_of(name), Some(Number::Complex(_)));
        function
            .check_variables(&|name| open.contains(&name) || is_real(name))
            .map_err(|_| CalcError::NonReal)?;
        let value = |name: &str| self.value_of(name).map(|value| value.to_f64());
        function.bind(&|name| (!open.contains(&name)).then(|| value(name)).flatten());
        function.check_variables(&|name| open.contains(&name))?;
        Ok(function)
    }

    /// Let the plot on display carry out a command.
    pub fn run_graph(&mut self, command: Command) {
        match (command, self.graph.view) {
            (Command::Plane, _) => self.graph.update(|graph| graph.view = View::Plane),
            (Command::Space, _) => self.graph.update(|graph| graph.view = View::Space),
            (_, View::Plane) => self.plot.run(command, &mut self.graph),
            (_, View::Space) => self.space.run(command, &mut self.graph),
        }
    }

    /// Parse the functions on display again if anything they depend on has changed.
    pub fn update_plot(&mut self) {
        match self.graph.view {
            View::Plane => {
                let sources = self.sources(&self.graph.functions);
                if !self.plot.is_made_from(&sources) {
                    let curves = self.parsed(&sources.0, PLANE_VARIABLES, Curve::new);
                    self.plot.set_curves(curves, sources);
                }
            }
            View::Space => {
                let sources = self.sources(&self.graph.surfaces);
                if !self.space.is_made_from(&sources) {
                    let sheets = self.parsed(&sources.0, SPACE_VARIABLES, Sheet::new);
                    self.space.set_sheets(sheets, sources);
                }
            }
        }
    }

    fn sources<F: Clone>(&self, functions: &F) -> Sources<F> {
        (
            functions.clone(),
            self.config.evaluation(),
            self.variables.clone(),
            self.ans.clone(),
            self.config.is_complex(),
        )
    }

    /// Make something of every function that is switched on.
    fn parsed<T>(
        &self,
        functions: &[Function],
        open: &[&str],
        make: fn(usize, Result<Expr<f64>, String>, AngleUnit) -> T,
    ) -> Vec<T> {
        let is_on =
            |function: &Function| function.enabled && !function.expression.trim().is_empty();
        functions
            .iter()
            .enumerate()
            .filter(|(_, function)| is_on(function))
            .map(|(slot, function)| {
                let parsed = self.function(&function.expression, open);
                let parsed = parsed.map_err(|error| err_message(&error).to_string());
                make(slot, parsed, self.config.evaluation().angle)
            })
            .collect()
    }

    fn value_of(&self, name: &str) -> Option<Number> {
        if name == "ans" {
            return self.ans.clone();
        }
        match name.strip_prefix('{').and_then(|n| n.strip_suffix('}')) {
            Some(constant) => constants::value(constant).map(Number::Float),
            None => self.variable(name).cloned(),
        }
    }

    /// The variable `name`, unless `i` is the imaginary unit and hides it.
    pub fn variable(&self, name: &str) -> Option<&Number> {
        self.is_variable(name)
            .then(|| self.variables.get(name))
            .flatten()
    }

    /// Whether `name` can hold a value.
    pub fn is_variable(&self, name: &str) -> bool {
        let is_unit = self.config.is_complex() && name.eq_ignore_ascii_case("i");
        Variables::key(name).is_some() && !is_unit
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
        format_number(value, self.config.display())
    }

    /// Render the result of a numerical method in the configured notation.
    pub fn format(&self, value: f64) -> String {
        let style = self.config.display();
        format_result(value, style.notation, style.number_format)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{ComplexResults, INPUT_LENGTH_LIMIT};
    use crate::form::MAX_TEXT;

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
            space: SpacePlot::default(),
            history: History::default(),
            ans: Some(2.0.into()),
            effort: Effort::default(),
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
        let function = model.function("a*X+ans", PLANE_VARIABLES).unwrap();
        let value = function.eval::<FloatDomain>(&Scope {
            angle: oxicalc_core::AngleUnit::Rad,
            variables: &|_| Some(10.0),
            effort: &Effort::default(),
        });
        assert_eq!(value, Ok(32.0));
        assert!(model.function("x+b", PLANE_VARIABLES).is_err());
    }

    /// y is a variable in functions of x, as it always was, and open in those of x and y.
    #[test]
    fn y_is_only_open_in_space() {
        let mut model = model();
        assert!(model.function("x+y", PLANE_VARIABLES).is_err());
        model.variables.update(|v| {
            v.set("x", 100.0.into());
            v.set("y", 5.0.into());
        });
        let value = |open| {
            let function = model.function("x+y+ans", open).unwrap();
            function.eval::<FloatDomain>(&Scope {
                angle: oxicalc_core::AngleUnit::Rad,
                variables: &|name| Some(if name == "x" { 10.0 } else { 20.0 }),
                effort: &Effort::default(),
            })
        };
        assert_eq!(value(PLANE_VARIABLES), Ok(17.0));
        assert_eq!(value(SPACE_VARIABLES), Ok(32.0));
        assert!(model.function("x+z", SPACE_VARIABLES).is_err());
    }

    #[test]
    fn numerical_methods_refuse_complex_values() {
        let mut model = model();
        model
            .config
            .update(|config| config.complex_results = ComplexResults::Rectangular);
        let value = model.evaluate("3+4i").unwrap();
        model.ans = Some(value.clone());
        model.variables.update(|v| {
            v.set("z", value);
            v.set("i", 5.0.into());
        });
        assert_eq!(model.number("abs(z)"), Ok(5.0));
        assert_eq!(model.number("z"), Err("ERR: NONREAL ANS".into()));
        // min and max of floats would ignore a NaN.
        for function in ["min(z,x)", "ans+x"] {
            assert_eq!(
                model.function(function, PLANE_VARIABLES),
                Err(CalcError::NonReal)
            );
        }
        assert!(
            model.function("2i+x", PLANE_VARIABLES).is_err(),
            "i is hidden"
        );
        model
            .config
            .update(|config| config.complex_results = ComplexResults::Off);
        assert_eq!(model.number("2i"), Ok(10.0));
        for input in ["z", "ans", "z+1", "min(z,1)"] {
            assert_eq!(model.evaluate(input), Err(CalcError::NonReal));
        }
    }

    /// The largest limits must not let any input overflow the stack. The main thread of iOS
    /// has 1 MB. Without optimization, stack frames are three to four times as large.
    #[test]
    fn longest_inputs_fit_the_stack() {
        let thread = std::thread::Builder::new().stack_size(1 << 22);
        thread
            .spawn(evaluate_longest_inputs)
            .unwrap()
            .join()
            .unwrap();
    }

    fn evaluate_longest_inputs() {
        let mut model = self::model();
        let sum = format!("1{}", "+1".repeat(INPUT_LENGTH_LIMIT / 2 - 1));
        assert_eq!(model.number(&sum), Ok((INPUT_LENGTH_LIMIT / 2) as f64));
        let postfix = format!("1{}", "%".repeat(INPUT_LENGTH_LIMIT - 1));
        assert_eq!(model.number(&postfix), Ok(0.0));
        let roots = format!("{}2", "√".repeat(500));
        assert_eq!(model.number(&roots), Ok(1.0));
        let nested = "sin(".repeat(INPUT_LENGTH_LIMIT / 4);
        assert!(model.evaluate(&nested).is_err());
        // Slopes of slopes are the largest values, and panels take the longest lines.
        let chain = "%".repeat(INPUT_LENGTH_LIMIT / 2);
        assert_eq!(model.number(&format!("deriv(x{chain},x,1,2)")), Ok(0.0));
        let sum = format!("1{}", "+1".repeat(MAX_TEXT / 2 - 1));
        assert!(model.number(&sum).is_err());
        let nested = |start: &str, end: &str, count| {
            format!("{}x{}", start.repeat(count), end.repeat(count))
        };
        let sines = nested("sin(", ")", 200);
        assert!(model.number(&format!("deriv({sines},x,1,2)")).is_ok());
        let integrals = nested("integral(", ",x,0,1)", 50);
        assert_eq!(model.number(&integrals), Err("ERR: NO CONVERGENCE".into()));
        model.effort = Effort::default();
        assert_eq!(model.number(&nested("deriv(x*", ",x,1,2)", 50)), Ok(0.0));
    }
}
