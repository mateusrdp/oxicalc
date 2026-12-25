//! The examples of `docs/manual`, worked through in the real window. The manual
//! therefore cannot promise a result that the app does not give.
//!
//! `OXICALC_SCREENSHOTS=1 cargo test -p oxicalc-app manual` also draws its pictures.

use std::path::Path;
use std::time::Duration;

use i_slint_backend_testing::{TestingBackend, TestingBackendOptions, mock_elapsed_time};

use super::*;
use crate::config::ColorTheme;

/// The window's size in the pictures, in logical pixels.
const WINDOW: (f32, f32) = (420.0, 820.0);
/// Physical pixels per logical one, so that text stays sharp on dense screens.
const SCALE: f32 = 1.5;

fn drawing() -> bool {
    std::env::var_os("OXICALC_SCREENSHOTS").is_some()
}

/// Work through a chapter. It gets a thread of its own: Slint's platform belongs to a
/// thread, and the other tests use one that does not draw.
fn chapter(work: fn()) {
    let renderer = drawing().then(|| "software".into());
    let worker = std::thread::spawn(move || {
        let options = TestingBackendOptions {
            mock_time: true,
            renderer_name: renderer,
            ..Default::default()
        };
        slint::platform::set_platform(Box::new(TestingBackend::new(options))).unwrap();
        work();
    });
    if let Err(panic) = worker.join() {
        std::panic::resume_unwind(panic);
    }
}

