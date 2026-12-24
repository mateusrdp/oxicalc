use super::{Outcome, Panel, has_form, number_list};
use crate::form::{Field, Form};
use crate::math::poly::real_roots;
use crate::model::Model;

/// Real roots of a polynomial given by its coefficients.
pub struct Poly {
    form: Form,
}

impl Default for Poly {
    fn default() -> Self {
        Self {
            form: Form::new(vec![Field::expression("Coefficients")]),
        }
    }
}

impl Panel for Poly {
    has_form!();

    fn title(&self) -> &'static str {
        "POLYNOMIAL ROOTS"
    }

    fn hint(&self) -> &'static str {
        "Highest power first: 1, 0, -4 is x²-4"
    }

    fn action(&self) -> &'static str {
        "SOLVE"
    }

    fn submit(&mut self, model: &mut Model) -> Result<Outcome, String> {
        let coefficients = number_list(self.form.value(0), model)?;
        let found = real_roots(&coefficients).map_err(|error| error.to_string())?;
        let roots: Vec<String> = found
            .roots
            .iter()
            .enumerate()
            .map(|(i, root)| format!("x{} = {}", subscript(i + 1), model.format(*root)))
            .collect();
        let mut card = if roots.is_empty() {
            "No real roots".to_string()
        } else {
            roots.join("\n")
        };
        if found.approximate {
            card.push_str("\nRepeated roots are approximate");
        }
        Ok(Outcome::Result {
            card,
            value: match found.roots[..] {
                [root] => Some(root.into()),
                _ => None,
            },
        })
    }
}

fn subscript(n: usize) -> String {
    n.to_string()
        .bytes()
        .filter_map(|digit| char::from_u32(0x2080 + u32::from(digit - b'0')))
        .collect()
}
