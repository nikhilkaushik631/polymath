use crate::{Field, FieldKind, Output, Parameters, Tool, parameter};

const fn number(key: &'static str, label: &'static str, default: &'static str) -> Field {
    Field {
        key,
        label,
        default,
        kind: FieldKind::Number,
    }
}
const fn text(key: &'static str, label: &'static str, default: &'static str) -> Field {
    Field {
        key,
        label,
        default,
        kind: FieldKind::Text,
    }
}
const fn choice(
    key: &'static str,
    label: &'static str,
    default: &'static str,
    values: &'static [&'static str],
) -> Field {
    Field {
        key,
        label,
        default,
        kind: FieldKind::Choice(values),
    }
}
const fn tool(
    id: &'static str,
    input_label: &'static str,
    name: &'static str,
    description: &'static str,
    hint: &'static str,
    fields: &'static [Field],
) -> Tool {
    Tool {
        id,
        name,
        category: "Calculators",
        description,
        input_label,
        input_hint: hint,
        fields,
    }
}
const fn design(
    id: &'static str,
    input_label: &'static str,
    name: &'static str,
    description: &'static str,
    hint: &'static str,
    fields: &'static [Field],
) -> Tool {
    Tool {
        id,
        name,
        category: "Design",
        description,
        input_label,
        input_hint: hint,
        fields,
    }
}
const LENGTH: &[&str] = &["mm", "cm", "m", "km", "in", "ft", "yd", "mi", "nmi"];
const WEIGHT: &[&str] = &["mg", "g", "kg", "tonne", "oz", "lb", "stone"];
const AREA: &[&str] = &[
    "mm²", "cm²", "m²", "km²", "in²", "ft²", "yd²", "acre", "hectare",
];
const VOLUME: &[&str] = &[
    "mL",
    "L",
    "m³",
    "US fl oz",
    "US cup",
    "US pint",
    "US gallon",
    "imperial gallon",
];
const SPEED: &[&str] = &["m/s", "km/h", "mph", "ft/s", "knots"];
const BYTES: &[&str] = &[
    "bit", "byte", "kB", "MB", "GB", "TB", "KiB", "MiB", "GiB", "TiB",
];
const TEMP: &[&str] = &["Celsius", "Fahrenheit", "Kelvin"];
const UNITS: &[&str] = &[
    "mm",
    "cm",
    "m",
    "km",
    "in",
    "ft",
    "yd",
    "mi",
    "nmi",
    "mg",
    "g",
    "kg",
    "tonne",
    "oz",
    "lb",
    "stone",
    "mm²",
    "cm²",
    "m²",
    "km²",
    "in²",
    "ft²",
    "yd²",
    "acre",
    "hectare",
    "mL",
    "L",
    "m³",
    "US fl oz",
    "US cup",
    "US pint",
    "US gallon",
    "imperial gallon",
    "m/s",
    "km/h",
    "mph",
    "ft/s",
    "knots",
    "bit",
    "byte",
    "kB",
    "MB",
    "GB",
    "TB",
    "KiB",
    "MiB",
    "GiB",
    "TiB",
    "Celsius",
    "Fahrenheit",
    "Kelvin",
    "second",
    "minute",
    "hour",
    "day",
    "week",
];
const FLUID: &[Field] = &[
    number("max", "Maximum size (px)", "32"),
    number("min_width", "Minimum viewport (px)", "320"),
    number("max_width", "Maximum viewport (px)", "1280"),
    number("root", "Root font size (px)", "16"),
];

