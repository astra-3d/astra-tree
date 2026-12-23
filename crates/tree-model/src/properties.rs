//! The table of everything that can be set on a generator.
//!
//! A property is a number, a choice or a switch. A number can also have
//!
//! - a **variance**: how much each part differs from the others, as a share of the value;
//! - a curve **across** the parent: a factor by where on its parent a part grows;
//! - a curve **along** the part itself: a factor by the distance from its base.

use crate::Kind;

/// What a property holds, with its default.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Holds {
    /// A number in a range.
    Number {
        /// The value of a new generator.
        default: f32,
        /// The smallest and the largest value.
        range: (f32, f32),
        /// Decimals that the editor shows. None for whole numbers.
        decimals: usize,
        /// What it is measured in, or nothing.
        unit: &'static str,
    },
    /// One of several names. The first is the default.
    Choice(&'static [&'static str]),
    /// A colour as red, green and blue in sRGB, written `#rrggbb`.
    Color(&'static str),
}

/// One line of the table.
#[derive(Clone, Copy, Debug)]
pub struct Property {
    /// Its name in files. Never changes once released.
    pub key: &'static str,
    /// Its name in the editor.
    pub label: &'static str,
    /// The section of the editor it is in.
    pub group: &'static str,
    /// What it does, in a sentence.
    pub about: &'static str,
    /// Its values.
    pub holds: Holds,
    /// Whether parts can differ by chance.
    pub varies: bool,
    /// Whether it has a curve over the place on the parent.
    pub across: bool,
    /// The curve from base to tip that it starts with, if it has one.
    pub along: Option<&'static [[f32; 2]]>,
    /// The choice that has to be made for this to matter: a key and the names that will do.
    pub only: Option<(&'static str, &'static [&'static str])>,
}
impl Property {
    pub(crate) const fn number(
        (group, key, label): (&'static str, &'static str, &'static str),
        default: f32,
        range: (f32, f32),
        (decimals, unit): (usize, &'static str),
        about: &'static str,
    ) -> Self {
        Self {
            key,
            label,
            group,
            about,
            holds: Holds::Number {
                default,
                range,
                decimals,
                unit,
            },
            varies: false,
            across: false,
            along: None,
            only: None,
        }
    }
    pub(crate) const fn of(
        (group, key, label): (&'static str, &'static str, &'static str),
        holds: Holds,
        about: &'static str,
    ) -> Self {
        Self {
            holds,
            ..Self::number((group, key, label), 0., (0., 0.), (0, ""), about)
        }
    }
    const fn varies(mut self) -> Self {
        self.varies = true;
        self
    }
    const fn across(mut self) -> Self {
        self.across = true;
        self
    }
    const fn along(mut self, points: &'static [[f32; 2]]) -> Self {
        self.along = Some(points);
        self
    }
    const fn only(mut self, key: &'static str, choices: &'static [&'static str]) -> Self {
        self.only = Some((key, choices));
        self
    }
}

const FULL: &[[f32; 2]] = &[[0., 1.], [1., 1.]];
const PLACE: &str = "Generation";
const AIM: &str = "Orientation";
const SPINE: &str = "Spine";
const SKIN: &str = "Skin";
const FORM: &str = "Shape";
const MESH: &str = "Segments";
const CARD: &str = "Cards";
const WIND: &str = "Wind";
const LOOK: &str = "Look";
const YEAR: &str = "Seasons";

/// Values of `cycle` for leaves, blobs and canopies: when in the year there are any.
pub const CYCLES: &[&str] = &["leaf", "evergreen", "blossom", "late", "fruit", "straw"];
/// The same for fronds, which are mostly grass.
pub const BLADES: &[&str] = &["straw", "evergreen", "leaf"];
/// Values of `mode`: as many as asked for, one group at every interval, or all at the tip.
pub const MODES: &[&str] = &["count", "interval", "tip"];
/// Values of `crown`: the outline that the ends of branches follow, from the lowest to the
/// highest.
pub const CROWNS: &[&str] = &[
    "free", "cone", "dome", "ball", "flame", "column", "umbrella",
];
/// Values of `cards`: whether a branch with all that is on it becomes a picture.
pub const CARDS: &[&str] = &["never", "far", "games", "always"];
/// Values of `body`: how a trunk is made.
pub const BODIES: &[&str] = &["round", "sculpted"];
/// Values of `outline`: the shape of a leaf.
pub const OUTLINES: &[&str] = &["oval", "lance", "drop", "heart", "oak", "maple", "needle"];
/// Values of `style`: what a leaf is made of, from the finest to the cheapest.
pub const STYLES: &[&str] = &["outline", "folded", "card", "crossed", "facing"];
/// Values of `surface` for meshes from files.
pub const SURFACES: &[&str] = &["solid", "thin"];
/// Values of `texture` for bark. The first is none.
pub const BARKS: &[&str] = &[
    "plain",
    "own",
    "furrowed",
    "plated",
    "scaly",
    "ridged",
    "smooth",
    "patchy",
    "craggy",
    "weathered",
    "cherry",
    "pine",
];
/// Values of `second`. The first is none.
pub const SECONDS: &[&str] = &[
    "none",
    "furrowed",
    "plated",
    "scaly",
    "ridged",
    "smooth",
    "patchy",
    "craggy",
    "weathered",
    "cherry",
    "pine",
];
/// Values of `scan` for materials.
pub const SCANS: &[&str] = &[
    "craggy",
    "weathered",
    "cherry",
    "pine",
    "furrowed",
    "plated",
    "scaly",
    "ridged",
    "smooth",
    "patchy",
    "moss",
];
/// Values of `texture` for shells. The first is none.
pub const COVERS: &[&str] = &["plain", "own", "moss"];
/// Values of `texture` for leaves. The first is none, but the outline.
pub const PHOTOS: &[&str] = &[
    "drawn", "own", "oak", "dry oak", "maple", "ivy", "round", "toothed", "long", "spray",
    "blossom", "needles",
];
/// Values of `faces` for cubes: with edges and grain, or in one colour.
pub const CUBES: &[&str] = &["worn", "plain"];
/// Values of `faces`: whether cards stand still.
pub const FACES: &[&str] = &["branch", "viewer"];
/// Values of `form`: the shape of a blob.
pub const FORMS: &[&str] = &["ball", "dome", "cone", "drop"];
/// Values of `form` for knots.
pub const KNOTS: &[&str] = &["burl", "scar", "hollow"];
/// Values of `side`: which part of the bark a shell prefers.
pub const SIDES: &[&str] = &["around", "above", "below", "north"];
/// Values of `form` for fins.
pub const FINS: &[&str] = &["shelf", "strip"];
/// Values of `ends`: which ends of branches get a cap.
pub const ENDS: &[&str] = &["broken", "all"];
/// Values of `shading`: round, or every triangle flat.
pub const SHADINGS: &[&str] = &["smooth", "faceted", "blocks"];

/// The ground, and what belongs to the plant as a whole.
const TREE: [Property; 10] = [
    Property::number(
        ("Plant", "scale", "Scale"),
        1.0,
        (0.05, 20.0),
        (2, "×"),
        "Makes the whole plant larger or smaller.",
    ),
    Property::number(
        ("Plant", "ground", "Ground radius"),
        0.0,
        (0.0, 50.0),
        (2, " m"),
        "Spreads what grows from the ground over a disc of this radius.",
    ),
    Property::of(
        (LOOK, "shading", "Style"),
        Holds::Choice(SHADINGS),
        "Smooth for natural plants, faceted for a low-poly look, blocks for a plant made of cubes.",
    ),
    Property::number(
        (LOOK, "block", "Block size"),
        0.2,
        (0.02, 2.0),
        (2, " m"),
        "Edges of the cubes at high quality: half of it for Cinematic, larger ones for Medium and Low. A plant has at most 200 along its longest side.",
    )
    .only("shading", &["blocks"]),
    Property::number(
        (LOOK, "fullness", "Fullness"),
        0.5,
        (0.0, 1.0),
        (2, ""),
        "How little is enough to fill a cube. Lower values leave out thin twigs and single leaves.",
    )
    .only("shading", &["blocks"]),
    Property::number(
        (LOOK, "ragged", "Ragged leaves"),
        0.3,
        (0.0, 1.0),
        (2, ""),
        "How many single cubes stand out of the foliage.",
    )
    .only("shading", &["blocks"]),
    Property::of(
        (LOOK, "faces", "Block faces"),
        Holds::Choice(CUBES),
        "Worn edges with the grain of wood and leaves, or one plain colour.",
    )
    .only("shading", &["blocks"]),
    Property::number(
        (LOOK, "block_tones", "Block tones"),
        0.35,
        (0.0, 1.0),
        (2, ""),
        "How much cubes differ in colour.",
    )
    .only("shading", &["blocks"]),
    Property::number(
        (LOOK, "ambient", "Ambient shade"),
        0.7,
        (0.0, 1.0),
        (2, ""),
        "Darkens parts deep inside the crown, where little light gets.",
    ),
    Property::number(
        (WIND, "sway", "Sway"),
        0.04,
        (0.0, 0.5),
        (3, ""),
        "How far the top moves at full wind, as a share of the height.",
    ),
];

/// Where the parts of a generator are.
const PLACEMENT: [Property; 9] = [
    Property::of(
        (PLACE, "mode", "Mode"),
        Holds::Choice(MODES),
        "A fixed number of parts, as many as the parent has room for, or all at its tip as a fork.",
    ),
    Property::number(
        (PLACE, "count", "Count"),
        1.0,
        (0.0, 500.0),
        (0, ""),
        "How many parts grow on each parent.",
    )
    .varies()
    .only("mode", &["count", "tip"]),
    Property::number(
        (PLACE, "interval", "Interval"),
        0.5,
        (0.005, 20.0),
        (3, " m"),
        "Distance between groups along the parent, or between neighbours on a zone.",
    )
    .only("mode", &["interval"]),
    Property::number(
        (PLACE, "together", "Per group"),
        1.0,
        (1.0, 24.0),
        (0, ""),
        "Parts that grow at the same place: 1 alternates, 2 is opposite, more is a whorl.",
    )
    .only("mode", &["interval"]),
    Property::number(
        (PLACE, "first", "First"),
        0.0,
        (0.0, 1.0),
        (2, ""),
        "Lowest place on the parent, from its base at 0 to its tip at 1. On a zone, from its middle to its rim.",
    )
    .only("mode", &["count", "interval"]),
    Property::number(
        (PLACE, "last", "Last"),
        1.0,
        (0.0, 1.0),
        (2, ""),
        "Highest place on the parent.",
    )
    .only("mode", &["count", "interval"]),
    Property::number(
        (PLACE, "spread", "Spread"),
        0.3,
        (0.0, 1.0),
        (2, ""),
        "Moves parts away from their even places, up to halfway to the next.",
    )
    .only("mode", &["count", "interval"]),
    Property::number(
        (PLACE, "spiral", "Spiral"),
        137.5,
        (0.0, 360.0),
        (1, "°"),
        "Turn around the parent from one group to the next.",
    )
    .varies()
    .only("mode", &["count", "interval"]),
    Property::number(
        (PLACE, "knockout", "Knockout"),
        0.0,
        (0.0, 1.0),
        (2, ""),
        "Share of the parts that are left out by chance.",
    )
    .across(),
];
/// Which way parts point.
const ANGLE: [Property; 1] = [Property::number(
    (AIM, "angle", "Angle"),
    55.0,
    (0.0, 180.0),
    (1, "°"),
    "Angle to the direction in which the parent grows.",
)
.varies()
.across()];

/// Trunks, boughs, twigs and roots.
const BRANCH: [Property; 37] = [
    Property::number(
        (PLACE, "repeat", "Repeat"),
        0.0,
        (0.0, 6.0),
        (0, ""),
        "Lets the branches carry branches of the same kind, this many times.",
    ),
    Property::number(
        (PLACE, "shrink", "Shrink"),
        0.7,
        (0.1, 1.0),
        (2, "×"),
        "Length of each repeat compared to the one before.",
    ),
    Property::number(
        (SPINE, "length", "Length"),
        2.0,
        (0.0, 60.0),
        (2, " m"),
        "Length from base to tip.",
    )
    .varies()
    .across(),
    Property::number(
        (SPINE, "length_share", "+ Share of parent"),
        0.0,
        (0.0, 2.0),
        (2, ""),
        "Adds this share of the parent's length.",
    ),
    Property::of(
        (SPINE, "crown", "Crown"),
        Holds::Choice(CROWNS),
        "Lets the length follow an outline from the lowest to the highest branch.",
    ),
    Property::number(
        (SPINE, "gravity", "Gravity"),
        0.0,
        (-1.0, 1.0),
        (2, ""),
        "Bends down, or up towards the light if it is negative.",
    )
    .varies()
    .across()
    .along(FULL),
    Property::number(
        (SPINE, "gnarl", "Gnarl"),
        18.0,
        (0.0, 180.0),
        (1, "°"),
        "How far the direction wanders by chance.",
    )
    .varies()
    .along(FULL),
    Property::number(
        (SPINE, "bends", "Bends"),
        4.0,
        (1.0, 24.0),
        (1, ""),
        "How often it wanders between base and tip.",
    ),
    Property::number(
        (SPINE, "curl", "Curl"),
        0.0,
        (-1080.0, 1080.0),
        (0, "°"),
        "Rolls the branch up, from base to tip.",
    )
    .varies()
    .along(FULL),
    Property::number(
        (SPINE, "zigzag", "Zigzag"),
        0.0,
        (0.0, 90.0),
        (1, "°"),
        "Turns from side to side at every bend, as young shoots do at their buds.",
    ),
    Property::number(
        (SPINE, "broken", "Broken"),
        0.0,
        (0.0, 1.0),
        (2, ""),
        "Share of the branches that have lost their end.",
    )
    .across(),
    Property::number(
        (SPINE, "broken_at", "Broken at"),
        0.5,
        (0.02, 1.0),
        (2, ""),
        "Where they broke, from base to tip.",
    )
    .varies(),
    Property::number(
        (SKIN, "radius", "Radius"),
        0.04,
        (0.0, 5.0),
        (3, " m"),
        "Radius at the base, never more than the parent has there.",
    )
    .varies()
    .across()
    .along(&[[0., 1.], [0.6, 0.55], [1., 0.08]]),
    Property::number(
        (SKIN, "radius_share", "+ Share of parent"),
        0.0,
        (0.0, 1.0),
        (2, ""),
        "Adds this share of the parent's radius at that place.",
    ),
    Property::number(
        (SKIN, "flare", "Flare"),
        0.0,
        (0.0, 3.0),
        (2, ""),
        "Widens the base, as a share of the radius.",
    ),
    Property::number(
        (SKIN, "flare_height", "Flare height"),
        0.4,
        (0.01, 5.0),
        (2, " m"),
        "How high the wider base reaches.",
    ),
    Property::number(
        (SKIN, "ridges", "Ridges"),
        0.0,
        (0.0, 1.0),
        (2, ""),
        "Depth of the ridges that run up from the roots, strongest in the flare.",
    ),
    Property::number(
        (SKIN, "ridge_count", "Ridge count"),
        5.0,
        (2.0, 16.0),
        (0, ""),
        "Number of ridges around the base.",
    ),
    Property::of(
        (SKIN, "body", "Body"),
        Holds::Choice(BODIES),
        "Round with a texture that repeats, or sculpted: roots, knots and moss become one piece with the trunk, with a picture of its own. For what grows from the ground, up to three of each. Branches on it share one picture of the same kind.",
    ),
    Property::number(
        (SKIN, "reach", "Root reach"),
        1.0,
        (0.0, 10.0),
        (2, " m"),
        "How far roots run out from the trunk before they go under. The ridge count says how many there are.",
    )
    .only("body", &["sculpted"]),
    Property::number(
        (SKIN, "root_height", "Root height"),
        0.7,
        (0.0, 5.0),
        (2, " m"),
        "How high up the trunk roots begin.",
    )
    .only("body", &["sculpted"]),
    Property::number(
        (SKIN, "uneven", "Uneven"),
        0.5,
        (0.0, 1.0),
        (2, ""),
        "How far the trunk is from round.",
    )
    .only("body", &["sculpted"]),
    Property::number(
        (SKIN, "winding", "Twist"),
        0.0,
        (-180.0, 180.0),
        (0, "°"),
        "How far its muscles and its bark wind around the trunk on each metre.",
    )
    .only("body", &["sculpted"]),
    Property::number(
        (SKIN, "relief", "Bark depth"),
        1.0,
        (0.0, 4.0),
        (2, "×"),
        "How deep the cracks of its bark are.",
    )
    .only("body", &["sculpted"]),
    Property::of(
        (SKIN, "second", "Second bark"),
        Holds::Choice(SECONDS),
        "Another bark that takes over in pieces, such as a weathered one.",
    )
    .only("body", &["sculpted"]),
    Property::number(
        (SKIN, "second_share", "Second share"),
        0.3,
        (0.0, 1.0),
        (2, ""),
        "How much of the trunk has the second bark.",
    )
    .only(
        "second",
        &[
            "furrowed", "plated", "scaly", "ridged", "smooth", "patchy", "craggy", "weathered",
            "cherry", "pine",
        ],
    ),
    Property::number(
        (SKIN, "dirt", "Dirt"),
        0.6,
        (0.0, 1.0),
        (2, ""),
        "Earth on the foot of the trunk, first in its cracks.",
    )
    .only("body", &["sculpted"]),
    Property::number(
        (SKIN, "blend", "Blend"),
        1.0,
        (0.0, 6.0),
        (1, "×"),
        "Hides the seam at the parent up to this many radii away: thick branches widen into it, others are shaded like it.",
    ),
    Property::number(
        (MESH, "sides", "Sides"),
        8.0,
        (3.0, 64.0),
        (0, ""),
        "Sides of the cross-section at high quality.",
    ),
    Property::number(
        (MESH, "detail", "Detail"),
        1.0,
        (0.1, 8.0),
        (1, "×"),
        "Length segments: a higher value follows bends more closely.",
    ),
    Property::number(
        (MESH, "tiling", "Bark tiling"),
        1.0,
        (0.1, 20.0),
        (1, ""),
        "How often the bark repeats around the base.",
    ),
    Property::of(
        (CARD, "cards", "As cards"),
        Holds::Choice(CARDS),
        "Shows the branch, with all that grows on it, as a flat picture with transparency: never, far away at Medium quality and below, for games at High as well, or always.",
    ),
    Property::number(
        (CARD, "pictures", "Pictures"),
        3.0,
        (1.0, 8.0),
        (0, ""),
        "Different pictures to choose from. Each takes room in the texture.",
    )
    .only("cards", &["far", "games", "always"]),
    Property::number(
        (CARD, "planes", "Planes"),
        1.0,
        (1.0, 3.0),
        (0, ""),
        "Pictures that cross each other in every card.",
    )
    .only("cards", &["far", "games", "always"]),
    Property::number(
        (CARD, "card_fold", "Fold"),
        0.0,
        (0.0, 80.0),
        (0, "°"),
        "How far both halves of a card bend down along the branch, so that it is never seen as a line. Takes twice the triangles, at Medium quality and above.",
    )
    .only("cards", &["far", "games", "always"]),
    Property::of(
        (CARD, "faces", "Faces"),
        Holds::Choice(FACES),
        "Cards lie along their branch, or always turn to the viewer, which needs a shader that knows how.",
    )
    .only("cards", &["far", "games", "always"]),
    Property::number(
        (WIND, "swing", "Swing"),
        0.12,
        (0.0, 1.0),
        (2, ""),
        "How far the tip swings at full wind, as a share of the length. Thick branches swing less by themselves.",
    ),
];

/// Stems that climb around their parent.
const VINE: [Property; 10] = [
    Property::number(
        (PLACE, "count", "Count"),
        1.0,
        (0.0, 50.0),
        (0, ""),
        "How many vines climb on each parent.",
    )
    .varies(),
    Property::number(
        (PLACE, "first", "First"),
        0.0,
        (0.0, 1.0),
        (2, ""),
        "Where on the parent they start.",
    ),
    Property::number(
        (PLACE, "last", "Last"),
        0.8,
        (0.0, 1.0),
        (2, ""),
        "How far up the parent they climb.",
    )
    .varies(),
    Property::number(
        (SPINE, "turns", "Turns"),
        2.0,
        (-40.0, 40.0),
        (1, ""),
        "How often they wind around the parent. The sign is the direction.",
    )
    .varies(),
    Property::number(
        (SPINE, "wander", "Wander"),
        0.5,
        (0.0, 3.0),
        (2, ""),
        "How far they stray from an even winding, in quarter turns.",
    ),
    Property::number(
        (SPINE, "lift", "Lift"),
        0.0,
        (0.0, 2.0),
        (2, " m"),
        "Distance to the bark.",
    )
    .along(FULL),
    Property::number(
        (SKIN, "radius", "Radius"),
        0.012,
        (0.0, 5.0),
        (3, " m"),
        "Radius at the base, never more than the parent has there.",
    )
    .varies()
    .across()
    .along(&[[0., 1.], [0.6, 0.55], [1., 0.08]]),
    Property::number(
        (MESH, "sides", "Sides"),
        8.0,
        (3.0, 64.0),
        (0, ""),
        "Sides of the cross-section at high quality.",
    ),
    Property::number(
        (MESH, "detail", "Detail"),
        1.0,
        (0.1, 8.0),
        (1, "×"),
        "Length segments: a higher value follows bends more closely.",
    ),
    Property::number(
        (MESH, "tiling", "Bark tiling"),
        1.0,
        (0.1, 20.0),
        (1, ""),
        "How often the bark repeats around the base.",
    ),
];

/// Blades that run along their parent, such as grass, palm fronds and banana leaves.
const FROND: [Property; 10] = [
    Property::number(
        (FORM, "start", "Start"),
        0.0,
        (0.0, 1.0),
        (2, ""),
        "Where on the parent the blade starts.",
    ),
    Property::number(
        (FORM, "end", "End"),
        1.0,
        (0.0, 1.0),
        (2, ""),
        "Where on the parent the blade ends.",
    ),
    Property::number(
        (FORM, "width", "Width"),
        0.1,
        (0.0, 10.0),
        (3, " m"),
        "Width at the widest place.",
    )
    .varies()
    .across()
    .along(&[[0., 0.3], [0.4, 1.], [1., 0.02]]),
    Property::number(
        (FORM, "width_share", "+ Share of parent"),
        0.0,
        (0.0, 2.0),
        (2, ""),
        "Adds this share of the parent's length.",
    ),
    Property::number(
        (FORM, "fold", "Fold"),
        15.0,
        (-90.0, 90.0),
        (1, "°"),
        "How far both halves fold up along the middle.",
    ),
    Property::number(
        (FORM, "curl_in", "Curl"),
        0.0,
        (-180.0, 180.0),
        (1, "°"),
        "How far the edges roll in.",
    ),
    Property::number(
        (AIM, "roll", "Roll"),
        0.0,
        (-180.0, 180.0),
        (1, "°"),
        "Turns the blade around its parent.",
    )
    .varies(),
    Property::number(
        (FORM, "blades", "Blades"),
        1.0,
        (1.0, 6.0),
        (0, ""),
        "Blades that cross each other in the middle.",
    ),
    Property::number(
        (FORM, "cuts", "Cuts"),
        0.0,
        (0.0, 60.0),
        (0, ""),
        "Splits both sides into this many leaflets.",
    ),
    Property::number(
        (MESH, "across", "Segments"),
        2.0,
        (1.0, 8.0),
        (0, ""),
        "Segments from the middle to each edge.",
    ),
];

/// Leaves, needles and petals.
const LEAF: [Property; 8] = [
    Property::of(
        (FORM, "outline", "Outline"),
        Holds::Choice(OUTLINES),
        "The shape of the leaf.",
    ),
    Property::of(
        (FORM, "style", "Made of"),
        Holds::Choice(STYLES),
        "The full outline, four folded triangles, one card with a picture of the leaf, two that cross, or one that always faces the viewer.",
    ),
    Property::number(
        (FORM, "size", "Size"),
        0.12,
        (0.001, 5.0),
        (3, " m"),
        "Length of a leaf.",
    )
    .varies()
    .across(),
    Property::number(
        (FORM, "width", "Width"),
        0.6,
        (0.02, 2.0),
        (2, ""),
        "Width as a share of the length.",
    )
    .varies(),
    Property::number(
        (FORM, "fold", "Fold"),
        25.0,
        (0.0, 90.0),
        (1, "°"),
        "How far both halves fold up along the middle.",
    ),
    Property::number(
        (FORM, "droop", "Droop"),
        15.0,
        (-180.0, 180.0),
        (1, "°"),
        "How far the leaf bends down towards its tip.",
    )
    .varies(),
    Property::number(
        (AIM, "sky", "Face the sky"),
        0.5,
        (0.0, 1.0),
        (2, ""),
        "Turns the upper side towards the light.",
    ),
    Property::number(
        (FORM, "stalk", "Stalk"),
        0.1,
        (0.0, 2.0),
        (2, ""),
        "Distance to the surface of the branch, as a share of the size.",
    ),
];

/// Rounded masses: the leaf clouds of stylized trees, fruit and buds.
const BLOB: [Property; 8] = [
    Property::of(
        (FORM, "form", "Form"),
        Holds::Choice(FORMS),
        "The shape before it gets lumps.",
    ),
    Property::number(
        (FORM, "size", "Size"),
        1.0,
        (0.002, 30.0),
        (3, " m"),
        "Width of a blob.",
    )
    .varies()
    .across(),
    Property::number(
        (FORM, "height", "Height"),
        0.8,
        (0.05, 5.0),
        (2, "×"),
        "Height compared to the width.",
    )
    .varies(),
    Property::number(
        (FORM, "lumps", "Lumps"),
        0.2,
        (0.0, 1.0),
        (2, ""),
        "How uneven the surface is.",
    ),
    Property::number(
        (FORM, "lump_size", "Lump size"),
        0.5,
        (0.05, 2.0),
        (2, "×"),
        "Size of the lumps compared to the blob.",
    ),
    Property::number(
        (AIM, "upright", "Upright"),
        1.0,
        (0.0, 1.0),
        (2, ""),
        "Stands straight at 1, follows its branch at 0.",
    ),
    Property::number(
        (FORM, "sink", "Sink"),
        0.3,
        (0.0, 1.0),
        (2, ""),
        "At 0 it stands on the place it grows at, at 0.5 it surrounds it, at 1 it hangs from it.",
    ),
    Property::number(
        (MESH, "rounds", "Detail"),
        2.0,
        (0.0, 5.0),
        (0, ""),
        "How finely the surface is divided at high quality.",
    ),
];

/// Values of `wraps`: what is inside of a canopy.
pub const WRAPS: &[&str] = &["all", "branch"];

/// One shape around a branch.
const CANOPY: [Property; 12] = [
    Property::of(
        (PLACE, "wraps", "Wraps"),
        Holds::Choice(WRAPS),
        "Goes around the branch and all branches on it, or around the branch alone.",
    ),
    Property::number(
        (PLACE, "knockout", "Knockout"),
        0.0,
        (0.0, 1.0),
        (2, ""),
        "Share of the branches that stay bare.",
    )
    .across(),
    Property::number(
        (PLACE, "start", "Start"),
        0.3,
        (0.0, 1.0),
        (2, ""),
        "Where on the parent it starts. Branches below stay outside, such as roots.",
    ),
    Property::number(
        (PLACE, "end", "End"),
        1.0,
        (0.0, 1.0),
        (2, ""),
        "Where on the parent it ends.",
    )
    .varies(),
    Property::number(
        (FORM, "size", "Thickness"),
        0.7,
        (0.02, 10.0),
        (2, " m"),
        "How far it reaches out from the wood inside.",
    )
    .varies()
    .across(),
    Property::number(
        (FORM, "taper", "Taper"),
        0.0,
        (-1.0, 1.0),
        (2, ""),
        "Gets thinner towards its end, or towards its start if it is negative.",
    ),
    Property::number(
        (FORM, "flat", "Flat underside"),
        0.3,
        (0.0, 1.0),
        (2, ""),
        "How flat it is below. At 0 it is as thick as above.",
    ),
    Property::number(
        (FORM, "plate", "Plate"),
        0.0,
        (0.0, 1.0),
        (2, ""),
        "Gathers it into a flat layer at the top of the wood inside, as in old cedars and bonsai.",
    ),
    Property::number(
        (FORM, "lumps", "Puffs"),
        0.4,
        (0.0, 1.0),
        (2, ""),
        "How far rounded clumps stand out.",
    ),
    Property::number(
        (FORM, "lump_size", "Puff size"),
        1.5,
        (0.3, 5.0),
        (2, "×"),
        "Size of the clumps compared to the thickness.",
    ),
    Property::number(
        (MESH, "facet", "Face size"),
        0.5,
        (0.1, 1.0),
        (2, "×"),
        "Length of the faces at high quality, compared to the thickness.",
    ),
    Property::number(
        (LOOK, "facing", "Light by side"),
        0.4,
        (0.0, 1.0),
        (2, ""),
        "What decides between the two colours: the height at 0, the way a face points at 1.",
    ),
];
/// The surface of canopies.
const CANOPY_LOOK: [Property; 5] = [
    Property::of(
        (LOOK, "color", "Colour above"),
        Holds::Color("#8dba46"),
        "The colour at the top.",
    ),
    Property::of(
        (LOOK, "under", "Colour below"),
        Holds::Color("#3f6b3a"),
        "The colour at the bottom and in the shade.",
    ),
    Property::number(
        (LOOK, "tones", "Tones"),
        0.15,
        (0.0, 1.0),
        (2, ""),
        "How much parts differ in colour.",
    ),
    Property::number(
        (LOOK, "soft", "Soft light"),
        0.3,
        (0.0, 1.0),
        (2, ""),
        "Shades the foliage as one round crown instead of single clumps.",
    ),
    Property::number(
        (WIND, "flutter", "Flutter"),
        0.05,
        (0.0, 1.0),
        (2, ""),
        "How far it trembles at full wind, as a share of its thickness.",
    ),
];

/// What closes the end of a branch.
const CAP: [Property; 8] = [
    Property::of(
        (PLACE, "ends", "Ends"),
        Holds::Choice(ENDS),
        "Closes only the ends that broke off, or every end.",
    ),
    Property::number(
        (FORM, "rim", "Rim"),
        0.12,
        (0.0, 0.9),
        (2, ""),
        "Width of the bark around the bare wood, as a share of the radius.",
    ),
    Property::number(
        (FORM, "rim_height", "Rim height"),
        0.12,
        (0.0, 2.0),
        (2, "×"),
        "How far the bark stands up around the wood, compared to the radius.",
    ),
    Property::number(
        (FORM, "depth", "Middle"),
        0.1,
        (-3.0, 3.0),
        (2, "×"),
        "Raises the wood in the middle, or hollows it out if it is negative.",
    ),
    Property::number(
        (FORM, "slant", "Slant"),
        0.0,
        (0.0, 70.0),
        (1, "°"),
        "Tilts the end to one side, as a saw or a storm leaves it.",
    ),
    Property::number(
        (FORM, "splinters", "Splinters"),
        0.4,
        (0.0, 2.0),
        (2, "×"),
        "How far torn wood stands out, compared to the radius.",
    ),
    Property::number(
        (FORM, "splinter_size", "Splinter size"),
        0.3,
        (0.05, 2.0),
        (2, "×"),
        "Width of the splinters compared to the radius.",
    ),
    Property::number(
        (MESH, "rings", "Rings"),
        4.0,
        (1.0, 16.0),
        (0, ""),
        "Rings of the wood at high quality.",
    ),
];
/// The wood inside a branch.
const WOOD_LOOK: [Property; 2] = [
    Property::of(
        (LOOK, "color", "Colour"),
        Holds::Color("#c9a97a"),
        "The colour of the bare wood. The rim has that of the bark.",
    ),
    Property::number(
        (LOOK, "tones", "Tones"),
        0.12,
        (0.0, 1.0),
        (2, ""),
        "How much parts differ in colour.",
    ),
];

/// What swells or opens bark.
const KNOT: [Property; 8] = [
    Property::of(
        (FORM, "form", "Form"),
        Holds::Choice(KNOTS),
        "A round burl, the scar of a lost branch, or a dark hollow.",
    ),
    Property::number(
        (FORM, "size", "Size"),
        0.15,
        (0.0, 10.0),
        (3, " m"),
        "Width of a knot, never more than the branch has.",
    )
    .varies()
    .across(),
    Property::number(
        (FORM, "size_share", "+ Share of parent"),
        0.0,
        (0.0, 2.0),
        (2, ""),
        "Adds this share of the parent's radius at that place.",
    ),
    Property::number(
        (FORM, "stretch", "Stretch"),
        1.2,
        (0.1, 6.0),
        (2, "×"),
        "Length along the branch compared to the width.",
    )
    .varies(),
    Property::number(
        (AIM, "roll", "Roll"),
        0.0,
        (-180.0, 180.0),
        (0, "°"),
        "Turns the knot on the bark.",
    )
    .varies(),
    Property::number(
        (FORM, "rise", "Rise"),
        0.25,
        (0.0, 1.5),
        (2, "×"),
        "How far it stands out compared to its width.",
    ),
    Property::number(
        (FORM, "lumps", "Lumps"),
        0.3,
        (0.0, 1.0),
        (2, ""),
        "How uneven the surface and the outline are.",
    ),
    Property::number(
        (FORM, "lump_size", "Lump size"),
        0.5,
        (0.05, 2.0),
        (2, "×"),
        "Size of the lumps compared to the knot.",
    ),
];
/// The middle of a knot.
const KNOT_LOOK: [Property; 4] = [
    Property::number(
        (FORM, "depth", "Depth"),
        1.0,
        (0.0, 4.0),
        (2, "×"),
        "How deep it goes compared to its width, but not through the branch. At 0 the bark stays closed.",
    )
    .only("form", &["hollow"]),
    Property::number(
        (MESH, "rings", "Rings"),
        6.0,
        (2.0, 16.0),
        (0, ""),
        "Rings from the edge to the middle at high quality.",
    ),
    Property::of(
        (LOOK, "color", "Colour"),
        Holds::Color("#8a6a4a"),
        "The colour of the wood in the middle. Around it is the bark of the branch.",
    )
    .only("form", &["scar", "hollow"]),
    Property::number(
        (LOOK, "tones", "Tones"),
        0.12,
        (0.0, 1.0),
        (2, ""),
        "How much parts differ in colour.",
    )
    .only("form", &["scar", "hollow"]),
];

/// What covers bark.
const SHELL: [Property; 9] = [
    Property::number(
        (PLACE, "knockout", "Knockout"),
        0.0,
        (0.0, 1.0),
        (2, ""),
        "Share of the branches that stay bare.",
    )
    .across(),
    Property::number(
        (PLACE, "start", "Start"),
        0.0,
        (0.0, 1.0),
        (2, ""),
        "Where on the parent it starts.",
    ),
    Property::number(
        (PLACE, "end", "End"),
        1.0,
        (0.0, 1.0),
        (2, ""),
        "Where on the parent it ends.",
    )
    .varies(),
    Property::of(
        (PLACE, "side", "Side"),
        Holds::Choice(SIDES),
        "The side that is covered first: all around, above like snow, below, or north like moss.",
    ),
    Property::number(
        (PLACE, "cover", "Cover"),
        0.5,
        (0.0, 1.0),
        (2, ""),
        "How much of the bark is covered.",
    ),
    Property::number(
        (PLACE, "patch", "Patch size"),
        0.25,
        (0.01, 10.0),
        (2, " m"),
        "Size of the patches it grows in.",
    ),
    Property::number(
        (FORM, "thickness", "Thickness"),
        0.02,
        (0.001, 1.0),
        (3, " m"),
        "How far it stands off the bark, never more than the branch is wide.",
    )
    .along(FULL),
    Property::number(
        (FORM, "lumps", "Lumps"),
        0.4,
        (0.0, 1.0),
        (2, ""),
        "How uneven the surface is.",
    ),
    Property::number(
        (MESH, "detail", "Detail"),
        1.0,
        (0.1, 8.0),
        (1, "×"),
        "A higher value follows the edges of the patches more closely.",
    ),
];
/// The surface of shells.
const SHELL_LOOK: [Property; 4] = [
    Property::of(
        (LOOK, "texture", "Texture"),
        Holds::Choice(COVERS),
        "Moss from a photo, a plain colour, or a picture of your own.",
    ),
    Property::number(
        (LOOK, "tint", "Tint"),
        0.0,
        (0.0, 1.0),
        (2, ""),
        "At 0 the texture keeps the colour of its photo, at 1 it gets the one below.",
    )
    .only("texture", &["own", "moss"]),
    Property::of(
        (LOOK, "color", "Colour"),
        Holds::Color("#5f7a35"),
        "The colour of the surface.",
    ),
    Property::number(
        (LOOK, "tones", "Tones"),
        0.15,
        (0.0, 1.0),
        (2, ""),
        "How much parts differ in colour.",
    ),
];
/// What stands off bark.
const FIN: [Property; 13] = [
    Property::of(
        (FORM, "form", "Form"),
        Holds::Choice(FINS),
        "A shelf mushroom, or a strip of bark that peels off.",
    ),
    Property::number(
        (FORM, "size", "Size"),
        0.15,
        (0.0, 10.0),
        (3, " m"),
        "Width of a fin, never more than the branch has.",
    )
    .varies()
    .across(),
    Property::number(
        (FORM, "size_share", "+ Share of parent"),
        0.0,
        (0.0, 2.0),
        (2, ""),
        "Adds this share of the parent's radius at that place.",
    ),
    Property::number(
        (FORM, "stretch", "Reach"),
        0.6,
        (0.1, 6.0),
        (2, "×"),
        "How far it reaches compared to the width.",
    )
    .varies(),
    Property::number(
        (AIM, "hang", "Hang down"),
        0.5,
        (0.0, 1.0),
        (2, ""),
        "Share of the strips that come off from above and hang down.",
    )
    .only("form", &["strip"]),
    Property::number(
        (AIM, "roll", "Roll"),
        0.0,
        (-180.0, 180.0),
        (0, "°"),
        "Turns the strip on the bark.",
    )
    .varies()
    .only("form", &["strip"]),
    Property::number(
        (AIM, "level", "Level"),
        1.0,
        (0.0, 1.0),
        (2, ""),
        "Grows level at 1, or at a right angle to the bark at 0.",
    )
    .only("form", &["shelf"]),
    Property::number(
        (FORM, "peel", "Lift"),
        35.0,
        (0.0, 120.0),
        (0, "°"),
        "How far the strip comes off the bark.",
    )
    .only("form", &["strip"]),
    Property::number(
        (FORM, "curl_in", "Curl"),
        20.0,
        (-360.0, 360.0),
        (0, "°"),
        "Bends the rim of a shelf down, and rolls up a strip.",
    ),
    Property::number(
        (FORM, "thickness", "Thickness"),
        0.12,
        (0.01, 1.0),
        (2, "×"),
        "Compared to the width.",
    ),
    Property::number(
        (FORM, "lumps", "Lumps"),
        0.3,
        (0.0, 1.0),
        (2, ""),
        "How uneven the edge is.",
    ),
    Property::number(
        (FORM, "lump_size", "Lump size"),
        0.5,
        (0.05, 2.0),
        (2, "×"),
        "Size of the lumps compared to the fin.",
    ),
    Property::number(
        (MESH, "rings", "Rows"),
        5.0,
        (2.0, 16.0),
        (0, ""),
        "Rows of triangles at high quality.",
    ),
];
/// The two sides of fins.
const FIN_LOOK: [Property; 3] = [
    Property::of(
        (LOOK, "color", "Colour"),
        Holds::Color("#b98a5a"),
        "The colour above, or outside.",
    ),
    Property::of(
        (LOOK, "under", "Colour below"),
        Holds::Color("#e6d5b4"),
        "The colour below, or inside.",
    ),
    Property::number(
        (LOOK, "tones", "Tones"),
        0.15,
        (0.0, 1.0),
        (2, ""),
        "How much parts differ in colour.",
    ),
];

/// A place for others.
const ZONE: [Property; 7] = [
    Property::number(
        (AIM, "angle", "Angle"),
        0.0,
        (0.0, 180.0),
        (0, "°"),
        "Which way it looks: along the parent at 0, away from it at 90.",
    )
    .varies(),
    Property::number(
        (AIM, "upright", "Upright"),
        0.0,
        (0.0, 1.0),
        (2, ""),
        "Turns it to look at the sky.",
    ),
    Property::number(
        (FORM, "radius", "Radius"),
        1.0,
        (0.001, 200.0),
        (3, " m"),
        "From its middle to its rim.",
    )
    .varies()
    .across(),
    Property::number(
        (FORM, "hole", "Hole"),
        0.0,
        (0.0, 0.99),
        (2, ""),
        "Share of the radius that stays empty in the middle.",
    ),
    Property::number(
        (FORM, "dome", "Dome"),
        0.0,
        (-2.0, 2.0),
        (2, "×"),
        "Raises the middle compared to the radius, or makes a bowl if it is negative.",
    ),
    Property::number(
        (FORM, "rise", "Rise"),
        0.0,
        (-10.0, 10.0),
        (3, " m"),
        "Distance from its parent.",
    ),
    Property::number(
        (PLACE, "scatter", "Scatter"),
        0.5,
        (0.0, 1.0),
        (2, ""),
        "Even like the seeds of a sunflower at 0, entirely by chance at 1.",
    ),
];

/// Where meshes from files go.
const OWN: [Property; 4] = [
    Property::number(
        (FORM, "size", "Size"),
        0.05,
        (0.001, 50.0),
        (3, " m"),
        "The longest side of the mesh.",
    )
    .varies()
    .across(),
    Property::number(
        (AIM, "upright", "Upright"),
        0.0,
        (0.0, 1.0),
        (2, ""),
        "Stands straight at 1, follows its angle at 0.",
    ),
    Property::number(
        (AIM, "twist", "Twist"),
        1.0,
        (0.0, 1.0),
        (2, ""),
        "How far each is turned around itself by chance.",
    ),
    Property::number(
        (FORM, "sink", "Sink"),
        0.0,
        (-1.0, 1.0),
        (2, "×"),
        "Moves it into what it grows on, compared to its size.",
    ),
];
/// What meshes from files are made of.
const OWN_LOOK: [Property; 4] = [
    Property::of(
        (LOOK, "surface", "Surface"),
        Holds::Choice(SURFACES),
        "Solid like a stone, or thin like a flower, which is seen from both sides and lets light through.",
    ),
    Property::of(
        (LOOK, "color", "Colour"),
        Holds::Color("#a08a70"),
        "The colour of the surface.",
    ),
    Property::number(
        (LOOK, "tones", "Tones"),
        0.15,
        (0.0, 1.0),
        (2, ""),
        "How much parts differ in colour.",
    ),
    Property::number(
        (WIND, "flutter", "Flutter"),
        0.0,
        (0.0, 1.0),
        (2, ""),
        "How far it trembles at full wind, as a share of its size.",
    ),
];

/// The surface of branches and vines.
const BARK_LOOK: [Property; 4] = [
    Property::of(
        (LOOK, "texture", "Texture"),
        Holds::Choice(BARKS),
        "Bark from photos, a plain colour, or a picture of your own.",
    ),
    Property::number(
        (LOOK, "tint", "Tint"),
        0.0,
        (0.0, 1.0),
        (2, ""),
        "At 0 the texture keeps the colour of its photo, at 1 it gets the one below.",
    )
    .only(
        "texture",
        &[
            "own",
            "furrowed",
            "plated",
            "scaly",
            "ridged",
            "smooth",
            "patchy",
            "craggy",
            "weathered",
            "cherry",
            "pine",
        ],
    ),
    Property::of(
        (LOOK, "color", "Colour"),
        Holds::Color("#6e5741"),
        "The colour of the surface.",
    ),
    Property::number(
        (LOOK, "tones", "Tones"),
        0.12,
        (0.0, 1.0),
        (2, ""),
        "How much parts differ in colour.",
    ),
];

/// The surface of fronds.
const FROND_LOOK: [Property; 4] = [
    Property::of(
        (LOOK, "color", "Colour"),
        Holds::Color("#5d8a3a"),
        "The colour of the surface.",
    ),
    Property::number(
        (LOOK, "tones", "Tones"),
        0.2,
        (0.0, 1.0),
        (2, ""),
        "How much parts differ in colour.",
    ),
    Property::number(
        (LOOK, "soft", "Soft light"),
        0.5,
        (0.0, 1.0),
        (2, ""),
        "Shades the foliage as one round crown instead of single leaves.",
    ),
    Property::number(
        (WIND, "flutter", "Flutter"),
        0.12,
        (0.0, 1.0),
        (2, ""),
        "How far it trembles at full wind, as a share of its size.",
    ),
];

/// The surface of leaves.
const LEAF_LOOK: [Property; 6] = [
    Property::of(
        (LOOK, "texture", "Texture"),
        Holds::Choice(PHOTOS),
        "Leaves from photos, drawn with the outline above, or a picture of your own.",
    ),
    Property::number(
        (LOOK, "tint", "Tint"),
        0.0,
        (0.0, 1.0),
        (2, ""),
        "At 0 the texture keeps the colour of its photo, at 1 it gets the one below.",
    )
    .only(
        "texture",
        &[
            "own", "oak", "dry oak", "maple", "ivy", "round", "toothed", "long", "spray",
            "blossom", "needles",
        ],
    ),
    Property::of(
        (LOOK, "color", "Colour"),
        Holds::Color("#55803a"),
        "The colour of the surface.",
    ),
    Property::number(
        (LOOK, "tones", "Tones"),
        0.3,
        (0.0, 1.0),
        (2, ""),
        "How much parts differ in colour.",
    ),
    Property::number(
        (LOOK, "soft", "Soft light"),
        0.5,
        (0.0, 1.0),
        (2, ""),
        "Shades the foliage as one round crown instead of single leaves.",
    ),
    Property::number(
        (WIND, "flutter", "Flutter"),
        0.12,
        (0.0, 1.0),
        (2, ""),
        "How far it trembles at full wind, as a share of its size.",
    ),
];

/// The surface of blobs.
const BLOB_LOOK: [Property; 4] = [
    Property::of(
        (LOOK, "color", "Colour"),
        Holds::Color("#6a9c45"),
        "The colour of the surface.",
    ),
    Property::number(
        (LOOK, "tones", "Tones"),
        0.15,
        (0.0, 1.0),
        (2, ""),
        "How much parts differ in colour.",
    ),
    Property::number(
        (LOOK, "soft", "Soft light"),
        0.5,
        (0.0, 1.0),
        (2, ""),
        "Shades the foliage as one round crown instead of single leaves.",
    ),
    Property::number(
        (WIND, "flutter", "Flutter"),
        0.05,
        (0.0, 1.0),
        (2, ""),
        "How far it trembles at full wind, as a share of its size.",
    ),
];

/// What the seasons do to leaves, blossoms and fruit. Only seen in a certain season.
const SEASONS: [Property; 3] = [
    Property::of(
        (YEAR, "cycle", "Cycle"),
        Holds::Choice(CYCLES),
        "When there are any. Leaves turn and fall, evergreens stay, blossoms are there in spring, late leaves come after them, fruit is there in summer and autumn, and straw dries but stays.",
    ),
    AUTUMN,
    SUMMER,
];
/// The same for fronds.
const BLADE_SEASONS: [Property; 3] = [
    Property::of(
        (YEAR, "cycle", "Cycle"),
        Holds::Choice(BLADES),
        "Straw dries in winter but stays, evergreens keep their colour, and leaves turn and fall.",
    ),
    AUTUMN,
    SUMMER,
];
const AUTUMN: Property = Property::of(
    (YEAR, "autumn", "Autumn colour"),
    Holds::Color("#c9862c"),
    "What leaves turn to before they fall.",
);
const SUMMER: Property = Property::of(
    (YEAR, "summer", "Summer colour"),
    Holds::Color("#55803a"),
    "The colour in summer of leaves that are made in another one, as a red maple.",
);
/// The properties that show only in a certain [`Season`](crate::Season).
pub const OF_THE_SEASON: &[&str] = &["cycle", "autumn", "summer"];

/// The properties that change the surface of a plant only. Its skeleton stays the same.
pub const OF_THE_SURFACE: &[&str] = &[
    "shading",
    "block",
    "fullness",
    "ragged",
    "block_tones",
    "ambient",
    "sway",
    "sides",
    "detail",
    "tiling",
    "blend",
    "body",
    "reach",
    "root_height",
    "uneven",
    "dirt",
    "relief",
    "winding",
    "second",
    "second_share",
    "cards",
    "pictures",
    "planes",
    "card_fold",
    "faces",
    "surface",
    "texture",
    "tint",
    "color",
    "tones",
    "soft",
    "flutter",
    "curl_in",
    "blades",
    "cuts",
    "across",
    "outline",
    "style",
    "form",
    "lumps",
    "lump_size",
    "rounds",
    "rim",
    "rim_height",
    "depth",
    "slant",
    "splinters",
    "splinter_size",
    "rings",
    "rise",
    "side",
    "cover",
    "patch",
    "thickness",
    "level",
    "peel",
    "under",
    "wraps",
    "taper",
    "flat",
    "plate",
    "facet",
    "facing",
];

/// Everything that can be set on a generator of this kind, in the order of the editor.
pub fn properties(kind: Kind) -> impl Iterator<Item = &'static Property> + Clone {
    let tables: [&'static [Property]; 5] = match kind {
        Kind::Tree => [&TREE, &[], &[], &[], &[]],
        Kind::Branch => [&PLACEMENT, &ANGLE, &BRANCH, &BARK_LOOK, &[]],
        Kind::Vine => [&VINE, &BARK_LOOK, &[], &[], &[]],
        Kind::Frond => [&FROND, &FROND_LOOK, &BLADE_SEASONS, &[], &[]],
        Kind::Leaf => [&PLACEMENT, &ANGLE, &LEAF, &LEAF_LOOK, &SEASONS],
        Kind::Blob => [&PLACEMENT, &ANGLE, &BLOB, &BLOB_LOOK, &SEASONS],
        Kind::Canopy => [&CANOPY, &CANOPY_LOOK, &SEASONS, &[], &[]],
        Kind::Cap => [&CAP, &WOOD_LOOK, &[], &[], &[]],
        Kind::Knot => [&PLACEMENT, &KNOT, &KNOT_LOOK, &[], &[]],
        Kind::Shell => [&SHELL, &SHELL_LOOK, &[], &[], &[]],
        Kind::Fin => [&PLACEMENT, &FIN, &FIN_LOOK, &[], &[]],
        Kind::Zone => [&PLACEMENT, &ZONE, &[], &[], &[]],
        Kind::Mesh => [&PLACEMENT, &ANGLE, &OWN, &OWN_LOOK, &[]],
        // It has a target instead of settings.
        Kind::Reference => [&[]; 5],
    };
    tables.into_iter().flatten()
}

/// The property with this key.
pub fn property(kind: Kind, key: &str) -> Option<&'static Property> {
    properties(kind).find(|p| p.key == key)
}

/// Reads a colour that is written `#rrggbb`.
pub fn parse_color(text: &str) -> Option<[u8; 3]> {
    let digits = text.strip_prefix('#')?.as_bytes();
    let digit = |i: usize| (*digits.get(i)? as char).to_digit(16);
    let pair = |i: usize| Some((digit(i)? * 16 + digit(i + 1)?) as u8);
    (digits.len() == 6).then_some([pair(0)?, pair(2)?, pair(4)?])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Curve;
    use std::collections::BTreeSet;

    #[test]
    fn the_table_is_sound() {
        for kind in Kind::ALL {
            let mut keys = BTreeSet::new();
            for p in properties(kind) {
                assert!(keys.insert(p.key), "{kind:?}: {} twice", p.key);
                assert!(p.about.ends_with('.'), "{}", p.key);
                match p.holds {
                    Holds::Number { default, range, .. } => {
                        assert!((range.0..=range.1).contains(&default), "{}", p.key);
                    }
                    Holds::Choice(names) => assert!(names.len() > 1, "{}", p.key),
                    Holds::Color(text) => assert!(parse_color(text).is_some(), "{}", p.key),
                }
                if let Some(points) = p.along {
                    assert!(Curve::new(points).is_some(), "{}", p.key);
                }
                if let Some((key, choices)) = p.only {
                    let Some(Holds::Choice(names)) = property(kind, key).map(|p| p.holds) else {
                        panic!("{} depends on {key}, which is no choice", p.key);
                    };
                    assert!(choices.iter().all(|c| names.contains(c)));
                }
            }
        }
    }

    #[test]
    fn colours_are_read_strictly() {
        assert_eq!(parse_color("#0aFf10"), Some([10, 255, 16]));
        for bad in ["", "#", "0aff10", "#0aff1", "#0aff100", "#gggggg", "#é1é1"] {
            assert_eq!(parse_color(bad), None, "{bad}");
        }
    }
}
