//! The panel for the age, the health and the season of the plant.
use super::design::{At, Face};
use super::document::{Document, Owner};
use super::parts::{Paint, Pins, Press};
use astra::reactive::{Signal, effect, memo, signal, untrack};
use astra::ui::Element;
use astra::widgets::Slider;
use astra::{Rect, Size};
use tree_model::life::{STAGES, Season, Stage};
use tree_model::{GeneratorId, Life};

const HEIGHT: f32 = 56.;
const BUTTONS: f32 = 330.;
/// The room that the sliders take, and the least that they need.
const SLIDERS: f32 = 330.;
const LEAST: f32 = 216.;

/// Where the panel is over the viewport, beside the axes. The sliders go where there is no
/// room for them.
pub fn place(r: Rect) -> Rect {
    let free = r.width() - 108. - 12.;
    let wide = if free >= BUTTONS + LEAST {
        free.min(BUTTONS + SLIDERS)
    } else {
        free.min(BUTTONS)
    };
    let x = (r.center().x - wide / 2.).max(r.x() + 108.);
    Rect::from_xywh(x.round(), r.max.y - 12. - HEIGHT, wide.max(0.), HEIGHT)
}
fn line(r: Rect, second: bool) -> Rect {
    let y = r.y() + if second { 29. } else { 3. };
    Rect::from_xywh(r.x(), y, r.width(), 24.)
}

fn choice(
    name: &'static str,
    about: String,
    on: impl Fn(Life) -> bool + 'static,
    document: Document,
    act: impl Fn(&mut Life) + 'static,
) -> Element {
    Press::new(
        about,
        Size::new(50., 22.),
        move |pen, state| {
            let r = pen.rect();
            let t = pen.tones;
            if state.on {
                pen.fill(r, 3., t.toggled);
            } else if state.hovered {
                pen.fill(r, 3., t.hover);
            }
            let ink = if state.on { pen.bright() } else { pen.ink() };
            let (x, y) = (r.center().x, r.center().y);
            pen.text_at(At::Middle, x, y, name, Face::Small, ink);
        },
        move |_| {
            document.step(|m| {
                act(&mut m.life);
                Ok(())
            });
        },
    )
    .on(memo(move || on(document.model.with(|m| m.life))))
    .tip()
}