pub static TOOLS: &[Tool] = &[
    tool(
        "length-converter",
        "Length (selected From unit)",
        "Length converter",
        "Convert metric and international customary lengths.",
        "Length, for example 10",
        &[
            choice("from", "From", "m", LENGTH),
            choice("to", "To", "ft", LENGTH),
        ],
    ),
    tool(
        "weight-converter",
        "Mass (selected From unit)",
        "Weight converter",
        "Convert mass using avoirdupois ounces and pounds.",
        "Mass, for example 1",
        &[
            choice("from", "From", "kg", WEIGHT),
            choice("to", "To", "lb", WEIGHT),
        ],
    ),
    tool(
        "area-converter",
        "Area (selected From unit)",
        "Area converter",
        "Convert square units, acres and hectares.",
        "Area, for example 100",
        &[
            choice("from", "From", "m²", AREA),
            choice("to", "To", "ft²", AREA),
        ],
    ),
    tool(
        "volume-converter",
        "Volume (selected From unit)",
        "Volume converter",
        "Convert volumes; US and imperial gallons are distinct.",
        "Volume, for example 1",
        &[
            choice("from", "From", "L", VOLUME),
            choice("to", "To", "US gallon", VOLUME),
        ],
    ),
    tool(
        "speed-converter",
        "Speed (selected From unit)",
        "Speed converter",
        "Convert speeds including nautical miles per hour.",
        "Speed, for example 100",
        &[
            choice("from", "From", "km/h", SPEED),
            choice("to", "To", "mph", SPEED),
        ],
    ),
    tool(
        "bytes-converter",
        "Data size (selected From unit)",
        "Data size converter",
        "Decimal prefixes use 1000; binary prefixes use 1024.",
        "Size, for example 1024",
        &[
            choice("from", "From", "byte", BYTES),
            choice("to", "To", "KiB", BYTES),
        ],
    ),
    tool(
        "temperature-converter",
        "Temperature (selected From unit)",
        "Temperature converter",
        "Convert temperatures at or above absolute zero.",
        "Temperature, for example 20",
        &[
            choice("from", "From", "Celsius", TEMP),
            choice("to", "To", "Fahrenheit", TEMP),
        ],
    ),
    tool(
        "unit-converter",
        "Value (selected From unit)",
        "Unit converter",
        "Convert compatible units of length, mass, area, volume, speed, data, temperature or time.",
        "Value, for example 1",
        &[
            choice("from", "From", "m", UNITS),
            choice("to", "To", "cm", UNITS),
        ],
    ),
    tool(
        "number-base-converter",
        "Integer (input base)",
        "Number base converter",
        "Convert signed integers between bases 2–36, within 128-bit magnitude.",
        "Integer without a prefix, for example FF",
        &[
            number("from", "Input base", "16"),
            number("to", "Output base", "10"),
        ],
    ),
    tool(
        "percentage-calculator",
        "Value or part",
        "Percentage calculator",
        "Calculate a percentage, the percentage represented by a part, or an adjusted value.",
        "Value or part, for example 200",
        &[
            choice(
                "operation",
                "Calculation",
                "Percent of value",
                &[
                    "Percent of value",
                    "Part as percent",
                    "Increase by percent",
                    "Decrease by percent",
                ],
            ),
            number("other", "Percentage or total", "15"),
        ],
    ),
    tool(
        "percentage-change",
        "Initial value",
        "Percentage change",
        "Calculate (final − initial) / |initial| × 100, using a nonzero initial value.",
        "Initial value, for example 80",
        &[number("other", "Final value", "100")],
    ),
    tool(
        "average-calculator",
        "Numeric observations",
        "Average and statistics",
        "Calculate mean, median, range and population/sample standard deviation for up to 10,000 values.",
        "Numbers separated by commas or whitespace",
        &[],
    ),
    tool(
        "weighted-average",
        "Values (same order as weights)",
        "Weighted average",
        "Calculate an average using nonnegative weights with a positive total.",
        "Values separated by commas or whitespace",
        &[text("weights", "Weights in the same order", "1, 1")],
    ),
    tool(
        "ratio-calculator",
        "First nonnegative integer",
        "Ratio calculator",
        "Reduce two nonnegative integers to their simplest ratio.",
        "First integer, for example 1920",
        &[text("other", "Second integer", "1080")],
    ),
    tool(
        "aspect-ratio",
        "Original width (px)",
        "Aspect ratio calculator",
        "Reduce pixel dimensions and scale proportionally to a new width.",
        "Original width in pixels, for example 1920",
        &[
            number("height", "Original height in pixels", "1080"),
            number("target", "New width in pixels", "1280"),
        ],
    ),
    tool(
        "resolution-calculator",
        "Width (px)",
        "Resolution calculator",
        "Calculate pixel count, megapixels and uncompressed image storage.",
        "Width in pixels, for example 1920",
        &[
            number("height", "Height in pixels", "1080"),
            choice(
                "channels",
                "Bytes per pixel",
                "4",
                &["1", "3", "4", "6", "8"],
            ),
        ],
    ),
    tool(
        "dpi-calculator",
        "Width (px)",
        "DPI and print size",
        "Convert pixel dimensions to physical size at the requested pixel density.",
        "Width in pixels, for example 3000",
        &[
            number("height", "Height in pixels", "2000"),
            number("dpi", "Pixels per inch", "300"),
        ],
    ),
    tool(
        "gcd-lcm",
        "Nonnegative integers",
        "GCD and LCM",
        "Find the greatest common divisor and least common multiple of nonnegative integers.",
        "Integers separated by commas or whitespace",
        &[],
    ),
    tool(
        "fraction-calculator",
        "First fraction",
        "Fraction calculator",
        "Add, subtract, multiply or divide two signed fractions; reduce the result exactly.",
        "First fraction, for example 1/3",
        &[
            text("other", "Second fraction", "1/6"),
            choice(
                "operation",
                "Operation",
                "Add",
                &["Add", "Subtract", "Multiply", "Divide"],
            ),
        ],
    ),
    tool(
        "modulo-calculator",
        "Dividend (signed integer)",
        "Modulo calculator",
        "Compute a nonnegative Euclidean remainder using a positive divisor.",
        "Signed integer, for example -7",
        &[text("divisor", "Positive divisor", "3")],
    ),
    tool(
        "factorial-calculator",
        "Integer (0–34)",
        "Factorial calculator",
        "Calculate n! exactly for integers from 0 through 34.",
        "Integer from 0 to 34",
        &[],
    ),
    tool(
        "prime-checker",
        "Integer to test",
        "Prime number checker",
        "Test an integer up to 1 trillion by bounded trial division.",
        "Integer, for example 104729",
        &[],
    ),
    tool(
        "exponent-calculator",
        "Base or radicand",
        "Exponent and root calculator",
        "Calculate real powers or integer roots; non-real results are rejected.",
        "Base or radicand, for example 27",
        &[
            choice("operation", "Operation", "Root", &["Power", "Root"]),
            number("power", "Exponent or root degree", "3"),
        ],
    ),
    tool(
        "logarithm-calculator",
        "Positive value",
        "Logarithm calculator",
        "Calculate a logarithm of a positive number in a positive base other than 1.",
        "Positive value, for example 1000",
        &[number("base", "Logarithm base", "10")],
    ),
    tool(
        "quadratic-solver",
        "Coefficient a",
        "Quadratic equation solver",
        "Solve ax² + bx + c = 0, including linear and complex-root cases.",
        "Coefficient a, for example 1",
        &[
            number("b", "Coefficient b", "-3"),
            number("c", "Coefficient c", "2"),
        ],
    ),
    tool(
        "proportion-calculator",
        "a in a / b = c / x",
        "Proportion calculator",
        "Solve a / b = c / x for x, with nonzero a and b.",
        "a, for example 2",
        &[number("b", "b", "3"), number("c", "c", "4")],
    ),
    tool(
        "roman-numerals",
        "Integer or Roman numeral",
        "Roman numeral converter",
        "Convert canonical Roman numerals and integers from 1 to 3999.",
        "Integer or Roman numeral, for example XIV",
        &[],
    ),
    tool(
        "date-difference",
        "Start date (YYYY-MM-DD)",
        "Date difference",
        "Count calendar days between Gregorian dates; the end is excluded.",
        "Start date YYYY-MM-DD",
        &[text("end", "End date YYYY-MM-DD", "2026-12-31")],
    ),
    tool(
        "add-days",
        "Date (YYYY-MM-DD)",
        "Add or subtract days",
        "Shift a Gregorian date by a signed number of calendar days.",
        "Date YYYY-MM-DD",
        &[number("days", "Days to add (negative to subtract)", "7")],
    ),
    tool(
        "working-days",
        "Start date (YYYY-MM-DD)",
        "Working days calculator",
        "Count Monday–Friday dates from start inclusive to end exclusive. Public holidays are not removed.",
        "Start date YYYY-MM-DD",
        &[text("end", "End date YYYY-MM-DD", "2026-12-31")],
    ),
    tool(
        "week-number",
        "Date (YYYY-MM-DD)",
        "ISO week number",
        "Find the ISO week-year and Monday-based week number.",
        "Date YYYY-MM-DD",
        &[],
    ),
    tool(
        "unix-timestamp",
        "Unix seconds or UTC date-time",
        "Unix timestamp",
        "Convert Unix seconds and UTC dates. Leap seconds and local time zones are not used.",
        "Unix seconds or UTC date YYYY-MM-DD HH:MM:SS",
        &[choice(
            "mode",
            "Direction",
            "Seconds to UTC",
            &["Seconds to UTC", "UTC to seconds"],
        )],
    ),
    tool(
        "iso-8601-formatter",
        "Date or date-time (UTC)",
        "UTC date formatter",
        "Format a date or UTC date-time as YYYY-MM-DDTHH:MM:SSZ. Input offsets are not accepted.",
        "YYYY-MM-DD or YYYY-MM-DD HH:MM:SS (UTC)",
        &[],
    ),
    tool(
        "duration-calculator",
        "First duration (hours:minutes:seconds)",
        "Duration calculator",
        "Add or subtract signed durations in hours:minutes:seconds.",
        "Duration, for example 01:30:00",
        &[
            text("other", "Second duration", "00:45:00"),
            choice("operation", "Operation", "Add", &["Add", "Subtract"]),
        ],
    ),
    design(
        "color-tools",
        "Opaque HEX color",
        "Color values",
        "Convert an opaque HEX color to RGB, HSL, HSV and relative luminance.",
        "#RGB or #RRGGBB, for example #336699",
        &[],
    ),
    design(
        "contrast-checker",
        "Foreground HEX",
        "Contrast checker",
        "Check two opaque sRGB colors against WCAG 2.2 text contrast thresholds.",
        "Foreground HEX, for example #333333",
        &[text("background", "Background HEX", "#ffffff")],
    ),
    design(
        "px-to-rem",
        "Size (input unit)",
        "Pixels and rem converter",
        "Convert pixels and rem/em using an explicit reference font size.",
        "Size, for example 24",
        &[
            number("root", "Reference font size (px)", "16"),
            choice(
                "mode",
                "Direction",
                "px to rem/em",
                &["px to rem/em", "rem/em to px"],
            ),
        ],
    ),
    design(
        "viewport-calculator",
        "Size (input unit)",
        "Viewport unit calculator",
        "Convert pixels and vw/vh/vmin/vmax using supplied viewport dimensions.",
        "Size, for example 100",
        &[
            number("width", "Viewport width (px)", "1440"),
            number("height", "Viewport height (px)", "900"),
            choice("unit", "Viewport unit", "vw", &["vw", "vh", "vmin", "vmax"]),
            choice(
                "mode",
                "Direction",
                "px to viewport",
                &["px to viewport", "viewport to px"],
            ),
        ],
    ),
    design(
        "grid-calculator",
        "Spacing (px)",
        "8-pixel grid calculator",
        "Find the nearest lower, upper and rounded 8-pixel grid values.",
        "Spacing in pixels, for example 23",
        &[],
    ),
    design(
        "spacing-calculator",
        "Base spacing (px)",
        "Spacing scale",
        "Generate a linear spacing scale from a positive base unit.",
        "Base spacing (px), for example 4",
        &[number("steps", "Number of steps (1–24)", "12")],
    ),
    design(
        "type-scale",
        "Base font size (px)",
        "Type scale",
        "Generate a modular typography scale above and below a base size.",
        "Base size (px), for example 16",
        &[
            number("ratio", "Scale ratio (>1)", "1.25"),
            number("steps", "Steps each side (1–12)", "5"),
        ],
    ),
    design(
        "golden-ratio",
        "Total length",
        "Golden ratio calculator",
        "Split a positive total into lengths whose ratio is φ.",
        "Total length, for example 100",
        &[],
    ),
    design(
        "clamp-generator",
        "Minimum font size (px)",
        "CSS clamp generator",
        "Generate a fluid font-size between two viewport widths. Sizes are converted to rem.",
        "Minimum size (px), for example 16",
        FLUID,
    ),
    design(
        "responsive-font-calculator",
        "Minimum font size (px)",
        "Responsive font calculator",
        "Generate fluid font-size CSS and calculate sizes at five viewport widths.",
        "Minimum font size (px), for example 16",
        FLUID,
    ),
    design(
        "border-radius",
        "Top-left radius (px)",
        "Border radius CSS",
        "Generate four-corner border-radius CSS in pixels.",
        "Top-left radius (px), for example 8",
        &[
            number("top_right", "Top-right radius (px)", "8"),
            number("bottom_right", "Bottom-right radius (px)", "8"),
            number("bottom_left", "Bottom-left radius (px)", "8"),
        ],
    ),
    design(
        "css-shadow",
        "Horizontal offset (px)",
        "Box shadow CSS",
        "Generate a CSS box shadow with offsets, blur, spread and an opaque HEX color.",
        "Horizontal offset (px), for example 0",
        &[
            number("y", "Vertical offset (px)", "4"),
            number("blur", "Blur radius (px)", "12"),
            number("spread", "Spread (px)", "0"),
            text("color", "Shadow HEX color", "#777777"),
            choice("inset", "Placement", "Outside", &["Outside", "Inset"]),
        ],
    ),
    design(
        "text-shadow-generator",
        "Horizontal offset (px)",
        "Text shadow CSS",
        "Generate CSS text-shadow from offsets, blur and an opaque HEX color.",
        "Horizontal offset (px), for example 1",
        &[
            number("y", "Vertical offset (px)", "1"),
            number("blur", "Blur radius (px)", "2"),
            text("color", "Shadow HEX color", "#777777"),
        ],
    ),
    design(
        "gradient-generator",
        "Start color HEX",
        "Linear gradient CSS",
        "Generate a two-color CSS linear gradient from opaque HEX colors.",
        "Start color HEX, for example #336699",
        &[
            text("end", "End color HEX", "#eeeeee"),
            number("angle", "Angle (degrees)", "90"),
        ],
    ),
];

