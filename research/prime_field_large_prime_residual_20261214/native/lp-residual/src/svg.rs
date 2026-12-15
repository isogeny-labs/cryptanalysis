//! Hand-written SVG for the report figure. No dependencies, no float
//! formatting surprises: every coordinate is rounded to two decimals.

/// A series of `(x, y)` points with a label and a colour.
pub struct Series {
    /// Legend label.
    pub label: String,
    /// Stroke colour.
    pub colour: String,
    /// Points in data space.
    pub points: Vec<(f64, f64)>,
}

/// Render a log-y scatter/line panel.
///
/// `x` is a categorical index (the instance ladder); `y` is plotted on a
/// base-10 logarithmic axis because the arms differ by orders of magnitude.
pub fn line_panel(
    title: &str,
    x_labels: &[String],
    y_axis: &str,
    series: &[Series],
    width: f64,
    height: f64,
) -> String {
    let (ml, mr, mt, mb) = (86.0, 190.0, 54.0, 58.0);
    let pw = width - ml - mr;
    let ph = height - mt - mb;
    let mut ymin = f64::INFINITY;
    let mut ymax = f64::NEG_INFINITY;
    for s in series {
        for &(_, y) in &s.points {
            if y > 0.0 {
                ymin = ymin.min(y);
                ymax = ymax.max(y);
            }
        }
    }
    if !ymin.is_finite() || !ymax.is_finite() || ymin <= 0.0 {
        ymin = 1.0;
        ymax = 10.0;
    }
    let lo = ymin.log10().floor();
    let hi = ymax.log10().ceil().max(lo + 1.0);
    let n = x_labels.len().max(2) as f64;
    let px = |i: f64| ml + pw * (i / (n - 1.0));
    let py = |y: f64| mt + ph * (1.0 - (y.log10() - lo) / (hi - lo));

    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width:.0}\" height=\"{height:.0}\" viewBox=\"0 0 {width:.0} {height:.0}\" font-family=\"DejaVu Sans, Helvetica, sans-serif\">\n"
    ));
    s.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#ffffff\"/>\n");
    s.push_str(&format!(
        "<text x=\"{:.2}\" y=\"28\" font-size=\"17\" font-weight=\"600\" fill=\"#111111\">{}</text>\n",
        ml,
        escape(title)
    ));
    // Grid and y ticks.
    let mut e = lo;
    while e <= hi + 1e-9 {
        let y = py(10f64.powf(e));
        s.push_str(&format!(
            "<line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"#dddddd\" stroke-width=\"1\"/>\n",
            ml, y, ml + pw, y
        ));
        s.push_str(&format!(
            "<text x=\"{:.2}\" y=\"{:.2}\" font-size=\"11\" text-anchor=\"end\" fill=\"#555555\">1e{:.0}</text>\n",
            ml - 8.0,
            y + 4.0,
            e
        ));
        e += 1.0;
    }
    // x ticks.
    for (i, lab) in x_labels.iter().enumerate() {
        let x = px(i as f64);
        s.push_str(&format!(
            "<line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"#eeeeee\" stroke-width=\"1\"/>\n",
            x, mt, x, mt + ph
        ));
        s.push_str(&format!(
            "<text x=\"{:.2}\" y=\"{:.2}\" font-size=\"11\" text-anchor=\"middle\" fill=\"#555555\">{}</text>\n",
            x,
            mt + ph + 20.0,
            escape(lab)
        ));
    }
    s.push_str(&format!(
        "<line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"#333333\" stroke-width=\"1.3\"/>\n",
        ml,
        mt + ph,
        ml + pw,
        mt + ph
    ));
    s.push_str(&format!(
        "<line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"#333333\" stroke-width=\"1.3\"/>\n",
        ml, mt, ml, mt + ph
    ));
    s.push_str(&format!(
        "<text x=\"14\" y=\"{:.2}\" font-size=\"12\" fill=\"#333333\" transform=\"rotate(-90 14 {:.2})\" text-anchor=\"middle\">{}</text>\n",
        mt + ph / 2.0,
        mt + ph / 2.0,
        escape(y_axis)
    ));
    // Series.
    for (k, ser) in series.iter().enumerate() {
        let mut d = String::new();
        for (idx, &(xi, y)) in ser.points.iter().enumerate() {
            if y <= 0.0 {
                continue;
            }
            let (cx, cy) = (px(xi), py(y));
            if d.is_empty() || idx == 0 {
                d.push_str(&format!("M {cx:.2} {cy:.2} "));
            } else {
                d.push_str(&format!("L {cx:.2} {cy:.2} "));
            }
        }
        s.push_str(&format!(
            "<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"2\"/>\n",
            d.trim(),
            escape(&ser.colour)
        ));
        for &(xi, y) in &ser.points {
            if y <= 0.0 {
                continue;
            }
            s.push_str(&format!(
                "<circle cx=\"{:.2}\" cy=\"{:.2}\" r=\"3.1\" fill=\"{}\"/>\n",
                px(xi),
                py(y),
                escape(&ser.colour)
            ));
        }
        let ly = mt + 6.0 + k as f64 * 19.0;
        s.push_str(&format!(
            "<line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"{}\" stroke-width=\"2.6\"/>\n",
            ml + pw + 14.0,
            ly,
            ml + pw + 40.0,
            ly,
            escape(&ser.colour)
        ));
        s.push_str(&format!(
            "<text x=\"{:.2}\" y=\"{:.2}\" font-size=\"11.5\" fill=\"#222222\">{}</text>\n",
            ml + pw + 46.0,
            ly + 4.0,
            escape(&ser.label)
        ));
    }
    s.push_str("</svg>\n");
    s
}

/// Escape the five XML characters.
pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_is_well_formed_and_contains_the_data() {
        let s = line_panel(
            "t <&>",
            &["p16".into(), "p20".into()],
            "rank / gop",
            &[Series {
                label: "full".into(),
                colour: "#1f77b4".into(),
                points: vec![(0.0, 1e-3), (1.0, 1e-5)],
            }],
            800.0,
            420.0,
        );
        assert!(s.starts_with("<svg"));
        assert!(s.trim_end().ends_with("</svg>"));
        assert!(s.contains("t &lt;&amp;&gt;"));
        assert!(s.contains("full"));
        assert_eq!(s.matches("<circle").count(), 2);
        // Balanced angle brackets as a cheap well-formedness proxy.
        assert_eq!(s.matches('<').count(), s.matches('>').count());
    }

    #[test]
    fn degenerate_series_do_not_panic() {
        let s = line_panel("t", &["a".into()], "y", &[], 400.0, 200.0);
        assert!(s.contains("</svg>"));
        let s2 = line_panel(
            "t",
            &["a".into(), "b".into()],
            "y",
            &[Series {
                label: "z".into(),
                colour: "#000".into(),
                points: vec![(0.0, 0.0)],
            }],
            400.0,
            200.0,
        );
        assert!(s2.contains("</svg>"));
    }
}
