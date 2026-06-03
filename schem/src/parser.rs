use pest::Parser;
use pest_derive::Parser;
use pest::iterators::Pair;

use crate::ast::*;
use crate::error::SchemError;

#[derive(Parser)]
#[grammar = "grammar.pest"]
pub struct SchemParser;

/// Parse a `.schem` source string into a [`Schematic`] AST.
pub fn parse(source: &str) -> Result<Schematic, SchemError> {
    let file = SchemParser::parse(Rule::file, source)
        .map_err(|e| SchemError::Parse(e.to_string()))?
        .next()
        .unwrap();

    let mut nets = Vec::new();
    let mut components = Vec::new();
    let mut constraints = Vec::new();

    for stmt in file.into_inner() {
        match stmt.as_rule() {
            Rule::statement => {
                let inner = stmt.into_inner().next().unwrap();
                match inner.as_rule() {
                    Rule::net_decl       => nets.push(parse_net(inner)),
                    Rule::component_decl => components.push(parse_component(inner)?),
                    Rule::constraint_decl => constraints.push(parse_constraint(inner)?),
                    _ => {}
                }
            }
            Rule::EOI => {}
            _ => {}
        }
    }

    Ok(Schematic { nets, components, constraints })
}

fn parse_net(pair: Pair<Rule>) -> NetDecl {
    let name = pair.into_inner().next().unwrap().as_str().to_string();
    NetDecl { name }
}

fn parse_component(pair: Pair<Rule>) -> Result<ComponentDecl, SchemError> {
    let mut inner = pair.into_inner();
    let ref_des = inner.next().unwrap().as_str().to_string();
    let part    = inner.next().unwrap().as_str().to_string();

    let mut pins = Vec::new();

    for group in inner {
        // The grammar wraps each entry in a `pin_group` node, so descend
        // one level to reach the actual `named_group` / `single_pin` rule.
        let item = match group.as_rule() {
            Rule::pin_group => group.into_inner().next().unwrap(),
            _ => group,
        };
        match item.as_rule() {
            Rule::named_group => {
                // e.g.  power { vcc: VCC_3V3  gnd: GND }
                let mut g = item.into_inner();
                let _group_name = g.next().unwrap(); // "power", "gpio", "i2c" — informational only
                for assignment in g {
                    pins.push(parse_pin_assignment(assignment));
                }
            }
            Rule::single_pin => {
                pins.push(parse_single_pin(item));
            }
            _ => {}
        }
    }

    Ok(ComponentDecl { ref_des, part, pins })
}

fn parse_pin_assignment(pair: Pair<Rule>) -> PinAssignment {
    let mut inner = pair.into_inner();
    let pin = inner.next().unwrap().as_str().to_string();
    let net = inner.next().unwrap().as_str().to_string();
    PinAssignment { pin, net }
}

fn parse_single_pin(pair: Pair<Rule>) -> PinAssignment {
    let mut inner = pair.into_inner();
    let pin = inner.next().unwrap().as_str().to_string();
    let net = inner.next().unwrap().as_str().to_string();
    PinAssignment { pin, net }
}

fn parse_constraint(pair: Pair<Rule>) -> Result<ConstraintDecl, SchemError> {
    let mut inner = pair.into_inner();
    let property = inner.next().unwrap().as_str().to_string();
    let op_str   = inner.next().unwrap().as_str();
    let meas     = inner.next().unwrap();

    let op = match op_str {
        ">=" => ConstraintOp::Gte,
        "<=" => ConstraintOp::Lte,
        "==" => ConstraintOp::Eq,
        ">"  => ConstraintOp::Gt,
        "<"  => ConstraintOp::Lt,
        other => return Err(SchemError::Parse(format!("unknown operator: {}", other))),
    };

    let mut meas_inner = meas.into_inner();
    let value: f64 = meas_inner.next().unwrap().as_str().parse()
        .map_err(|_| SchemError::Parse("invalid measurement value".into()))?;
    let unit = meas_inner.next().unwrap().as_str().to_string();

    Ok(ConstraintDecl { property, op, value: Measurement { value, unit } })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Regression test for the `pin_group` bug: pins inside named groups and
    /// bare single-pin assignments must both end up in `ComponentDecl::pins`.
    /// Before the fix, every component parsed with an empty `pins` vec.
    #[test]
    fn component_pins_are_parsed() {
        let src = "\
net VCC_3V3
net GND
net NFC_IRQ

component U1 ESP32-C3 {
  power { vcc: VCC_3V3  gnd: GND }
  irq: NFC_IRQ
}
";
        let schem = parse(src).expect("parse should succeed");
        assert_eq!(schem.components.len(), 1);

        let u1 = &schem.components[0];
        assert_eq!(u1.ref_des, "U1");
        assert_eq!(u1.part, "ESP32-C3");

        // Two from the named group + one single pin = three assignments.
        assert_eq!(u1.pins.len(), 3, "pins were dropped: {:?}", u1.pins);
        assert!(u1.pins.iter().any(|p| p.pin == "vcc" && p.net == "VCC_3V3"));
        assert!(u1.pins.iter().any(|p| p.pin == "gnd" && p.net == "GND"));
        assert!(u1.pins.iter().any(|p| p.pin == "irq" && p.net == "NFC_IRQ"));
    }

    /// Numeric GPIO pin names (e.g. `0: SPI_SCK`) must parse too — these are
    /// how the ESP32-C3 GPIO map is expressed in ZapBracelet.schem.
    #[test]
    fn numeric_pin_names_are_parsed() {
        let src = "\
net SPI_SCK

component U1 ESP32-C3 {
  gpio { 0: SPI_SCK }
}
";
        let schem = parse(src).expect("parse should succeed");
        let u1 = &schem.components[0];
        assert_eq!(u1.pins.len(), 1);
        assert_eq!(u1.pins[0].pin, "0");
        assert_eq!(u1.pins[0].net, "SPI_SCK");
    }
}