fn numeric(input: &str, label: &str) -> Result<f64, String> {
    let value: f64 = input
        .trim()
        .parse()
        .map_err(|_| format!("Enter a number for {label}."))?;
    finite(value)
}
fn finite(value: f64) -> Result<f64, String> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err("The value or result is outside the finite number range.".into())
    }
}
fn option(p: &Parameters, key: &str, default: &str) -> Result<f64, String> {
    numeric(parameter(p, key, default), key)
}
fn positive(value: f64, label: &str) -> Result<f64, String> {
    if value > 0.0 {
        Ok(value)
    } else {
        Err(format!("{label} must be greater than zero."))
    }
}
fn nonnegative(value: f64, label: &str) -> Result<f64, String> {
    if value >= 0.0 {
        Ok(value)
    } else {
        Err(format!("{label} cannot be negative."))
    }
}
fn integer(input: &str, label: &str) -> Result<i128, String> {
    input
        .trim()
        .parse()
        .map_err(|_| format!("Enter a signed integer for {label} within the 128-bit range."))
}
fn natural(input: &str, label: &str) -> Result<u128, String> {
    input
        .trim()
        .parse()
        .map_err(|_| format!("Enter a nonnegative integer for {label} within the 128-bit range."))
}
fn bounded_integer(input: &str, min: i128, max: i128, label: &str) -> Result<i128, String> {
    let value = integer(input, label)?;
    if value < min || value > max {
        Err(format!("{label} must be between {min} and {max}."))
    } else {
        Ok(value)
    }
}
fn display(value: f64) -> String {
    if value == 0.0 {
        "0".to_owned()
    } else {
        value.to_string()
    }
}
fn answer(value: f64) -> Result<Output, String> {
    Ok(Output::text(display(finite(value)?)))
}
fn overflow() -> String {
    "The result is outside the supported integer range.".into()
}
fn number_list(input: &str) -> Result<Vec<f64>, String> {
    let mut values = Vec::new();
    for token in input
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|s| !s.is_empty())
    {
        if values.len() == 10_000 {
            return Err("Use at most 10,000 numbers.".into());
        }
        values.push(numeric(token, "each value")?);
    }
    if values.is_empty() {
        Err("Enter at least one number.".into())
    } else {
        Ok(values)
    }
}

pub fn run(id: &str, input: &str, p: &Parameters) -> Result<Output, String> {
    match id {
        "length-converter"
        | "weight-converter"
        | "area-converter"
        | "volume-converter"
        | "speed-converter"
        | "bytes-converter"
        | "temperature-converter"
        | "unit-converter" => convert_units(id, input, p),
        "number-base-converter" => convert_base(input, p),
        "percentage-calculator" => {
            let value = numeric(input, "value")?;
            let other = option(p, "other", "15")?;
            answer(match parameter(p, "operation", "Percent of value") {
                "Percent of value" => value * (other / 100.0),
                "Part as percent" => {
                    if other == 0.0 {
                        return Err("The total cannot be zero.".into());
                    }
                    value / other * 100.0
                }
                "Increase by percent" => value * (1.0 + other / 100.0),
                "Decrease by percent" => value * (1.0 - other / 100.0),
                _ => return Err("Choose a percentage calculation.".into()),
            })
        }
        "percentage-change" => {
            let initial = numeric(input, "initial value")?;
            if initial == 0.0 {
                return Err("Percentage change from zero is undefined.".into());
            }
            Ok(Output::text(format!(
                "{}%",
                display(finite(
                    (option(p, "other", "100")? - initial) / initial.abs() * 100.0
                )?)
            )))
        }
        "average-calculator" => statistics(input),
        "weighted-average" => weighted_average(input, parameter(p, "weights", "1, 1")),
        "ratio-calculator" => {
            let a = natural(input, "first integer")?;
            let b = natural(parameter(p, "other", "1080"), "second integer")?;
            let divisor = gcd(a, b);
            if divisor == 0 {
                return Err("At least one ratio component must be nonzero.".into());
            }
            Ok(Output::text(format!("{}:{}", a / divisor, b / divisor)))
        }
        "aspect-ratio" | "resolution-calculator" | "dpi-calculator" => dimensions(id, input, p),
        "gcd-lcm" => gcd_lcm(input),
        "fraction-calculator" => fractions(input, p),
        "modulo-calculator" => {
            let value = integer(input, "value")?;
            let divisor = integer(parameter(p, "divisor", "3"), "divisor")?;
            if divisor <= 0 {
                return Err("The divisor must be a positive integer.".into());
            }
            Ok(Output::text(value.rem_euclid(divisor).to_string()))
        }
        "factorial-calculator" => {
            let n = bounded_integer(input, 0, 34, "n")? as u128;
            let mut value = 1_u128;
            for i in 2..=n {
                value = value.checked_mul(i).ok_or_else(overflow)?;
            }
            Ok(Output::text(value.to_string()))
        }
        "prime-checker" => prime(input),
        "exponent-calculator" => {
            let value = numeric(input, "base")?;
            let degree = option(p, "power", "3")?;
            match parameter(p, "operation", "Root") {
                "Power" => {
                    if value == 0.0 && degree == 0.0 {
                        return Err("Zero raised to zero is not defined by this calculator.".into());
                    }
                    answer(value.powf(degree))
                }
                "Root" => {
                    if degree == 0.0 || degree.fract() != 0.0 || degree.abs() > 1_000_000.0 {
                        return Err("Root degree must be a nonzero integer between -1,000,000 and 1,000,000.".into());
                    }
                    if value < 0.0 {
                        if degree % 2.0 == 0.0 {
                            return Err("An even root of a negative number is not real.".into());
                        }
                        answer(-(-value).powf(1.0 / degree))
                    } else {
                        answer(value.powf(1.0 / degree))
                    }
                }
                _ => Err("Choose Power or Root.".into()),
            }
        }
        "logarithm-calculator" => {
            let value = positive(numeric(input, "value")?, "Value")?;
            let base = positive(option(p, "base", "10")?, "Base")?;
            if base == 1.0 {
                return Err("Logarithm base cannot be 1.".into());
            }
            answer(value.ln() / base.ln())
        }
        "quadratic-solver" => quadratic(input, p),
        "proportion-calculator" => {
            let a = numeric(input, "a")?;
            let b = option(p, "b", "3")?;
            let c = option(p, "c", "4")?;
            if a == 0.0 || b == 0.0 || c == 0.0 {
                return Err(
                    "a, b and c must be nonzero for a finite nonzero denominator x.".into(),
                );
            }
            answer(b / a * c)
        }
        "roman-numerals" => roman(input),
        "date-difference"
        | "add-days"
        | "working-days"
        | "week-number"
        | "unix-timestamp"
        | "iso-8601-formatter"
        | "duration-calculator" => dates(id, input, p),
        "color-tools" | "contrast-checker" | "gradient-generator" => colors(id, input, p),
        "px-to-rem"
        | "viewport-calculator"
        | "grid-calculator"
        | "spacing-calculator"
        | "type-scale"
        | "golden-ratio"
        | "clamp-generator"
        | "responsive-font-calculator"
        | "border-radius"
        | "css-shadow"
        | "text-shadow-generator" => layout(id, input, p),
        _ => Err("This calculator is unavailable.".into()),
    }
}