/// How to fill in a row of a panel.
enum Fill {
    /// Leave it as it is.
    Keep,
    /// Press → until this option shows.
    Pick(&'static str),
    Type(&'static str),
}
use Fill::{Keep, Pick, Type};

fn open(config: Config) -> Calculator {
    let calc = Calculator::start(config, Lists::default());
    calc.resize(WINDOW);
    calc
}

fn exact(topic: Topic) -> Config {
    let mut config = topic_config(topic);
    config.number_format = NumberFormat::Frac;
    config
}

impl Calculator {
    fn resize(&self, (width, height): (f32, f32)) {
        let window = self.ui.window();
        window.dispatch_event(WindowEvent::ScaleFactorChanged {
            scale_factor: SCALE,
        });
        // The testing window ignores the scale factor: `set_size` gives the picture its
        // size, and the event gives the view its own.
        let size = slint::LogicalSize::new(width, height);
        window.set_size(size.to_physical(SCALE));
        window.dispatch_event(WindowEvent::Resized { size });
        // Handlers of a changed size run with the next pass of the event loop.
        mock_elapsed_time(Duration::ZERO);
    }

    /// Type `expression`, press Enter and check the result.
    #[track_caller]
    fn line(&self, expression: &str, result: &str) {
        self.enter(expression);
        assert_eq!(self.result(), result, "{expression}");
    }

    /// Fill in the open panel from its first row on.
    #[track_caller]
    fn fill(&self, rows: &[Fill]) {
        assert!(self.ui.get_panel_open());
        for (index, row) in rows.iter().enumerate() {
            if index > 0 {
                self.press(Key::DownArrow);
            }
            match row {
                Keep => {}
                Type(text) => self.keys(text),
                Pick(option) => {
                    let options = 20;
                    let found = (0..options).any(|_| {
                        let shown = self.rows()[index].value == *option;
                        if !shown {
                            self.press(Key::RightArrow);
                        }
                        shown
                    });
                    assert!(found, "no option {option:?}");
                }
            }
        }
    }

    /// Press Enter in the open panel and check the card it leaves behind.
    #[track_caller]
    fn submit(&self, card: &str) {
        self.press(Key::Return);
        assert!(!self.ui.get_panel_open(), "{}", self.ui.get_panel_error());
        assert_eq!(self.card(), card);
    }

    /// Store the last result in a variable.
    fn store(&self, name: &str) {
        self.control("s");
        self.keys(name);
    }

    /// Save what the window shows as `docs/manual/images/<name>.png`.
    fn picture(&self, name: &str) {
        if !drawing() {
            return;
        }
        let window = self.ui.window();
        // The pointer would leave the last key clicked highlighted.
        window.dispatch_event(WindowEvent::PointerExited);
        mock_elapsed_time(Duration::from_secs(1));
        let shot = window.take_snapshot().unwrap();
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../docs/manual/images")
            .join(format!("{name}.png"));
        let file = std::fs::File::create(path).unwrap();
        let mut encoder = png::Encoder::new(file, shot.width(), shot.height());
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_compression(png::Compression::High);
        let pixels: Vec<u8> = shot
            .as_slice()
            .iter()
            .flat_map(|pixel| [pixel.r, pixel.g, pixel.b])
            .collect();
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&pixels).unwrap();
    }
}

#[test]
fn getting_started() {
    chapter(|| {
        let mut light = config(Mode::Basic);
        light.theme = ColorTheme::Light;
        let calc = open(light);
        calc.line("12*7.5", "90");
        calc.picture("window-light");

        let calc = open(config(Mode::Basic));
        calc.control("m");
        calc.picture("setup");

        let mut folded = config(Mode::Basic);
        folded.keypad_visible = false;
        let calc = open(folded);
        calc.line("1/3*3", "1");
        calc.line("0.1+0.2-0.3", "0");
        calc.line("2^100", "1.2676506E30");
        calc.picture("keypad-folded");

        let phone = open(exact(Topic::Calculate));
        phone.ui.global::<Theme>().set_touch(true);
        phone.resize((360.0, 740.0));
        phone.line("1/3+1/4", "7/12");
        phone.picture("phone-upright");
        phone.resize((740.0, 360.0));
        phone.picture("phone-sideways");
    });
}

#[test]
fn basic_mode() {
    chapter(|| {
        let calc = open(config(Mode::Basic));
        calc.line("(84.5+36.2+12.8)*1.15/4", "38.38125");
        calc.picture("basic-bill");

        let calc = open(config(Mode::Basic));
        calc.line("129.95*70%*90%", "81.8685");
        calc.line("129.95-10%", "129.85");
        calc.picture("basic-percent");

        let calc = open(config(Mode::Basic));
        for item in ["3*4.75", "2*12.4", "6*1.35"] {
            calc.keys(item);
            calc.control("+");
        }
        calc.keys("10");
        calc.control("-");
        calc.picture("basic-memory");
        calc.line("m", "37.15");

        let calc = open(config(Mode::Basic));
        calc.line("sqrt(2.36^2+0.58^2)", "2.430226327");
        calc.picture("basic-root");

        let calc = open(config(Mode::Basic));
        calc.line("8!", "40320");
        calc.picture("basic-factorial");

        let calc = open(config(Mode::Basic));
        calc.line("38.9/612*100", "6.35620915");
        calc.line("*1.89", "12.01323529");
        calc.picture("basic-ans");

        let calc = open(config(Mode::Basic));
        calc.line("2(4.2+3.6)*2.5-1.9", "37.1");
        calc.press(Key::UpArrow);
        for _ in 0.."6)*2.5-1.9".len() - 1 {
            calc.press(Key::LeftArrow);
        }
        calc.press(Key::Backspace);
        calc.press(Key::Backspace);
        calc.press(Key::Backspace);
        calc.keys("4.1");
        assert_eq!(calc.input(), "2(4.2+4.1)*2.5-1.9");
        calc.picture("basic-recall");
        calc.press(Key::Return);
        assert_eq!(calc.result(), "39.6");

        let calc = open(config(Mode::Basic));
        calc.line("240/(12-3*4)", "ERR: DIVIDE BY 0");
        calc.picture("basic-error");
    });
}

#[test]
fn scientific_calculator() {
    chapter(|| {
        let calculator = || open(topic_config(Topic::Calculate));

        let calc = calculator();
        calc.line("25tan(38)+1.6", "21.13214066");
        calc.line("atan(1/12)", "4.763641691");
        calc.picture("sci-trig");

        let calc = open(exact(Topic::Calculate));
        calc.line("(23+5/8-2*3/4)/3", "59/8");
        calc.line("24/cos(30)", "16√3");
        calc.line("1/(√2+√3)", "-√2+√3");
        calc.picture("sci-exact");
        calc.control("f");
        assert_eq!(calc.result(), "0.3178372452");

        let calc = calculator();
        calc.line("10^(1.5(7.8-6.1))", "354.8133892");
        calc.line("-5730ln(0.62)/ln(2)", "3951.751109");
        calc.line("10log(4)", "6.020599913");
        calc.line("4+18exp(-0.05*30)", "8.016342883");
        calc.picture("sci-logs");

        let calc = calculator();
        calc.line("nthroot(3,500)", "7.93700526");
        calc.picture("sci-roots");

        let calc = open(complex_config(ComplexResults::Polar));
        calc.line("40+2π*50*0.15i", "61.81149562∠49.6745249°");
        calc.line("230/ans", "3.720990695∠-49.6745249°");
        calc.line("cos(arg(ans))", "0.6471288164");
        calc.picture("sci-complex");
        let calc = open(complex_config(ComplexResults::Rectangular));
        calc.line("(1+i)^2", "2i");
        calc.line("sqrt(3+4i)", "2+i");
        calc.line("(-8)^(1/3)", "1+1.732050808i");
        calc.line("nthroot(3,-8)", "-2");
        calc.control("p");
        calc.fill(&[Type("1, 4, 13")]);
        calc.submit("x₁ = -2+3i\nx₂ = -2-3i\nIrreducible over the rationals");
        calc.picture("sci-poly-complex");

        let calc = calculator();
        calc.line("deriv(4+18exp(-0.05x),x,0)", "-0.9");
        calc.line("deriv(4+18exp(-0.05x),x,30)", "-0.2008171441");
        calc.line("integral(40exp(-x/20)+5,x,0,60)", "1060.170345");
        calc.picture("sci-calculus");
        let calc = open(exact(Topic::Calculate));
        calc.line("deriv(x^3/3,x,2/3)", "4/9");
        calc.line("deriv(x^3/3,x,2/3,2)", "4/3");
        calc.line("deriv(x*abs(x),x,0)", "ERR: NO DERIVATIVE");
        calc.press(Key::Escape);
        // What the manual warns of.
        calc.line("integral(e^(-(x-300)^2),x,0,5000)", "0");
        calc.line("integral(e^(-(x-300)^2),x,290,310)", "1.772453851");

        let calc = calculator();
        calc.line("49nCr6", "13983816");
        calc.line("8nPr3", "336");
        calc.picture("sci-counting");

        let calc = calculator();
        calc.line("-int(-14.3*110%/1.44)", "11");
        calc.line("round(11*38.75,1)", "426.3");
        calc.line("abs(21.4-22.1)", "0.7");
        calc.line("max(426.3,400)", "426.3");
        calc.picture("sci-rounding");

        let mut engineering = topic_config(Topic::Calculate);
        engineering.notation = crate::config::Notation::Eng;
        let calc = open(engineering);
        calc.line("1/(2π*4700*22E-9)", "1.539216084E3");
        calc.line("5/4700", "1.063829787E-3");
        calc.picture("sci-notation");

        let calc = calculator();
        calc.line("{h}{c}/532E-9/{eV}", "2.330530046");
        calc.line("{GME}/({RE}+408E3)^2", "8.67371964");
        calc.control("k");
        calc.keys("planck");
        calc.picture("sci-constants");

        let calc = calculator();
        calc.line("7.4/2", "3.7");
        calc.store("r");
        calc.line("π*r^2*12", "516.1008411");
        calc.line("2π*r*(r+12)", "364.9902345");
        calc.picture("sci-variables");
        calc.control("s");
        calc.picture("sci-store");

        let mut radians = topic_config(Topic::Calculate);
        radians.angle_unit = AngleUnit::Rad;
        let calc = open(radians);
        calc.control("e");
        calc.fill(&[
            Type("0.125(x-sin(x))*2=1"),
            Type("3"),
            Type("0"),
            Type("2π"),
        ]);
        calc.picture("sci-solver-form");
        calc.submit("0.125(x-sin(x))*2=1\nx = 3.577640012\n7 iterations");
        calc.picture("sci-solver");
        calc.line("0.5(1-cos(ans/2))", "0.6081502559");

        let calc = open(exact(Topic::Calculate));
        calc.control("p");
        calc.fill(&[Type("4, -100, 600, -1000")]);
        calc.picture("sci-poly-form");
        calc.submit("x₁ = 10-5√2 ≈ 2.928932188\nx₂ = 5\nx₃ = 10+5√2 ≈ 17.07106781\nFactored: 4(x-5)(x²-20x+50)");
        calc.picture("sci-poly");
    });
}

/// Open the lists and fill them in from L1 on.
fn with_lists(lists: &[Fill]) -> Calculator {
    let calc = open(topic_config(Topic::Stat));
    calc.control("l");
    calc.fill(lists);
    calc
}

#[test]
fn statistics() {
    chapter(|| {
        let calc = with_lists(&[Type("31, 28, 35, 42, 30, 29, 33, 55, 31, 30")]);
        calc.picture("stat-lists");
        calc.submit("");
        calc.control("1");
        calc.submit("L1 1-Var Stats  n=10\nx̄=34.4  Med=31\nSx=8.275801405  σx=7.851114571\nΣx=344  Σx²=12450\nMin=28  Max=55");
        calc.picture("stat-one-var");

        let calc = with_lists(&[
            Type("-2, 0, 3, 5, 8, 11, 14"),
            Type("92, 85, 74, 68, 55, 46, 33"),
            Type("30, 50, 70, 90, 110"),
            Type("18, 35, 58, 84, 116"),
            Type("1, 2, 4, 8, 16"),
            Type("22, 29, 37, 43, 51"),
        ]);
        calc.submit("");
        calc.control("r");
        calc.picture("stat-regression-form");
        calc.submit("LinReg  y=ax+b  (L1, L2)\na = -3.657932011\nb = 85.09419263\nr=-0.9991863853  r²=0.9983734326");
        calc.picture("stat-linear");
        calc.line("-3.657932011*6+85.09419263", "63.14660056");
        calc.control("r");
        calc.fill(&[Pick("QuadReg  y=ax²+bx+c"), Pick("L3"), Pick("L4")]);
        calc.submit("QuadReg  y=ax²+bx+c  (L3, L4)\na = 0.005892857143\nb = 0.4\nc = 0.6107142857\nr²=0.9999154247");
        calc.picture("stat-quadratic");
        calc.line("0.005892857143*100^2+0.4*100+0.6107142857", "99.53928572");
        calc.control("r");
        calc.fill(&[Pick("LnReg  y=a+b·ln(x)"), Pick("L5"), Pick("L6")]);
        calc.submit(
            "LnReg  y=a+b·ln(x)  (L5, L6)\na = 22\nb = 10.38740429\nr=0.999229287  r²=0.998459168",
        );
        calc.picture("stat-logarithmic");
        calc.line("22+10.38740429ln(32)", "57.99999998");

        let calc = with_lists(&[
            Type("0, 1, 2, 3, 4, 5"),
            Type("120, 155, 198, 260, 335, 430"),
        ]);
        calc.submit("");
        calc.control("r");
        calc.fill(&[Pick("ExpReg  y=a·b^x")]);
        calc.submit("ExpReg  y=a·b^x  (L1, L2)\na = 119.8053612\nb = 1.291974123\nr=0.9999283634  r²=0.9998567319");
        calc.picture("stat-exponential");
        calc.line("119.8053612*1.291974123^7", "719.868151");

        let distribution = |rows: &[Fill], card: &str| {
            let calc = open(topic_config(Topic::Stat));
            calc.control("d");
            calc.fill(rows);
            calc.submit(card);
            calc
        };
        let calc = open(topic_config(Topic::Stat));
        calc.control("d");
        calc.fill(&[
            Pick("Normal"),
            Pick("CDF"),
            Type("10"),
            Type("0.03"),
            Type("9.95"),
        ]);
        calc.picture("stat-normal-form");
        calc.submit("Normal CDF\nμ=10  σ=0.03  x=9.95\n= 0.04779035227");
        calc.store("a");
        calc.control("d");
        calc.fill(&[Keep, Keep, Keep, Keep, Type("10.05")]);
        calc.submit("Normal CDF\nμ=10  σ=0.03  x=10.05\n= 0.9522096477");
        calc.line("ans-a", "0.9044192955");
        calc.picture("stat-normal");

        let calc = distribution(
            &[
                Pick("Binomial"),
                Pick("CDF"),
                Type("160"),
                Type("0.92"),
                Type("150"),
            ],
            "Binomial CDF\nn=160  p=0.92  k=150\n= 0.8315979266",
        );
        calc.picture("stat-binomial");
        let calc = distribution(
            &[Pick("Poisson"), Pick("CDF"), Type("4.2"), Type("6")],
            "Poisson CDF\nλ=4.2  k=6\n= 0.8674639959",
        );
        calc.picture("stat-poisson");
        let calc = distribution(
            &[
                Pick("Student t"),
                Pick("CDF"),
                Type("9"),
                Type("(246.5-250)/(4.1/sqrt(10))"),
            ],
            "Student t CDF\ndf=9  x=-2.69950532\n= 0.01220673346",
        );
        calc.picture("stat-student");
    });
}

/// Open the editor and type matrices from [A] on. Each is its rows, whose number and
/// length give the size.
fn matrices(config: Config, contents: &[&[&'static str]]) -> Calculator {
    let calc = open(config);
    calc.control("g");
    for (index, rows) in contents.iter().enumerate() {
        if index > 0 {
            calc.first_row();
            calc.press(Key::RightArrow);
        }
        let size = |count: usize| ["1", "2", "3", "4"][count - 1];
        let mut fill = vec![
            Keep,
            Pick(size(rows.len())),
            Pick(size(rows[0].split(',').count())),
        ];
        fill.extend(rows.iter().map(|row| Type(row)));
        calc.fill(&fill);
    }
    calc
}

impl Calculator {
    /// Carry out a matrix operation and check the table that shows the result.
    #[track_caller]
    fn work_out(&self, rows: &[Fill], table: &str) {
        self.control("o");
        self.fill(rows);
        self.press(Key::Return);
        assert!(!self.ui.get_panel_open(), "{}", self.ui.get_panel_error());
        assert_eq!(self.table(), table);
    }
}

#[test]
fn matrix_topic() {
    chapter(|| {
        let calc = matrices(
            exact(Topic::Matrix),
            &[&["12, 8, 5, 118", "20, 10, 8, 172", "15, 12, 6, 160.5"]],
        );
        calc.picture("matrix-editor");
        calc.submit("");
        calc.work_out(&[Pick("RREF")], "1 0 0 7/2\n0 1 0 7\n0 0 1 4");
        calc.picture("matrix-rref");

        let calc = matrices(
            topic_config(Topic::Matrix),
            &[
                &["14, 6, 3", "9, 10, 4"],
                &["8.5, 7.9", "31, 33.5", "12, 10.5"],
            ],
        );
        calc.submit("");
        calc.control("o");
        calc.fill(&[Pick("L × R")]);
        calc.picture("matrix-operation-form");
        calc.press(Key::Return);
        assert_eq!(calc.table(), "341 343.1\n434.5 448.1");
        calc.picture("matrix-product");
        calc.work_out(
            &[Pick("Transpose"), Pick("[Ans]")],
            "341 434.5\n343.1 448.1",
        );
        calc.picture("matrix-transpose");

        let calc = matrices(
            exact(Topic::Matrix),
            &[&["1, 1", "0.2, 0.5"], &["600", "180"]],
        );
        calc.submit("");
        calc.work_out(
            &[Pick("Inverse"), Pick("[A]"), Pick("[C]")],
            "5/3 -10/3\n-2/3 10/3",
        );
        calc.picture("matrix-inverse");
        calc.work_out(&[Pick("L × R"), Pick("[C]"), Pick("[B]")], "400\n200");
        calc.picture("matrix-solution");

        let calc = matrices(
            topic_config(Topic::Matrix),
            &[&["17, 19"], &["3, 1", "2, 4"]],
        );
        calc.submit("");
        calc.work_out(&[Pick("L ÷ R")], "3 4");
        calc.picture("matrix-division");

        let calc = matrices(topic_config(Topic::Matrix), &[&["80, 10", "35, 60"]]);
        calc.submit("");
        calc.control("o");
        calc.fill(&[Pick("Determinant")]);
        calc.submit("det [A] = 4450");
        calc.picture("matrix-determinant");
        calc.line("ans/2", "2225");

        let calc = matrices(
            topic_config(Topic::Matrix),
            &[&["31, 18, 22", "24, 27, 15"], &["28, 21, 25", "30, 19, 17"]],
        );
        calc.submit("");
        calc.work_out(&[Pick("L + R")], "59 39 47\n54 46 32");
        calc.work_out(&[Pick("L − R")], "3 -3 -3\n-6 8 -2");
        calc.picture("matrix-difference");

        let calc = matrices(
            topic_config(Topic::Matrix),
            &[&["0.1, 0.3", "0.2, 0.4"], &["100", "50"]],
        );
        calc.submit("");
        calc.work_out(&[Pick("Identity"), Pick("2"), Pick("[C]")], "1 0\n0 1");
        calc.work_out(
            &[Pick("L − R"), Pick("[C]"), Pick("[A]")],
            "0.9 -0.3\n-0.2 0.6",
        );
        calc.work_out(
            &[Pick("Inverse"), Pick("[Ans]")],
            "1.25 0.625\n0.4166666667 1.875",
        );
        calc.work_out(
            &[Pick("L × R"), Pick("[Ans]"), Pick("[B]")],
            "156.25\n135.4166667",
        );
        calc.picture("matrix-identity");
    });
}

impl Calculator {
    /// Trace to the right until the cursor's readout is `readout`.
    #[track_caller]
    fn trace_to(&self, readout: &str) {
        self.keys("t");
        let steps = 100;
        let found = (0..steps).any(|_| {
            let reached = self.readout().1 == readout;
            if !reached {
                self.press(Key::RightArrow);
            }
            reached
        });
        assert!(found, "never {readout}, but {}", self.readout().1);
    }
}

/// Type functions from Y1 on and set the window.
fn plot(config: Config, functions: &[Fill], window: [&'static str; 4]) -> Calculator {
    let calc = open(config);
    calc.control("y");
    calc.fill(functions);
    calc.press(Key::Return);
    calc.control("w");
    calc.fill(&window.map(Type));
    calc.press(Key::Return);
    assert!(!calc.ui.get_panel_open(), "{}", calc.ui.get_panel_error());
    calc
}

#[test]
fn graphs() {
    chapter(|| {
        let degrees = topic_config(Topic::Graph);
        let mut radians = degrees;
        radians.angle_unit = AngleUnit::Rad;

        let calc = open(degrees);
        calc.control("y");
        calc.fill(&[Type("18x"), Type("6.5x+460")]);
        calc.picture("graph-functions");
        calc.press(Key::Return);
        calc.control("w");
        calc.fill(&[Type("0"), Type("80"), Type("0"), Type("1500")]);
        calc.picture("graph-window");
        calc.press(Key::Return);
        calc.keys("t");
        assert_eq!(calc.readout().1, "x = 40   y = 720");
        calc.press(Key::DownArrow);
        assert_eq!(calc.readout().1, "x = 40   y = 720");
        calc.picture("graph-break-even");

        let calc = plot(
            degrees,
            &[
                Type("2.1+x*tan(52)-9.81x^2/(2*7.6^2*cos(52)^2)"),
                Type("3.05"),
            ],
            ["0", "6", "0", "5"],
        );
        calc.trace_to("x = 4.85   y = 3.037708037");
        calc.picture("graph-throw");

        let calc = plot(
            radians,
            &[Type("2.1+1.4sin(2π(x-3)/12.4)"), Type("1.5")],
            ["0", "24", "0", "4"],
        );
        // By hand: 3 + 12.4·(π + asin(3/7))/2π and 3 + 12.4·(2π − asin(3/7))/2π.
        for (place, what) in [
            ("x = 2.125905623   y = 1.5", "meets Y2"),
            ("x = 6.1   y = 3.5", "maximum"),
            ("x = 10.07409438   y = 1.5", "meets Y2"),
            ("x = 12.3   y = 0.7", "minimum"),
            ("x = 14.52590562   y = 1.5", "meets Y2"),
        ] {
            calc.keys("p");
            assert_eq!(calc.readout().1, place);
            assert_eq!(calc.note().lines().next(), Some(what));
        }
        calc.picture("graph-tide");

        let calc = plot(radians, &[Type("15sin(πx/60)^2")], ["0", "60", "0", "20"]);
        calc.keys("t");
        let move_to = |key: Key, x: &str| {
            let there = || calc.readout().1.starts_with(&format!("x = {x} "));
            while !there() {
                calc.press(key);
            }
        };
        move_to(Key::LeftArrow, "0");
        calc.keys("a");
        move_to(Key::RightArrow, "15");
        // By hand: 15·(x/2 − 15/π·sin(πx/30)) at 15, and 15π/60.
        assert_eq!(
            calc.ui.get_graph_note(),
            "dy/dx = 0.7853981634\narea 0 … 15 = 40.88027561"
        );
        calc.picture("graph-area");
        move_to(Key::RightArrow, "60");
        assert!(calc.ui.get_graph_note().ends_with("area 0 … 60 = 450"));

        let calc = open(degrees);
        calc.control("y");
        calc.fill(&[Type("1/(x-2)"), Type("x^2")]);
        calc.press(Key::Return);
        calc.keys("f");
        assert_eq!(calc.readout().1, "y: -10 … 105");

        let calc = open(degrees);
        calc.control("y");
        calc.fill(&[Type("25"), Type("10+3x")]);
        calc.press(Key::Return);
        calc.control("b");
        calc.picture("graph-table-setup");
        calc.press(Key::Return);
        assert_eq!(calc.graph_table(6)[5], "5 25 25");
        calc.picture("graph-table");

        let calc = open(degrees);
        calc.control("y");
        calc.fill(&[Type("1/(x-2)"), Type("sqrt(x+4)"), Type("x^3/9-3x")]);
        calc.press(Key::Return);
        calc.picture("graph-standard");
        calc.keys("+");
        calc.press(Key::RightArrow);
        calc.picture("graph-zoomed");
    });
}

/// Type functions from Z1 on and set the space.
fn surfaces(config: Config, functions: &[Fill], space: [&'static str; 6]) -> Calculator {
    let calc = open(config);
    calc.keys("3");
    calc.control("y");
    calc.fill(functions);
    calc.press(Key::Return);
    calc.control("w");
    calc.fill(&space.map(Type));
    calc.press(Key::Return);
    assert!(!calc.ui.get_panel_open(), "{}", calc.ui.get_panel_error());
    calc
}

#[test]
fn graphs_in_3d() {
    chapter(|| {
        let mut radians = topic_config(Topic::Graph);
        radians.angle_unit = AngleUnit::Rad;
        let press = |calc: &Calculator, key: Key, times: usize| {
            for _ in 0..times {
                calc.press(key);
            }
        };

        let calc = open(radians);
        calc.keys("3");
        calc.control("y");
        calc.fill(&[Type("10sin(sqrt(x^2+y^2))/sqrt(x^2+y^2)")]);
        calc.picture("space-functions");
        calc.press(Key::Return);
        calc.picture("space-ripple");

        let calc = surfaces(
            radians,
            &[Type("x*y+64/x+64/y")],
            ["1", "10", "1", "10", "0", "150"],
        );
        calc.keys("t");
        press(&calc, Key::LeftArrow, 30);
        press(&calc, Key::DownArrow, 30);
        // By hand: 16 + 16 + 16, and 4 − 64/4².
        assert_eq!(calc.readout().1, "x = 4   y = 4");
        assert_eq!(calc.note(), "z = 48\ndz/dx = 0\ndz/dy = 0");
        calc.picture("space-aquarium");

        let calc = surfaces(
            radians,
            &[Type("45x+0.1y"), Type("0.55y")],
            ["1", "7", "0", "700", "0", "400"],
        );
        calc.keys("t");
        press(&calc, Key::LeftArrow, 20);
        press(&calc, Key::DownArrow, 10);
        assert_eq!(calc.readout().1, "x = 3   y = 300");
        assert!(calc.note().starts_with("z = 165\n"), "{}", calc.note());
        calc.keys("n");
        assert!(calc.note().starts_with("z = 165\n"), "{}", calc.note());
        calc.picture("space-cars");
        calc.press(Key::Escape);
        press(&calc, Key::UpArrow, 12);
        calc.picture("space-cars-below");
    });
}

#[test]
fn finance_mode() {
    chapter(|| {
        let finance = || open(config(Mode::Finance));
        let worksheet = |rows: &[Fill]| {
            let calc = finance();
            calc.control("t");
            calc.fill(rows);
            calc
        };

        let calc = worksheet(&[
            Pick("PMT"),
            Type("30*12"),
            Type("5.4"),
            Type("320000"),
            Keep,
            Type("0"),
            Type("12"),
            Type("12"),
        ]);
        calc.picture("finance-tvm-form");
        calc.submit("PMT = -1796.898534\nN=360  I%=5.4  PV=320000  FV=0  P/Y=12  C/Y=12");
        calc.picture("finance-tvm-payment");

        let calc = worksheet(&[
            Pick("I%"),
            Type("48"),
            Keep,
            Type("18500"),
            Type("-449"),
            Type("0"),
            Type("12"),
            Type("12"),
        ]);
        calc.submit("I% = 7.695560955\nN=48  PV=18500  PMT=-449  FV=0  P/Y=12  C/Y=12");
        calc.picture("finance-tvm-rate");

        let calc = worksheet(&[
            Pick("N"),
            Keep,
            Type("3.6"),
            Type("-2500"),
            Type("-350"),
            Type("20000"),
            Type("12"),
            Type("12"),
        ]);
        calc.submit("N = 45.74240922\nI%=3.6  PV=-2500  PMT=-350  FV=20000  P/Y=12  C/Y=12");
        calc.picture("finance-tvm-periods");

        let calc = worksheet(&[
            Pick("PV"),
            Type("20"),
            Type("5"),
            Keep,
            Type("50000"),
            Type("0"),
        ]);
        calc.submit("PV = -623110.5171\nN=20  I%=5  PMT=50000  FV=0  P/Y=1  C/Y=1");

        let calc = finance();
        calc.control("l");
        calc.fill(&[Type("320000"), Type("5.4"), Type("360")]);
        calc.picture("finance-amortization-form");
        calc.submit("Payment = 1796.90\nInterest = 17172.39\nPrincipal = 4390.39");
        calc.picture("finance-amortization");

        let calc = finance();
        calc.control("i");
        calc.fill(&[Pick("Simple"), Type("4800"), Type("8"), Type("45/{d365}")]);
        calc.picture("finance-interest-form");
        calc.submit("Simple interest\nInterest = 47.34246575\nTotal = 4847.342466");
        calc.picture("finance-interest-simple");
        calc.control("i");
        calc.fill(&[
            Pick("Compound"),
            Type("10000"),
            Type("3.2"),
            Type("12"),
            Type("5"),
        ]);
        calc.submit("Compound interest\nInterest = 1732.609928\nTotal = 11732.60993");
        calc.picture("finance-interest-compound");
        calc.control("i");
        calc.fill(&[Pick("Continuous"), Type("10000"), Type("3.2"), Type("5")]);
        calc.submit("Continuous interest\nInterest = 1735.10871\nTotal = 11735.10871");

        let calc = finance();
        calc.control("n");
        calc.fill(&[
            Type("8"),
            Type("-42000"),
            Type("9000, 12000, 14000, 14000, 11000"),
        ]);
        calc.picture("finance-npv-form");
        calc.submit("NPV = 5511.88\nIRR = 12.6466359 %\nPayback = 3.5 periods");
        calc.picture("finance-npv");

        let depreciation = |method: &'static str| {
            let calc = finance();
            calc.control("d");
            calc.fill(&[Pick(method), Type("36000"), Type("6000"), Type("5")]);
            calc
        };
        let calc = depreciation("Straight line");
        calc.submit("Straight line");
        calc.picture("finance-straight-line");
        let calc = depreciation("Declining bal.");
        calc.picture("finance-depreciation-form");
        calc.submit("Declining bal.");
        calc.picture("finance-declining");
        let calc = depreciation("Sum of years");
        calc.submit("Sum of years");
        calc.picture("finance-sum-of-years");

        let pricing = |question: &'static str, first: &'static str, second: &'static str| {
            let calc = finance();
            calc.control("p");
            calc.fill(&[Pick(question), Type(first), Type(second)]);
            calc
        };
        let calc = pricing("Margin, markup", "14.2", "24.9");
        calc.submit(
            "Price = 24.90\nProfit = 10.70\nMargin = 42.97188755 %\nMarkup = 75.35211268 %",
        );
        calc.picture("finance-margin");
        let calc = pricing("Price by margin", "14.2", "45");
        calc.picture("finance-pricing-form");
        calc.submit("Price = 25.82\nProfit = 11.62\nMargin = 45 %\nMarkup = 81.81818182 %");
        calc.picture("finance-price");
        let calc = pricing("Price by markup", "14.2", "45");
        calc.submit("Price = 20.59\nProfit = 6.39\nMargin = 31.03448276 %\nMarkup = 45 %");
        let calc = pricing("Add tax", "850", "19");
        calc.submit("Gross = 1011.50\nTax = 161.50");
        let calc = pricing("Take tax out", "1290", "19");
        calc.submit("Net = 1084.03\nTax = 205.97");
        calc.picture("finance-tax");

        let calc = finance();
        calc.line("100((1+5.4%/{monthly})^{monthly}-1)", "5.535675195");
        calc.line("{r72}/3.2", "22.5");
        calc.control("k");
        calc.picture("finance-constants");

        let calc = finance();
        for item in ["18.4", "3*6.25", "41.95"] {
            calc.keys(item);
            calc.control("+");
        }
        calc.line("round(m/119%,2)", "66.47");
        calc.picture("finance-memory");
    });
}
