/// Emits a KiCad legacy netlist (.net) from a validated Schematic AST.
///
/// Format reference:
///   https://dev-docs.kicad.org/en/file-formats/legacy-netlists/
///
/// The legacy .net format is what KiCad's pcbnew layout editor imports.
/// It is simpler to emit than the S-expression .kicad_sch format and
/// is accepted by most third-party PCB tools as well.

use std::collections::HashMap;
use crate::ast::*;
use crate::error::SchemError;

pub fn emit(schem: &Schematic) -> Result<String, SchemError> {
    let mut out = String::new();

    out.push_str("(export (version \"D\")\n");
    out.push_str("  (design\n");
    out.push_str("    (source \"schematic.schem\")\n");
    out.push_str("    (tool \"schem v0.1.0\")\n");
    out.push_str("  )\n");

    // ── Components ────────────────────────────────────────────────────────
    out.push_str("  (components\n");
    for comp in &schem.components {
        out.push_str(&format!(
            "    (comp (ref \"{}\") (value \"{}\"))\n",
            comp.ref_des, comp.part
        ));
    }
    out.push_str("  )\n");

    // ── Nets ──────────────────────────────────────────────────────────────
    // Build a map: net_name → Vec<(ref_des, pin)>
    let mut net_map: HashMap<&str, Vec<(&str, &str)>> = HashMap::new();

    for comp in &schem.components {
        for pin in &comp.pins {
            net_map
                .entry(pin.net.as_str())
                .or_default()
                .push((comp.ref_des.as_str(), pin.pin.as_str()));
        }
    }

    out.push_str("  (nets\n");

    // Emit declared nets first (preserves source order), then any extras
    let mut emitted: std::collections::HashSet<&str> = std::collections::HashSet::new();

    let mut net_id = 1u32;
    for net in &schem.nets {
        let connections = net_map.get(net.name.as_str()).cloned().unwrap_or_default();
        emit_net(&mut out, net_id, &net.name, &connections);
        emitted.insert(net.name.as_str());
        net_id += 1;
    }

    out.push_str("  )\n");
    out.push_str(")\n");

    Ok(out)
}

fn emit_net(out: &mut String, id: u32, name: &str, connections: &[(&str, &str)]) {
    out.push_str(&format!("    (net (code \"{}\") (name \"{}\")\n", id, name));
    for (ref_des, pin) in connections {
        out.push_str(&format!("      (node (ref \"{}\") (pin \"{}\"))\n", ref_des, pin));
    }
    out.push_str("    )\n");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pin(p: &str, n: &str) -> PinAssignment {
        PinAssignment { pin: p.to_string(), net: n.to_string() }
    }

    /// A net with connected pins must emit `(node …)` entries — guards against
    /// the regression where empty nets were produced for every schematic.
    #[test]
    fn nets_carry_their_nodes() {
        let schem = Schematic {
            nets: vec![
                NetDecl { name: "VCC_3V3".to_string() },
                NetDecl { name: "GND".to_string() },
            ],
            components: vec![ComponentDecl {
                ref_des: "U1".to_string(),
                part: "ESP32-C3".to_string(),
                pins: vec![pin("vcc", "VCC_3V3"), pin("gnd", "GND")],
            }],
            constraints: vec![],
        };

        let out = emit(&schem).expect("emit should succeed");
        assert!(out.contains("(node (ref \"U1\") (pin \"vcc\"))"), "missing vcc node:\n{out}");
        assert!(out.contains("(node (ref \"U1\") (pin \"gnd\"))"), "missing gnd node:\n{out}");
    }
}