fn unit(name: &str) -> Option<(u8, f64)> {
    Some(match name {
        "mm" => (0, 0.001),
        "cm" => (0, 0.01),
        "m" => (0, 1.0),
        "km" => (0, 1000.0),
        "in" => (0, 0.0254),
        "ft" => (0, 0.3048),
        "yd" => (0, 0.9144),
        "mi" => (0, 1609.344),
        "nmi" => (0, 1852.0),
        "mg" => (1, 0.000001),
        "g" => (1, 0.001),
        "kg" => (1, 1.0),
        "tonne" => (1, 1000.0),
        "oz" => (1, 0.028349523125),
        "lb" => (1, 0.45359237),
        "stone" => (1, 6.35029318),
        "mm²" => (2, 0.000001),
        "cm²" => (2, 0.0001),
        "m²" => (2, 1.0),
        "km²" => (2, 1_000_000.0),
        "in²" => (2, 0.00064516),
        "ft²" => (2, 0.09290304),
        "yd²" => (2, 0.83612736),
        "acre" => (2, 4046.8564224),
        "hectare" => (2, 10_000.0),
        "mL" => (3, 0.001),
        "L" => (3, 1.0),
        "m³" => (3, 1000.0),
        "US fl oz" => (3, 0.0295735295625),
        "US cup" => (3, 0.2365882365),
        "US pint" => (3, 0.473176473),
        "US gallon" => (3, 3.785411784),
        "imperial gallon" => (3, 4.54609),
        "m/s" => (4, 1.0),
        "km/h" => (4, 1.0 / 3.6),
        "mph" => (4, 0.44704),
        "ft/s" => (4, 0.3048),
        "knots" => (4, 1852.0 / 3600.0),
        "bit" => (5, 0.125),
        "byte" => (5, 1.0),
        "kB" => (5, 1e3),
        "MB" => (5, 1e6),
        "GB" => (5, 1e9),
        "TB" => (5, 1e12),
        "KiB" => (5, 1024.0),
        "MiB" => (5, 1048576.0),
        "GiB" => (5, 1073741824.0),
        "TiB" => (5, 1099511627776.0),
        "second" => (6, 1.0),
        "minute" => (6, 60.0),
        "hour" => (6, 3600.0),
        "day" => (6, 86400.0),
        "week" => (6, 604800.0),
        _ => return None,
    })
}
fn convert_units(id: &str, input: &str, p: &Parameters) -> Result<Output, String> {
    let defaults = match id {
        "length-converter" => ("m", "ft"),
        "weight-converter" => ("kg", "lb"),
        "area-converter" => ("m²", "ft²"),
        "volume-converter" => ("L", "US gallon"),
        "speed-converter" => ("km/h", "mph"),
        "bytes-converter" => ("byte", "KiB"),
        "temperature-converter" => ("Celsius", "Fahrenheit"),
        _ => ("m", "cm"),
    };
    let from = parameter(p, "from", defaults.0);
    let to = parameter(p, "to", defaults.1);
    let value = numeric(input, "value")?;
    let result = if TEMP.contains(&from) || TEMP.contains(&to) {
        if !TEMP.contains(&from) || !TEMP.contains(&to) {
            return Err("Choose units of the same measurement type.".into());
        }
        let kelvin = match from {
            "Celsius" => value + 273.15,
            "Fahrenheit" => (value - 32.0) * (5.0 / 9.0) + 273.15,
            _ => value,
        };
        if kelvin < -1e-10 {
            return Err("Temperature cannot be below absolute zero.".into());
        }
        let kelvin = kelvin.max(0.0);
        match to {
            "Celsius" => kelvin - 273.15,
            "Fahrenheit" => (kelvin - 273.15) * (9.0 / 5.0) + 32.0,
            _ => kelvin,
        }
    } else {
        let a = unit(from).ok_or_else(|| "Choose a supported source unit.".to_owned())?;
        let b = unit(to).ok_or_else(|| "Choose a supported output unit.".to_owned())?;
        if a.0 != b.0 {
            return Err("Choose units of the same measurement type.".into());
        }
        nonnegative(value, "Value")? * (a.1 / b.1)
    };
    Ok(Output::text(format!("{} {}", display(finite(result)?), to)))
}

fn convert_base(input: &str, p: &Parameters) -> Result<Output, String> {
    let from = bounded_integer(parameter(p, "from", "16"), 2, 36, "Input base")? as u32;
    let to = bounded_integer(parameter(p, "to", "10"), 2, 36, "Output base")? as u128;
    let raw = input.trim();
    let negative = raw.starts_with('-');
    let raw = raw
        .strip_prefix('-')
        .or_else(|| raw.strip_prefix('+'))
        .unwrap_or(raw);
    if raw.is_empty() {
        return Err("Enter an integer without a base prefix.".into());
    }
    let mut number = u128::from_str_radix(raw, from)
        .map_err(|_| "The digits do not fit the chosen base or the 128-bit range.".to_owned())?;
    let nonzero = number != 0;
    let mut digits = Vec::new();
    loop {
        let digit = (number % to) as u8;
        digits.push(if digit < 10 {
            (b'0' + digit) as char
        } else {
            (b'A' + digit - 10) as char
        });
        number /= to;
        if number == 0 {
            break;
        }
    }
    if negative && nonzero {
        digits.push('-');
    }
    Ok(Output::text(digits.into_iter().rev().collect::<String>()))
}