/// A slider for one number of the life, both ways.
fn dial(
    document: Document,
    (name, key, unit): (&'static str, &'static str, &'static str),
    range: (f64, f64),
    get: fn(&Life) -> f32,
    set: fn(&mut Life, f32),
) -> Element {
    let now = move || (f64::from(document.model.with(|m| get(&m.life))) * 100.).round();
    let value: Signal<f64> = signal(untrack(now));
    // Undo and the buttons move it as well.
    effect(move || value.set_if_changed(now()));
    effect(move || {
        let v = value.get();
        untrack(|| {
            if v != now() {
                // The life belongs to the whole plant, as its ground does.
                let owner = Owner::Generator(GeneratorId(0));
                document.adjust(owner, key, |m| set(&mut m.life, (v / 100.) as f32));
            }
        });
    });
    Slider::new(name, value, range.0..=range.1)
        .precision(0)
        .step(1.)
        .unit(unit)
        .unlabelled()
        .into()
}

pub fn panel(document: Document) -> Element {
    let mut out = Pins::layout().at(
        |r| r,
        Paint::with(|pen| {
            let (r, t, ink) = (pen.rect(), pen.tones, pen.ink());
            pen.frame(r, 4., t.overlay, t.edge);
            if r.width() > BUTTONS {
                for (i, name) in ["Age", "Health", "Snow"].into_iter().enumerate() {
                    let b = slider(r, i);
                    pen.text(b.x() - 38., b.center().y, name, Face::Small, ink);
                }
            }
        }),
    );
    let share = |r: Rect, i: usize, of: usize| {
        let wide = (r.width().min(BUTTONS) - 6.) / of as f32;
        Rect::from_xywh(r.x() + 3. + wide * i as f32, r.y() + 1., wide - 2., 22.)
    };
    for (i, Stage { name, age, health }) in STAGES.iter().enumerate() {
        let (age, health) = (*age, *health);
        out = out.at(
            move |r| share(line(r, false), i, STAGES.len()),
            choice(
                name,
                format!("Show the plant as: {}", name.to_lowercase()),
                move |l| (l.age, l.health) == (age, health),
                document,
                move |l| (l.age, l.health) = (age, health),
            ),
        );
    }
    for (i, season) in Season::ALL.into_iter().enumerate() {
        let about = match season {
            Season::Any => "No season: the plant as it was made".to_string(),
            _ => format!("Show the plant in {}", season.name().to_lowercase()),
        };
        out = out.at(
            move |r| share(line(r, true), i, Season::ALL.len()),
            choice(
                season.name(),
                about,
                move |l| l.season == season,
                document,
                move |l| l.season = season,
            ),
        );
    }
    let ages = (
        f64::from(Life::AGES.0) * 100.,
        (f64::from(Life::AGES.1) * 100.).round(),
    );
    let dials = [
        dial(
            document,
            ("Age, 100% is grown", "age", "%"),
            (ages.0.round(), ages.1),
            |l| l.age,
            |l, v| l.age = v.clamp(Life::AGES.0, Life::AGES.1),
        ),
        dial(
            document,
            ("Health, 0% is dead", "health", "%"),
            (0., 100.),
            |l| l.health,
            |l, v| l.health = v.clamp(0., 1.),
        ),
        dial(
            document,
            ("Snow on the plant", "snow", "%"),
            (0., 100.),
            |l| l.snow,
            |l, v| l.snow = v.clamp(0., 1.),
        ),
    ];
    for (i, dial) in dials.into_iter().enumerate() {
        out = out.at(
            move |r| {
                if r.width() > BUTTONS {
                    slider(r, i)
                } else {
                    Rect::from_xywh(r.x(), r.max.y, 0., 0.)
                }
            },
            dial,
        );
    }
    out.build()
}
/// The places of the sliders: age and health in the first line, snow below them.
fn slider(r: Rect, i: usize) -> Rect {
    let wide = (r.width() - BUTTONS) / 2.;
    let line = line(r, i == 2);
    let x = r.x() + BUTTONS + wide * (i % 2) as f32 + 44.;
    Rect::from_xywh(x, line.y() + 1., wide - 50., 22.)
}

#[cfg(test)]
mod tests {
    use super::*;
    use astra::ui::{InputEvent, Ui};
    use astra::{Point, PointerButton};
    use std::time::Duration;

    /// The buttons and undo change the plant, and the sliders follow without a step of their own.
    #[test]
    fn stages_and_seasons_are_steps_to_undo() {
        let document = Document::new((tree_model::examples::EXAMPLES[0].model)());
        let mut ui = Ui::new(astra::text::FontSystem::new(), panel(document));
        let size = Size::new(BUTTONS + SLIDERS, HEIGHT);
        ui.set_size(size);
        let r = Rect::from_xywh(0., 0., size.width, size.height);
        let mut click = |y: f32, share: f32| {
            ui.frame(Duration::ZERO);
            ui.handle_input(InputEvent::PointerMove(Point::new(BUTTONS * share, y)));
            for pressed in [true, false] {
                ui.handle_input(InputEvent::PointerButton {
                    button: PointerButton::Primary,
                    pressed,
                });
                ui.frame(Duration::ZERO);
            }
        };
        let life = || document.model.with(|m| m.life);
        click(line(r, false).center().y, 0.08);
        assert_eq!((life().age, life().health), (0.2, 1.));
        click(line(r, true).center().y, 0.9);
        assert_eq!((life().age, life().season), (0.2, Season::Winter));
        document.apply(astra::nodegraph::Edit::Undo);
        ui.frame(Duration::ZERO);
        assert_eq!((life().age, life().season), (0.2, Season::Any));
        document.apply(astra::nodegraph::Edit::Undo);
        ui.frame(Duration::ZERO);
        assert_eq!(life(), Life::default());
        assert!(!document.can_undo());
    }

    #[test]
    fn the_panel_stays_beside_the_axes() {
        for width in [300., 560., 690., 1100.] {
            let r = Rect::from_xywh(40., 0., width, 500.);
            let p = place(r);
            assert!(p.x() >= r.x() + 108. && p.max.x <= r.max.x, "{width}");
            if p.width() > BUTTONS {
                assert!(slider(p, 1).max.x <= p.max.x && slider(p, 0).width() > 50.);
            }
        }
    }
}