fn statistics(input: &str) -> Result<Output, String> {
    let mut values = number_list(input)?;
    let scale = values.iter().copied().map(f64::abs).fold(0.0, f64::max);
    let n = values.len() as f64;
    let mean = if scale == 0.0 {
        0.0
    } else {
        values.iter().map(|v| *v / scale / n).sum::<f64>() * scale
    };
    finite(mean)?;
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    let median = if values.len() % 2 == 0 {
        values[middle - 1] / 2.0 + values[middle] / 2.0
    } else {
        values[middle]
    };
    let variance_scaled = if scale == 0.0 {
        0.0
    } else {
        values
            .iter()
            .map(|v| {
                let d = *v / scale - mean / scale;
                d * d / n
            })
            .sum::<f64>()
    };
    let stddev = finite(variance_scaled.sqrt() * scale)?;
    let sample = if values.len() > 1 {
        display(finite(stddev * (n / (n - 1.0)).sqrt())?)
    } else {
        "Undefined for one value".into()
    };
    Ok(Output::text(format!(
        "Count: {}\nMean: {}\nMedian: {}\nMinimum: {}\nMaximum: {}\nRange: {}\nPopulation standard deviation: {}\nSample standard deviation: {}",
        values.len(),
        display(mean),
        display(median),
        display(values[0]),
        display(values[values.len() - 1]),
        display(finite(values[values.len() - 1] - values[0])?),
        display(stddev),
        sample
    )))
}
fn weighted_average(input: &str, weights: &str) -> Result<Output, String> {
    let values = number_list(input)?;
    let weights = number_list(weights)?;
    if values.len() != weights.len() {
        return Err("Provide one weight for each value.".into());
    }
    for w in &weights {
        nonnegative(*w, "Weight")?;
    }
    let max_weight = weights.iter().copied().fold(0.0, f64::max);
    positive(max_weight, "Total weight")?;
    let sum = weights.iter().map(|w| *w / max_weight).sum::<f64>();
    let scale = values.iter().copied().map(f64::abs).fold(0.0, f64::max);
    if scale == 0.0 {
        return answer(0.0);
    }
    answer(
        values
            .iter()
            .zip(&weights)
            .map(|(v, w)| (*v / scale) * (*w / max_weight) / sum)
            .sum::<f64>()
            * scale,
    )
}
fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let remainder = a % b;
        a = b;
        b = remainder;
    }
    a
}
fn dimensions(id: &str, input: &str, p: &Parameters) -> Result<Output, String> {
    let width = bounded_integer(input, 1, 1_000_000_000, "Width")? as u128;
    let height = bounded_integer(
        parameter(
            p,
            "height",
            if id == "dpi-calculator" {
                "2000"
            } else {
                "1080"
            },
        ),
        1,
        1_000_000_000,
        "Height",
    )? as u128;
    let divisor = gcd(width, height);
    match id {
        "aspect-ratio" => {
            let target = positive(option(p, "target", "1280")?, "New width")?;
            let target_height = finite(target * (height as f64 / width as f64))?;
            Ok(Output::text(format!(
                "Aspect ratio: {}:{}\nNew dimensions: {} × {} px\nRounded height: {} px",
                width / divisor,
                height / divisor,
                display(target),
                display(target_height),
                target_height.round()
            )))
        }
        "resolution-calculator" => {
            let channels =
                bounded_integer(parameter(p, "channels", "4"), 1, 8, "Bytes per pixel")? as u128;
            let pixels = width * height;
            Ok(Output::text(format!(
                "Pixels: {pixels}\nMegapixels: {}\nUncompressed bytes: {}\nUncompressed MiB: {}\nExcludes headers, metadata and padding.",
                display(pixels as f64 / 1e6),
                pixels * channels,
                display((pixels * channels) as f64 / 1048576.0)
            )))
        }
        _ => {
            let dpi = positive(option(p, "dpi", "300")?, "Pixels per inch")?;
            let w = finite(width as f64 / dpi)?;
            let h = finite(height as f64 / dpi)?;
            Ok(Output::text(format!(
                "Inches: {} × {}\nCentimetres: {} × {}",
                display(w),
                display(h),
                display(finite(w * 2.54)?),
                display(finite(h * 2.54)?)
            )))
        }
    }
}
fn gcd_lcm(input: &str) -> Result<Output, String> {
    let mut g = 0;
    let mut l = 1;
    let mut count = 0;
    for token in input
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|s| !s.is_empty())
    {
        count += 1;
        if count > 10_000 {
            return Err("Use at most 10,000 integers.".into());
        }
        let n = natural(token, "each value")?;
        g = gcd(g, n);
        l = if l == 0 || n == 0 {
            0
        } else {
            (l / gcd(l, n)).checked_mul(n).ok_or_else(overflow)?
        };
    }
    if count == 0 {
        return Err("Enter at least one integer.".into());
    }
    Ok(Output::text(format!("GCD: {g}\nLCM: {l}")))
}
fn parse_fraction(value: &str) -> Result<(i128, i128), String> {
    let parts: Vec<_> = value.trim().split('/').collect();
    if parts.len() > 2 {
        return Err("Use a fraction such as -3/4, or an integer.".into());
    }
    let n = bounded_integer(parts[0], -1_000_000_000_000, 1_000_000_000_000, "Numerator")?;
    let d = if parts.len() == 2 {
        bounded_integer(
            parts[1],
            -1_000_000_000_000,
            1_000_000_000_000,
            "Denominator",
        )?
    } else {
        1
    };
    if d == 0 {
        return Err("A fraction denominator cannot be zero.".into());
    }
    Ok(if d < 0 { (-n, -d) } else { (n, d) })
}
fn fractions(input: &str, p: &Parameters) -> Result<Output, String> {
    let (a, b) = parse_fraction(input)?;
    let (c, d) = parse_fraction(parameter(p, "other", "1/6"))?;
    let (mut n, mut denominator) = match parameter(p, "operation", "Add") {
        "Add" => (a * d + c * b, b * d),
        "Subtract" => (a * d - c * b, b * d),
        "Multiply" => (a * c, b * d),
        "Divide" => {
            if c == 0 {
                return Err("Cannot divide by zero.".into());
            }
            (a * d, b * c)
        }
        _ => return Err("Choose a fraction operation.".into()),
    };
    if denominator < 0 {
        n = -n;
        denominator = -denominator;
    }
    let common = gcd(n.unsigned_abs(), denominator as u128) as i128;
    n /= common;
    denominator /= common;
    Ok(Output::text(format!(
        "{n}/{denominator}\nDecimal: {}",
        display(n as f64 / denominator as f64)
    )))
}
fn prime(input: &str) -> Result<Output, String> {
    let n = bounded_integer(input, 0, 1_000_000_000_000, "Integer")? as u64;
    if n < 2 {
        return Ok(Output::text(format!(
            "{n} is not prime. Prime numbers are integers greater than 1."
        )));
    }
    let mut divisor = 2;
    while divisor <= n / divisor {
        if n.is_multiple_of(divisor) {
            return Ok(Output::text(format!(
                "{n} is composite: {divisor} × {}",
                n / divisor
            )));
        }
        divisor = if divisor == 2 { 3 } else { divisor + 2 };
    }
    Ok(Output::text(format!("{n} is prime.")))
}
fn quadratic(input: &str, p: &Parameters) -> Result<Output, String> {
    let a = numeric(input, "a")?;
    let b = option(p, "b", "-3")?;
    let c = option(p, "c", "2")?;
    if a == 0.0 {
        return if b != 0.0 {
            Ok(Output::text(format!(
                "Linear equation: x = {}",
                display(finite(-c / b)?)
            )))
        } else if c == 0.0 {
            Ok(Output::text("Every real number is a solution."))
        } else {
            Ok(Output::text("No solution."))
        };
    }
    if c == 0.0 {
        return Ok(Output::text(format!(
            "x₁ = 0\nx₂ = {}",
            display(finite(-b / a)?)
        )));
    }
    // Normalize extreme magnitudes before the discriminant, but avoid introducing
    // rounding into ordinary integer-coefficient equations unnecessarily.
    let magnitude = a.abs().max(b.abs()).max(c.abs());
    let scale = if (1e-150..=1e150).contains(&magnitude) {
        1.0
    } else {
        magnitude
    };
    let a = a / scale;
    let b = b / scale;
    let c = c / scale;
    if a == 0.0 {
        return Err(
            "Coefficient magnitudes differ too much for reliable floating-point roots.".into(),
        );
    }
    let disc = b * b - 4.0 * a * c;
    if disc < 0.0 {
        let real = finite(-b / (2.0 * a))?;
        let imag = finite((-disc).sqrt() / (2.0 * a.abs()))?;
        return Ok(Output::text(format!(
            "x = {} + {}i\nx = {} - {}i",
            display(real),
            display(imag),
            display(real),
            display(imag)
        )));
    }
    if disc == 0.0 {
        return Ok(Output::text(format!(
            "Repeated root: x = {}",
            display(finite(-b / (2.0 * a))?)
        )));
    }
    let q = -0.5 * (b + disc.sqrt().copysign(b));
    let x1 = finite(q / a)?;
    let x2 = finite(c / q)?;
    Ok(Output::text(format!(
        "x₁ = {}\nx₂ = {}",
        display(x1),
        display(x2)
    )))
}
const ROMAN: &[(u32, &str)] = &[
    (1000, "M"),
    (900, "CM"),
    (500, "D"),
    (400, "CD"),
    (100, "C"),
    (90, "XC"),
    (50, "L"),
    (40, "XL"),
    (10, "X"),
    (9, "IX"),
    (5, "V"),
    (4, "IV"),
    (1, "I"),
];
fn roman_encode(mut n: u32) -> String {
    let mut out = String::new();
    for (v, s) in ROMAN {
        while n >= *v {
            out.push_str(s);
            n -= v;
        }
    }
    out
}
fn roman(input: &str) -> Result<Output, String> {
    let raw = input.trim();
    if let Ok(n) = raw.parse::<u32>() {
        if !(1..=3999).contains(&n) {
            return Err("Use an integer from 1 to 3999.".into());
        }
        return Ok(Output::text(roman_encode(n)));
    }
    if raw.len() > 20 {
        return Err("Enter a canonical Roman numeral from I to MMMCMXCIX.".into());
    }
    let upper = raw.to_ascii_uppercase();
    let mut rest = upper.as_str();
    let mut total = 0;
    for (v, s) in ROMAN {
        while let Some(next) = rest.strip_prefix(s) {
            rest = next;
            total += v;
        }
    }
    if !rest.is_empty() || !(1..=3999).contains(&total) || roman_encode(total) != upper {
        return Err("Enter a canonical Roman numeral, for example XIV rather than XIIII.".into());
    }
    Ok(Output::text(total.to_string()))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Date {
    year: i64,
    month: usize,
    day: i64,
}
fn leap(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}
fn year_days(year: i64) -> i64 {
    let y = year - 1;
    365 * y + y / 4 - y / 100 + y / 400
}
fn month_days(year: i64, month: usize) -> i64 {
    match month {
        2 => {
            if leap(year) {
                29
            } else {
                28
            }
        }
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
impl Date {
    fn parse(input: &str) -> Result<Self, String> {
        let s = input.trim();
        if !s.is_ascii()
            || s.len() != 10
            || s.as_bytes().iter().enumerate().any(|(index, byte)| {
                if index == 4 || index == 7 {
                    *byte != b'-'
                } else {
                    !byte.is_ascii_digit()
                }
            })
        {
            return Err("Use a Gregorian date in YYYY-MM-DD format, years 0001–9999.".into());
        }
        let year = s[..4]
            .parse::<i64>()
            .map_err(|_| "Invalid year.".to_owned())?;
        let month = s[5..7]
            .parse::<usize>()
            .map_err(|_| "Invalid month.".to_owned())?;
        let day = s[8..]
            .parse::<i64>()
            .map_err(|_| "Invalid day.".to_owned())?;
        if !(1..=9999).contains(&year)
            || !(1..=12).contains(&month)
            || !(1..=month_days(year, month)).contains(&day)
        {
            return Err("That calendar date does not exist.".into());
        }
        Ok(Self { year, month, day })
    }
    fn ordinal(self) -> i64 {
        year_days(self.year)
            + (1..self.month)
                .map(|m| month_days(self.year, m))
                .sum::<i64>()
            + self.day
            - 1
    }
    fn from_ordinal(ordinal: i64) -> Result<Self, String> {
        if ordinal < 0 || ordinal >= year_days(10000) {
            return Err("The resulting date must be between years 0001 and 9999.".into());
        }
        let (mut low, mut high) = (1, 10000);
        while low + 1 < high {
            let mid = (low + high) / 2;
            if year_days(mid) <= ordinal {
                low = mid;
            } else {
                high = mid;
            }
        }
        let mut remainder = ordinal - year_days(low);
        let mut month = 1;
        while remainder >= month_days(low, month) {
            remainder -= month_days(low, month);
            month += 1;
        }
        Ok(Self {
            year: low,
            month,
            day: remainder + 1,
        })
    }
    fn label(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
    fn weekday(self) -> i64 {
        self.ordinal() % 7
    }
}
const UNIX_EPOCH_ORDINAL: i64 = 719162;
fn utc_seconds(input: &str) -> Result<i64, String> {
    let s = input.trim().strip_suffix('Z').unwrap_or(input.trim());
    if s.len() == 10 {
        return Ok((Date::parse(s)?.ordinal() - UNIX_EPOCH_ORDINAL) * 86400);
    }
    if !s.is_ascii()
        || s.len() != 19
        || !(s.as_bytes()[10] == b'T' || s.as_bytes()[10] == b' ')
        || s.as_bytes()[13] != b':'
        || s.as_bytes()[16] != b':'
    {
        return Err("Use YYYY-MM-DD HH:MM:SS or YYYY-MM-DDTHH:MM:SSZ, in UTC.".into());
    }
    let date = Date::parse(&s[..10])?;
    if s.as_bytes()[11..]
        .iter()
        .enumerate()
        .any(|(index, byte)| index != 2 && index != 5 && !byte.is_ascii_digit())
    {
        return Err("Hours, minutes and seconds must each contain two digits.".into());
    }
    let h = bounded_integer(&s[11..13], 0, 23, "Hour")? as i64;
    let m = bounded_integer(&s[14..16], 0, 59, "Minute")? as i64;
    let sec = bounded_integer(&s[17..19], 0, 59, "Second")? as i64;
    Ok((date.ordinal() - UNIX_EPOCH_ORDINAL) * 86400 + h * 3600 + m * 60 + sec)
}
fn format_utc(seconds: i64) -> Result<String, String> {
    let days = seconds.div_euclid(86400);
    let time = seconds.rem_euclid(86400);
    let date = Date::from_ordinal(days.checked_add(UNIX_EPOCH_ORDINAL).ok_or_else(overflow)?)?;
    Ok(format!(
        "{}T{:02}:{:02}:{:02}Z",
        date.label(),
        time / 3600,
        (time / 60) % 60,
        time % 60
    ))
}
fn duration(input: &str) -> Result<i128, String> {
    let raw = input.trim();
    let negative = raw.starts_with('-');
    let raw = raw
        .strip_prefix('-')
        .or_else(|| raw.strip_prefix('+'))
        .unwrap_or(raw);
    let parts: Vec<_> = raw.split(':').collect();
    if parts.len() != 3 {
        return Err("Use a duration in hours:minutes:seconds, for example 01:30:00.".into());
    }
    let h = bounded_integer(parts[0], 0, 1_000_000_000, "Hours")?;
    let m = bounded_integer(parts[1], 0, 59, "Minutes")?;
    let s = bounded_integer(parts[2], 0, 59, "Seconds")?;
    let value = h * 3600 + m * 60 + s;
    Ok(if negative { -value } else { value })
}
fn dates(id: &str, input: &str, p: &Parameters) -> Result<Output, String> {
    match id {
        "unix-timestamp" => match parameter(p, "mode", "Seconds to UTC") {
            "Seconds to UTC" => {
                let s = input.trim().parse::<i64>().map_err(|_| {
                    "Enter whole Unix seconds within the supported date range.".to_owned()
                })?;
                Ok(Output::text(format_utc(s)?))
            }
            "UTC to seconds" => Ok(Output::text(utc_seconds(input)?.to_string())),
            _ => Err("Choose a timestamp direction.".into()),
        },
        "iso-8601-formatter" => Ok(Output::text(format_utc(utc_seconds(input)?)?)),
        "duration-calculator" => {
            let a = duration(input)?;
            let b = duration(parameter(p, "other", "00:45:00"))?;
            let seconds = match parameter(p, "operation", "Add") {
                "Add" => a + b,
                "Subtract" => a - b,
                _ => return Err("Choose Add or Subtract.".into()),
            };
            let abs = seconds.unsigned_abs();
            let sign = if seconds < 0 { "-" } else { "" };
            Ok(Output::text(format!(
                "{sign}{:02}:{:02}:{:02}\nTotal seconds: {seconds}",
                abs / 3600,
                (abs / 60) % 60,
                abs % 60
            )))
        }
        _ => {
            let start = Date::parse(input)?;
            match id {
                "add-days" => {
                    let delta =
                        bounded_integer(parameter(p, "days", "7"), -3_652_058, 3_652_058, "Days")?
                            as i64;
                    Ok(Output::text(
                        Date::from_ordinal(start.ordinal() + delta)?.label(),
                    ))
                }
                "week-number" => {
                    let thursday = Date::from_ordinal(start.ordinal() + 3 - start.weekday())?;
                    let jan4 = Date {
                        year: thursday.year,
                        month: 1,
                        day: 4,
                    };
                    let monday = jan4.ordinal() - jan4.weekday();
                    let week = (start.ordinal() - monday) / 7 + 1;
                    Ok(Output::text(format!(
                        "{:04}-W{:02}\nISO weekday: {} (Monday = 1)",
                        thursday.year,
                        week,
                        start.weekday() + 1
                    )))
                }
                "date-difference" | "working-days" => {
                    let end = Date::parse(parameter(p, "end", "2026-12-31"))?;
                    let days = end.ordinal() - start.ordinal();
                    if id == "date-difference" {
                        return Ok(Output::text(format!(
                            "{days} calendar days\n{} full weeks and {} days (absolute difference)",
                            days.abs() / 7,
                            days.abs() % 7
                        )));
                    }
                    if days < 0 {
                        return Err(
                            "For working days, the end date must not precede the start date."
                                .into(),
                        );
                    }
                    let count = days / 7 * 5
                        + (0..days % 7)
                            .filter(|offset| (start.weekday() + offset) % 7 < 5)
                            .count() as i64;
                    Ok(Output::text(format!(
                        "{count} weekdays\nStart inclusive; end exclusive. Saturday and Sunday excluded; holidays included."
                    )))
                }
                _ => Err("This date operation is unavailable.".into()),
            }
        }
    }
}

fn parse_color(input: &str) -> Result<[u8; 3], String> {
    let raw = input.trim();
    let hex = raw.strip_prefix('#').unwrap_or(raw);
    if !hex.is_ascii()
        || !hex.bytes().all(|b| b.is_ascii_hexdigit())
        || !(hex.len() == 3 || hex.len() == 6)
    {
        return Err("Use an opaque HEX color such as #369 or #336699.".into());
    }
    let full = if hex.len() == 3 {
        hex.chars().flat_map(|c| [c, c]).collect::<String>()
    } else {
        hex.to_owned()
    };
    let mut result = [0_u8; 3];
    for (i, channel) in result.iter_mut().enumerate() {
        *channel = u8::from_str_radix(&full[i * 2..i * 2 + 2], 16)
            .map_err(|_| "Invalid HEX color.".to_owned())?;
    }
    Ok(result)
}
fn hex_color(rgb: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2])
}
// W3C WCAG 2.2 relative luminance, opaque sRGB. No alpha compositing is implied.
// https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html
fn luminance(rgb: [u8; 3]) -> f64 {
    let linear = rgb.map(|v| {
        let c = f64::from(v) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    });
    linear[0] * 0.2126 + linear[1] * 0.7152 + linear[2] * 0.0722
}
fn colors(id: &str, input: &str, p: &Parameters) -> Result<Output, String> {
    let rgb = parse_color(input)?;
    if id == "contrast-checker" {
        let bg = parse_color(parameter(p, "background", "#ffffff"))?;
        let a = luminance(rgb);
        let b = luminance(bg);
        let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
        let status = |threshold| if ratio >= threshold { "Pass" } else { "Fail" };
        return Ok(Output::text(format!(
            "Contrast ratio: {ratio:.4}:1\nAA normal text (4.5:1): {}\nAA large text (3:1): {}\nAAA normal text (7:1): {}\nAAA large text (4.5:1): {}\nLarge text: at least 18pt, or 14pt bold. Thresholds use the unrounded ratio; opaque sRGB colors only.",
            status(4.5),
            status(3.0),
            status(7.0),
            status(4.5)
        )));
    }
    if id == "gradient-generator" {
        let end = parse_color(parameter(p, "end", "#eeeeee"))?;
        let angle = option(p, "angle", "90")?.rem_euclid(360.0);
        return Ok(Output {
            text: format!(
                "background: linear-gradient({}deg, {}, {});",
                display(angle),
                hex_color(rgb),
                hex_color(end)
            ),
            extension: "css",
        });
    }
    let [r, g, b] = rgb.map(|v| f64::from(v) / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let light = (max + min) / 2.0;
    let hue = if delta == 0.0 {
        0.0
    } else if max == r {
        60.0 * ((g - b) / delta).rem_euclid(6.0)
    } else if max == g {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };
    let sat = if delta == 0.0 {
        0.0
    } else {
        delta / (1.0 - (2.0 * light - 1.0).abs())
    };
    let hsv = if max == 0.0 { 0.0 } else { delta / max };
    Ok(Output::text(format!(
        "HEX: {}\nRGB: rgb({}, {}, {})\nHSL: hsl({hue:.4}, {:.4}%, {:.4}%)\nHSV: ({hue:.4}°, {:.4}%, {:.4}%)\nRelative luminance: {:.8}",
        hex_color(rgb),
        rgb[0],
        rgb[1],
        rgb[2],
        sat * 100.0,
        light * 100.0,
        hsv * 100.0,
        max * 100.0,
        luminance(rgb)
    )))
}
fn css_number(value: f64) -> Result<String, String> {
    finite(value)?;
    if value.abs() > 1_000_000.0 {
        return Err("CSS values must be within ±1,000,000.".into());
    }
    Ok(display(value))
}
fn layout(id: &str, input: &str, p: &Parameters) -> Result<Output, String> {
    let value = numeric(input, "input")?;
    match id {
        "px-to-rem" => {
            let root = positive(option(p, "root", "16")?, "Reference font size")?;
            let (result, unit) = match parameter(p, "mode", "px to rem/em") {
                "px to rem/em" => (value / root, "rem/em"),
                "rem/em to px" => (value * root, "px"),
                _ => return Err("Choose a size conversion direction.".into()),
            };
            Ok(Output::text(format!("{} {unit}", display(finite(result)?))))
        }
        "viewport-calculator" => {
            let width = positive(option(p, "width", "1440")?, "Viewport width")?;
            let height = positive(option(p, "height", "900")?, "Viewport height")?;
            let unit = parameter(p, "unit", "vw");
            let dimension = match unit {
                "vw" => width,
                "vh" => height,
                "vmin" => width.min(height),
                "vmax" => width.max(height),
                _ => return Err("Choose a viewport unit.".into()),
            };
            let (result, out_unit) = match parameter(p, "mode", "px to viewport") {
                "px to viewport" => (value / dimension * 100.0, unit),
                "viewport to px" => (value / 100.0 * dimension, "px"),
                _ => return Err("Choose a viewport conversion direction.".into()),
            };
            Ok(Output::text(format!(
                "{} {out_unit}",
                display(finite(result)?)
            )))
        }
        "grid-calculator" => {
            nonnegative(value, "Spacing")?;
            Ok(Output::text(format!(
                "Lower: {} px\nNearest: {} px\nUpper: {} px",
                display(finite((value / 8.0).floor() * 8.0)?),
                display(finite((value / 8.0).round() * 8.0)?),
                display(finite((value / 8.0).ceil() * 8.0)?)
            )))
        }
        "spacing-calculator" => {
            positive(value, "Base spacing")?;
            let steps = bounded_integer(parameter(p, "steps", "12"), 1, 24, "Steps")?;
            let mut out = String::new();
            for i in 0..=steps {
                out.push_str(&format!("{i}: {} px\n", display(finite(value * i as f64)?)));
            }
            Ok(Output::text(out))
        }
        "type-scale" => {
            positive(value, "Base size")?;
            let ratio = option(p, "ratio", "1.25")?;
            if ratio <= 1.0 || ratio > 1000.0 {
                return Err("Scale ratio must be greater than 1 and at most 1000.".into());
            }
            let steps = bounded_integer(parameter(p, "steps", "5"), 1, 12, "Steps")? as i32;
            let mut out = String::new();
            for i in -steps..=steps {
                out.push_str(&format!(
                    "{i:+}: {} px\n",
                    display(finite(value * ratio.powi(i))?)
                ));
            }
            Ok(Output::text(out))
        }
        "golden-ratio" => {
            positive(value, "Total length")?;
            let phi = (1.0 + 5.0_f64.sqrt()) / 2.0;
            let major = value / phi;
            Ok(Output::text(format!(
                "Larger part: {}\nSmaller part: {}\nRatio φ: {}",
                display(major),
                display(value - major),
                display(phi)
            )))
        }
        "clamp-generator" | "responsive-font-calculator" => {
            nonnegative(value, "Minimum size")?;
            let max = nonnegative(option(p, "max", "32")?, "Maximum size")?;
            if max < value {
                return Err("Maximum size must be at least the minimum size.".into());
            }
            let lo = positive(option(p, "min_width", "320")?, "Minimum viewport")?;
            let hi = positive(option(p, "max_width", "1280")?, "Maximum viewport")?;
            if hi <= lo {
                return Err("Maximum viewport must exceed the minimum viewport.".into());
            }
            let root = positive(option(p, "root", "16")?, "Root size")?;
            let slope = finite((max - value) / (hi - lo))?;
            let intercept = finite(value - slope * lo)?;
            let css = format!(
                "font-size: clamp({}rem, calc({}rem + {}vw), {}rem);",
                css_number(value / root)?,
                css_number(intercept / root)?,
                css_number(slope * 100.0)?,
                css_number(max / root)?
            );
            if id == "clamp-generator" {
                return Ok(Output {
                    text: css,
                    extension: "css",
                });
            }
            let mut out = css;
            out.push_str("\n\nCalculated sizes at the supplied root font size:\n");
            for i in 0..=4 {
                let width = lo + (hi - lo) * (f64::from(i) / 4.0);
                out.push_str(&format!(
                    "{} px viewport: {} px text\n",
                    display(width),
                    display(finite((intercept + slope * width).clamp(value, max))?)
                ));
            }
            Ok(Output::text(out))
        }
        "border-radius" => {
            let corners = [
                value,
                option(p, "top_right", "8")?,
                option(p, "bottom_right", "8")?,
                option(p, "bottom_left", "8")?,
            ];
            let mut pieces = Vec::new();
            for corner in corners {
                pieces.push(format!("{}px", css_number(nonnegative(corner, "Radius")?)?));
            }
            Ok(Output {
                text: format!("border-radius: {};", pieces.join(" ")),
                extension: "css",
            })
        }
        "css-shadow" | "text-shadow-generator" => {
            let y = option(p, "y", if id == "css-shadow" { "4" } else { "1" })?;
            let blur = nonnegative(
                option(p, "blur", if id == "css-shadow" { "12" } else { "2" })?,
                "Blur",
            )?;
            let color = hex_color(parse_color(parameter(p, "color", "#777777"))?);
            let x = css_number(value)?;
            let y = css_number(y)?;
            let blur = css_number(blur)?;
            let css = if id == "text-shadow-generator" {
                format!("text-shadow: {x}px {y}px {blur}px {color};")
            } else {
                let spread = css_number(option(p, "spread", "0")?)?;
                let inset = if parameter(p, "inset", "Outside") == "Inset" {
                    "inset "
                } else {
                    ""
                };
                format!("box-shadow: {inset}{x}px {y}px {blur}px {spread}px {color};")
            };
            Ok(Output {
                text: css,
                extension: "css",
            })
        }
        _ => Err("This layout calculation is unavailable.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn params(values: &[(&str, &str)]) -> Parameters {
        values
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }
    fn execute(id: &str, input: &str, p: &[(&str, &str)]) -> String {
        run(id, input, &params(p)).expect("valid fixture").text
    }
    #[test]
    fn conversion_constants_and_temperature_domains() {
        assert_eq!(
            execute("length-converter", "1", &[("from", "in"), ("to", "mm")]),
            "25.4 mm"
        );
        assert_eq!(
            execute("bytes-converter", "1", &[("from", "KiB"), ("to", "bit")]),
            "8192 bit"
        );
        assert_eq!(
            execute("temperature-converter", "-40", &[]),
            "-40 Fahrenheit"
        );
        assert!(run("temperature-converter", "-274", &Parameters::new()).is_err());
        assert!(
            run(
                "unit-converter",
                "1",
                &params(&[("from", "m"), ("to", "kg")])
            )
            .is_err()
        );
        assert!(run("length-converter", "NaN", &Parameters::new()).is_err());
        assert_eq!(
            execute(
                "volume-converter",
                "1",
                &[("from", "US gallon"), ("to", "L")]
            ),
            "3.785411784 L"
        );
    }
    #[test]
    fn exact_integer_operations_and_invalid_domains() {
        assert_eq!(execute("number-base-converter", "-FF", &[]), "-255");
        assert_eq!(
            execute(
                "number-base-converter",
                "340282366920938463463374607431768211455",
                &[("from", "10"), ("to", "16")]
            ),
            "FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF"
        );
        assert!(run("number-base-converter", "2", &params(&[("from", "2")])).is_err());
        assert_eq!(execute("gcd-lcm", "18 24", &[]), "GCD: 6\nLCM: 72");
        assert_eq!(execute("factorial-calculator", "0", &[]), "1");
        assert_eq!(
            execute("factorial-calculator", "34", &[]),
            "295232799039604140847618609643520000000"
        );
        assert!(run("factorial-calculator", "35", &Parameters::new()).is_err());
        assert_eq!(execute("modulo-calculator", "-7", &[]), "2");
        assert!(run("modulo-calculator", "1", &params(&[("divisor", "0")])).is_err());
        assert!(execute("prime-checker", "104729", &[]).ends_with("is prime."));
        assert!(execute("prime-checker", "1000000000000", &[]).contains("composite"));
        assert!(execute("prime-checker", "1", &[]).contains("not prime"));
    }
    #[test]
    fn fractions_handle_sign_zero_and_reduction() {
        assert_eq!(
            execute("fraction-calculator", "1/3", &[]),
            "1/2\nDecimal: 0.5"
        );
        assert_eq!(
            execute("fraction-calculator", "-1/-2", &[("other", "-1/2")]),
            "0/1\nDecimal: 0"
        );
        assert!(run("fraction-calculator", "1/0", &Parameters::new()).is_err());
        assert!(
            run(
                "fraction-calculator",
                "1/2",
                &params(&[("other", "0"), ("operation", "Divide")])
            )
            .is_err()
        );
    }
    #[test]
    fn floating_calculations_reject_nonfinite_and_undefined_values() {
        assert_eq!(
            execute("weighted-average", "10,20", &[("weights", "1,3")]),
            "17.5"
        );
        assert!(run("weighted-average", "10,20", &params(&[("weights", "1,-1")])).is_err());
        assert!(run("weighted-average", "10,20", &params(&[("weights", "0,0")])).is_err());
        assert!(run("percentage-change", "0", &Parameters::new()).is_err());
        assert_eq!(execute("percentage-change", "80", &[]), "25%");
        assert!(run("exponent-calculator", "-16", &params(&[("power", "2")])).is_err());
        let cube = execute("exponent-calculator", "-27", &[])
            .parse::<f64>()
            .expect("number");
        assert!((cube + 3.0).abs() < 1e-12);
        assert!(run("logarithm-calculator", "10", &params(&[("base", "1")])).is_err());
        assert!(execute("average-calculator", "1, 2, 3, 4", &[]).contains("Median: 2.5"));
        assert!(execute("quadratic-solver", "1", &[]).contains("x₂ = 1"));
        assert!(execute("quadratic-solver", "1", &[("b", "0"), ("c", "1")]).contains("1i"));
    }
    #[test]
    fn roman_numerals_are_canonical() {
        assert_eq!(execute("roman-numerals", "1994", &[]), "MCMXCIV");
        assert_eq!(execute("roman-numerals", "mcmxciv", &[]), "1994");
        for bad in ["IIII", "IC", "", "0", "4000"] {
            assert!(
                run("roman-numerals", bad, &Parameters::new()).is_err(),
                "{bad}"
            );
        }
    }
    #[test]
    fn calendar_boundaries_and_unix_before_epoch() {
        assert_eq!(
            execute("add-days", "2000-02-28", &[("days", "1")]),
            "2000-02-29"
        );
        assert_eq!(
            execute("add-days", "1900-02-28", &[("days", "1")]),
            "1900-03-01"
        );
        assert!(Date::parse("1900-02-29").is_err());
        assert!(Date::parse("2026-02-30").is_err());
        assert!(Date::parse("2026-01-01garbage").is_err());
        assert_eq!(execute("unix-timestamp", "-1", &[]), "1969-12-31T23:59:59Z");
        assert_eq!(
            execute(
                "unix-timestamp",
                "1970-01-01 00:00:00",
                &[("mode", "UTC to seconds")]
            ),
            "0"
        );
        assert_eq!(
            execute("iso-8601-formatter", "2026-12-09", &[]),
            "2026-12-09T00:00:00Z"
        );
        assert!(
            run(
                "iso-8601-formatter",
                "2026-12-09T00:00:60Z",
                &Parameters::new()
            )
            .is_err()
        );
        assert!(execute("week-number", "2021-01-01", &[]).starts_with("2020-W53"));
        assert!(execute("week-number", "2021-01-04", &[]).starts_with("2021-W01"));
        assert!(
            execute("working-days", "2026-12-07", &[("end", "2026-12-14")])
                .starts_with("5 weekdays")
        );
        assert!(execute("duration-calculator", "-00:30:00", &[]).starts_with("00:15:00"));
        for date in [
            "0001-01-01",
            "1900-03-01",
            "2000-02-29",
            "1970-01-01",
            "9999-12-31",
        ] {
            let d = Date::parse(date).expect("date");
            assert_eq!(Date::from_ordinal(d.ordinal()).expect("inverse"), d);
        }
    }
    #[test]
    fn color_contrast_and_safe_css() {
        assert_eq!(parse_color("#369").expect("color"), [51, 102, 153]);
        assert!(parse_color("#00000000").is_err());
        assert!(execute("contrast-checker", "#000", &[]).contains("21.0000:1"));
        assert!(execute("contrast-checker", "#fff", &[]).contains("AA normal text (4.5:1): Fail"));
        assert!(execute("color-tools", "#f00", &[]).contains("hsl(0.0000, 100.0000%, 50.0000%)"));
        assert_eq!(
            execute("gradient-generator", "#123", &[]),
            "background: linear-gradient(90deg, #112233, #EEEEEE);"
        );
        assert!(run("css-shadow", "0", &params(&[("color", "red; url(bad)")])).is_err());
        assert!(run("border-radius", "-1", &Parameters::new()).is_err());
        assert!(
            run(
                "clamp-generator",
                "16",
                &params(&[("min_width", "500"), ("max_width", "400")])
            )
            .is_err()
        );
        assert!(
            execute("responsive-font-calculator", "16", &[])
                .contains("320 px viewport: 16 px text")
        );
        assert_eq!(execute("px-to-rem", "24", &[]), "1.5 rem/em");
    }
}
