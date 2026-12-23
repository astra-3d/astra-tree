# Settings

Every setting of every kind of generator. A test writes this file from `crates/tree-model/src/properties.rs`; change the text there.

**±** can differ from part to part by chance. **P** has a curve over the parent, from the first to the last place on it. **B** has a curve from the base of a part to its tip.

## Tree

| Section | Setting | In files | Default | Values | | What it does |
|---|---|---|---|---|---|---|
| Plant | Scale | `scale` | 1× | 0.05 to 20 |  | Makes the whole plant larger or smaller. |
| Plant | Ground radius | `ground` | 0 m | 0 to 50 |  | Spreads what grows from the ground over a disc of this radius. |
| Look | Style | `shading` | smooth | smooth, faceted, blocks |  | Smooth for natural plants, faceted for a low-poly look, blocks for a plant made of cubes. |
| Look | Block size | `block` | 0.2 m | 0.02 to 2 |  | Edges of the cubes at high quality: half of it for Cinematic, larger ones for Medium and Low. A plant has at most 200 along its longest side. Only when `shading` is blocks. |
| Look | Fullness | `fullness` | 0.5 | 0 to 1 |  | How little is enough to fill a cube. Lower values leave out thin twigs and single leaves. Only when `shading` is blocks. |
| Look | Ragged leaves | `ragged` | 0.3 | 0 to 1 |  | How many single cubes stand out of the foliage. Only when `shading` is blocks. |
| Look | Block faces | `faces` | worn | worn, plain |  | Worn edges with the grain of wood and leaves, or one plain colour. Only when `shading` is blocks. |
| Look | Block tones | `block_tones` | 0.35 | 0 to 1 |  | How much cubes differ in colour. Only when `shading` is blocks. |
| Look | Ambient shade | `ambient` | 0.7 | 0 to 1 |  | Darkens parts deep inside the crown, where little light gets. |
| Wind | Sway | `sway` | 0.04 | 0 to 0.5 |  | How far the top moves at full wind, as a share of the height. |

## Branch

In the library: Trunk, Rough trunk, Pale trunk, Roots, Boughs, Whorls, Twigs, Fork, Broken branches, Twig cards, Fiddlehead, Stalks, Facing cards.

| Section | Setting | In files | Default | Values | | What it does |
|---|---|---|---|---|---|---|
| Generation | Mode | `mode` | count | count, interval, tip |  | A fixed number of parts, as many as the parent has room for, or all at its tip as a fork. |
| Generation | Count | `count` | 1 | 0 to 500 | ± | How many parts grow on each parent. Only when `mode` is count or tip. |
| Generation | Interval | `interval` | 0.5 m | 0.005 to 20 |  | Distance between groups along the parent, or between neighbours on a zone. Only when `mode` is interval. |
| Generation | Per group | `together` | 1 | 1 to 24 |  | Parts that grow at the same place: 1 alternates, 2 is opposite, more is a whorl. Only when `mode` is interval. |
| Generation | First | `first` | 0 | 0 to 1 |  | Lowest place on the parent, from its base at 0 to its tip at 1. On a zone, from its middle to its rim. Only when `mode` is count or interval. |
| Generation | Last | `last` | 1 | 0 to 1 |  | Highest place on the parent. Only when `mode` is count or interval. |
| Generation | Spread | `spread` | 0.3 | 0 to 1 |  | Moves parts away from their even places, up to halfway to the next. Only when `mode` is count or interval. |
| Generation | Spiral | `spiral` | 137.5° | 0 to 360 | ± | Turn around the parent from one group to the next. Only when `mode` is count or interval. |
| Generation | Knockout | `knockout` | 0 | 0 to 1 | P | Share of the parts that are left out by chance. |
| Orientation | Angle | `angle` | 55° | 0 to 180 | ± P | Angle to the direction in which the parent grows. |
| Generation | Repeat | `repeat` | 0 | 0 to 6 |  | Lets the branches carry branches of the same kind, this many times. |
| Generation | Shrink | `shrink` | 0.7× | 0.1 to 1 |  | Length of each repeat compared to the one before. |
| Spine | Length | `length` | 2 m | 0 to 60 | ± P | Length from base to tip. |
| Spine | + Share of parent | `length_share` | 0 | 0 to 2 |  | Adds this share of the parent's length. |
| Spine | Crown | `crown` | free | free, cone, dome, ball, flame, column, umbrella |  | Lets the length follow an outline from the lowest to the highest branch. |
| Spine | Gravity | `gravity` | 0 | -1 to 1 | ± P B | Bends down, or up towards the light if it is negative. |
| Spine | Gnarl | `gnarl` | 18° | 0 to 180 | ± B | How far the direction wanders by chance. |
| Spine | Bends | `bends` | 4 | 1 to 24 |  | How often it wanders between base and tip. |
| Spine | Curl | `curl` | 0° | -1080 to 1080 | ± B | Rolls the branch up, from base to tip. |
| Spine | Zigzag | `zigzag` | 0° | 0 to 90 |  | Turns from side to side at every bend, as young shoots do at their buds. |
| Spine | Broken | `broken` | 0 | 0 to 1 | P | Share of the branches that have lost their end. |
| Spine | Broken at | `broken_at` | 0.5 | 0.02 to 1 | ± | Where they broke, from base to tip. |
| Skin | Radius | `radius` | 0.04 m | 0 to 5 | ± P B | Radius at the base, never more than the parent has there. |
| Skin | + Share of parent | `radius_share` | 0 | 0 to 1 |  | Adds this share of the parent's radius at that place. |
| Skin | Flare | `flare` | 0 | 0 to 3 |  | Widens the base, as a share of the radius. |
| Skin | Flare height | `flare_height` | 0.4 m | 0.01 to 5 |  | How high the wider base reaches. |
| Skin | Ridges | `ridges` | 0 | 0 to 1 |  | Depth of the ridges that run up from the roots, strongest in the flare. |
| Skin | Ridge count | `ridge_count` | 5 | 2 to 16 |  | Number of ridges around the base. |
| Skin | Body | `body` | round | round, sculpted |  | Round with a texture that repeats, or sculpted: roots, knots and moss become one piece with the trunk, with a picture of its own. For what grows from the ground, up to three of each. Branches on it share one picture of the same kind. |
| Skin | Root reach | `reach` | 1 m | 0 to 10 |  | How far roots run out from the trunk before they go under. The ridge count says how many there are. Only when `body` is sculpted. |
| Skin | Root height | `root_height` | 0.7 m | 0 to 5 |  | How high up the trunk roots begin. Only when `body` is sculpted. |
| Skin | Uneven | `uneven` | 0.5 | 0 to 1 |  | How far the trunk is from round. Only when `body` is sculpted. |
| Skin | Twist | `winding` | 0° | -180 to 180 |  | How far its muscles and its bark wind around the trunk on each metre. Only when `body` is sculpted. |
| Skin | Bark depth | `relief` | 1× | 0 to 4 |  | How deep the cracks of its bark are. Only when `body` is sculpted. |
| Skin | Second bark | `second` | none | none, furrowed, plated, scaly, ridged, smooth, patchy, craggy, weathered, cherry, pine |  | Another bark that takes over in pieces, such as a weathered one. Only when `body` is sculpted. |
| Skin | Second share | `second_share` | 0.3 | 0 to 1 |  | How much of the trunk has the second bark. Only when `second` is furrowed or plated or scaly or ridged or smooth or patchy or craggy or weathered or cherry or pine. |
| Skin | Dirt | `dirt` | 0.6 | 0 to 1 |  | Earth on the foot of the trunk, first in its cracks. Only when `body` is sculpted. |
| Skin | Blend | `blend` | 1× | 0 to 6 |  | Hides the seam at the parent up to this many radii away: thick branches widen into it, others are shaded like it. |
| Segments | Sides | `sides` | 8 | 3 to 64 |  | Sides of the cross-section at high quality. |
| Segments | Detail | `detail` | 1× | 0.1 to 8 |  | Length segments: a higher value follows bends more closely. |
| Segments | Bark tiling | `tiling` | 1 | 0.1 to 20 |  | How often the bark repeats around the base. |
| Cards | As cards | `cards` | never | never, far, games, always |  | Shows the branch, with all that grows on it, as a flat picture with transparency: never, far away at Medium quality and below, for games at High as well, or always. |
| Cards | Pictures | `pictures` | 3 | 1 to 8 |  | Different pictures to choose from. Each takes room in the texture. Only when `cards` is far or games or always. |
| Cards | Planes | `planes` | 1 | 1 to 3 |  | Pictures that cross each other in every card. Only when `cards` is far or games or always. |
| Cards | Fold | `card_fold` | 0° | 0 to 80 |  | How far both halves of a card bend down along the branch, so that it is never seen as a line. Takes twice the triangles, at Medium quality and above. Only when `cards` is far or games or always. |
| Cards | Faces | `faces` | branch | branch, viewer |  | Cards lie along their branch, or always turn to the viewer, which needs a shader that knows how. Only when `cards` is far or games or always. |
| Wind | Swing | `swing` | 0.12 | 0 to 1 |  | How far the tip swings at full wind, as a share of the length. Thick branches swing less by themselves. |
| Look | Texture | `texture` | plain | plain, own, furrowed, plated, scaly, ridged, smooth, patchy, craggy, weathered, cherry, pine |  | Bark from photos, a plain colour, or a picture of your own. |
| Look | Tint | `tint` | 0 | 0 to 1 |  | At 0 the texture keeps the colour of its photo, at 1 it gets the one below. Only when `texture` is own or furrowed or plated or scaly or ridged or smooth or patchy or craggy or weathered or cherry or pine. |
| Look | Colour | `color` | #6e5741 | a colour |  | The colour of the surface. |
| Look | Tones | `tones` | 0.12 | 0 to 1 |  | How much parts differ in colour. |

## Vine

In the library: Climber, Lianas.

| Section | Setting | In files | Default | Values | | What it does |
|---|---|---|---|---|---|---|
| Generation | Count | `count` | 1 | 0 to 50 | ± | How many vines climb on each parent. |
| Generation | First | `first` | 0 | 0 to 1 |  | Where on the parent they start. |
| Generation | Last | `last` | 0.8 | 0 to 1 | ± | How far up the parent they climb. |
| Spine | Turns | `turns` | 2 | -40 to 40 | ± | How often they wind around the parent. The sign is the direction. |
| Spine | Wander | `wander` | 0.5 | 0 to 3 |  | How far they stray from an even winding, in quarter turns. |
| Spine | Lift | `lift` | 0 m | 0 to 2 | B | Distance to the bark. |
| Skin | Radius | `radius` | 0.012 m | 0 to 5 | ± P B | Radius at the base, never more than the parent has there. |
| Segments | Sides | `sides` | 8 | 3 to 64 |  | Sides of the cross-section at high quality. |
| Segments | Detail | `detail` | 1× | 0.1 to 8 |  | Length segments: a higher value follows bends more closely. |
| Segments | Bark tiling | `tiling` | 1 | 0.1 to 20 |  | How often the bark repeats around the base. |
| Look | Texture | `texture` | plain | plain, own, furrowed, plated, scaly, ridged, smooth, patchy, craggy, weathered, cherry, pine |  | Bark from photos, a plain colour, or a picture of your own. |
| Look | Tint | `tint` | 0 | 0 to 1 |  | At 0 the texture keeps the colour of its photo, at 1 it gets the one below. Only when `texture` is own or furrowed or plated or scaly or ridged or smooth or patchy or craggy or weathered or cherry or pine. |
| Look | Colour | `color` | #6e5741 | a colour |  | The colour of the surface. |
| Look | Tones | `tones` | 0.12 | 0 to 1 |  | How much parts differ in colour. |

## Frond

In the library: Blade, Palm frond, Banana leaf.

| Section | Setting | In files | Default | Values | | What it does |
|---|---|---|---|---|---|---|
| Shape | Start | `start` | 0 | 0 to 1 |  | Where on the parent the blade starts. |
| Shape | End | `end` | 1 | 0 to 1 |  | Where on the parent the blade ends. |
| Shape | Width | `width` | 0.1 m | 0 to 10 | ± P B | Width at the widest place. |
| Shape | + Share of parent | `width_share` | 0 | 0 to 2 |  | Adds this share of the parent's length. |
| Shape | Fold | `fold` | 15° | -90 to 90 |  | How far both halves fold up along the middle. |
| Shape | Curl | `curl_in` | 0° | -180 to 180 |  | How far the edges roll in. |
| Orientation | Roll | `roll` | 0° | -180 to 180 | ± | Turns the blade around its parent. |
| Shape | Blades | `blades` | 1 | 1 to 6 |  | Blades that cross each other in the middle. |
| Shape | Cuts | `cuts` | 0 | 0 to 60 |  | Splits both sides into this many leaflets. |
| Segments | Segments | `across` | 2 | 1 to 8 |  | Segments from the middle to each edge. |
| Look | Colour | `color` | #5d8a3a | a colour |  | The colour of the surface. |
| Look | Tones | `tones` | 0.2 | 0 to 1 |  | How much parts differ in colour. |
| Look | Soft light | `soft` | 0.5 | 0 to 1 |  | Shades the foliage as one round crown instead of single leaves. |
| Wind | Flutter | `flutter` | 0.12 | 0 to 1 |  | How far it trembles at full wind, as a share of its size. |
| Seasons | Cycle | `cycle` | straw | straw, evergreen, leaf |  | Straw dries in winter but stays, evergreens keep their colour, and leaves turn and fall. |
| Seasons | Autumn colour | `autumn` | #c9862c | a colour |  | What leaves turn to before they fall. |
| Seasons | Summer colour | `summer` | #55803a | a colour |  | The colour in summer of leaves that are made in another one, as a red maple. |

## Leaf

In the library: Leaves, Oak leaves, Ivy leaves, Broad leaves, Needle sprays, Needles, Maple leaves, Leaf cards, Petals, Fallen leaves.

| Section | Setting | In files | Default | Values | | What it does |
|---|---|---|---|---|---|---|
| Generation | Mode | `mode` | count | count, interval, tip |  | A fixed number of parts, as many as the parent has room for, or all at its tip as a fork. |
| Generation | Count | `count` | 1 | 0 to 500 | ± | How many parts grow on each parent. Only when `mode` is count or tip. |
| Generation | Interval | `interval` | 0.5 m | 0.005 to 20 |  | Distance between groups along the parent, or between neighbours on a zone. Only when `mode` is interval. |
| Generation | Per group | `together` | 1 | 1 to 24 |  | Parts that grow at the same place: 1 alternates, 2 is opposite, more is a whorl. Only when `mode` is interval. |
| Generation | First | `first` | 0 | 0 to 1 |  | Lowest place on the parent, from its base at 0 to its tip at 1. On a zone, from its middle to its rim. Only when `mode` is count or interval. |
| Generation | Last | `last` | 1 | 0 to 1 |  | Highest place on the parent. Only when `mode` is count or interval. |
| Generation | Spread | `spread` | 0.3 | 0 to 1 |  | Moves parts away from their even places, up to halfway to the next. Only when `mode` is count or interval. |
| Generation | Spiral | `spiral` | 137.5° | 0 to 360 | ± | Turn around the parent from one group to the next. Only when `mode` is count or interval. |
| Generation | Knockout | `knockout` | 0 | 0 to 1 | P | Share of the parts that are left out by chance. |
| Orientation | Angle | `angle` | 55° | 0 to 180 | ± P | Angle to the direction in which the parent grows. |
| Shape | Outline | `outline` | oval | oval, lance, drop, heart, oak, maple, needle |  | The shape of the leaf. |
| Shape | Made of | `style` | outline | outline, folded, card, crossed, facing |  | The full outline, four folded triangles, one card with a picture of the leaf, two that cross, or one that always faces the viewer. |
| Shape | Size | `size` | 0.12 m | 0.001 to 5 | ± P | Length of a leaf. |
| Shape | Width | `width` | 0.6 | 0.02 to 2 | ± | Width as a share of the length. |
| Shape | Fold | `fold` | 25° | 0 to 90 |  | How far both halves fold up along the middle. |
| Shape | Droop | `droop` | 15° | -180 to 180 | ± | How far the leaf bends down towards its tip. |
| Orientation | Face the sky | `sky` | 0.5 | 0 to 1 |  | Turns the upper side towards the light. |
| Shape | Stalk | `stalk` | 0.1 | 0 to 2 |  | Distance to the surface of the branch, as a share of the size. |
| Look | Texture | `texture` | drawn | drawn, own, oak, dry oak, maple, ivy, round, toothed, long, spray, blossom, needles |  | Leaves from photos, drawn with the outline above, or a picture of your own. |
| Look | Tint | `tint` | 0 | 0 to 1 |  | At 0 the texture keeps the colour of its photo, at 1 it gets the one below. Only when `texture` is own or oak or dry oak or maple or ivy or round or toothed or long or spray or blossom or needles. |
| Look | Colour | `color` | #55803a | a colour |  | The colour of the surface. |
| Look | Tones | `tones` | 0.3 | 0 to 1 |  | How much parts differ in colour. |
| Look | Soft light | `soft` | 0.5 | 0 to 1 |  | Shades the foliage as one round crown instead of single leaves. |
| Wind | Flutter | `flutter` | 0.12 | 0 to 1 |  | How far it trembles at full wind, as a share of its size. |
| Seasons | Cycle | `cycle` | leaf | leaf, evergreen, blossom, late, fruit, straw |  | When there are any. Leaves turn and fall, evergreens stay, blossoms are there in spring, late leaves come after them, fruit is there in summer and autumn, and straw dries but stays. |
| Seasons | Autumn colour | `autumn` | #c9862c | a colour |  | What leaves turn to before they fall. |
| Seasons | Summer colour | `summer` | #55803a | a colour |  | The colour in summer of leaves that are made in another one, as a red maple. |

## Blob

In the library: Leaf cloud, Cone tiers, Fruit.

| Section | Setting | In files | Default | Values | | What it does |
|---|---|---|---|---|---|---|
| Generation | Mode | `mode` | count | count, interval, tip |  | A fixed number of parts, as many as the parent has room for, or all at its tip as a fork. |
| Generation | Count | `count` | 1 | 0 to 500 | ± | How many parts grow on each parent. Only when `mode` is count or tip. |
| Generation | Interval | `interval` | 0.5 m | 0.005 to 20 |  | Distance between groups along the parent, or between neighbours on a zone. Only when `mode` is interval. |
| Generation | Per group | `together` | 1 | 1 to 24 |  | Parts that grow at the same place: 1 alternates, 2 is opposite, more is a whorl. Only when `mode` is interval. |
| Generation | First | `first` | 0 | 0 to 1 |  | Lowest place on the parent, from its base at 0 to its tip at 1. On a zone, from its middle to its rim. Only when `mode` is count or interval. |
| Generation | Last | `last` | 1 | 0 to 1 |  | Highest place on the parent. Only when `mode` is count or interval. |
| Generation | Spread | `spread` | 0.3 | 0 to 1 |  | Moves parts away from their even places, up to halfway to the next. Only when `mode` is count or interval. |
| Generation | Spiral | `spiral` | 137.5° | 0 to 360 | ± | Turn around the parent from one group to the next. Only when `mode` is count or interval. |
| Generation | Knockout | `knockout` | 0 | 0 to 1 | P | Share of the parts that are left out by chance. |
| Orientation | Angle | `angle` | 55° | 0 to 180 | ± P | Angle to the direction in which the parent grows. |
| Shape | Form | `form` | ball | ball, dome, cone, drop |  | The shape before it gets lumps. |
| Shape | Size | `size` | 1 m | 0.002 to 30 | ± P | Width of a blob. |
| Shape | Height | `height` | 0.8× | 0.05 to 5 | ± | Height compared to the width. |
| Shape | Lumps | `lumps` | 0.2 | 0 to 1 |  | How uneven the surface is. |
| Shape | Lump size | `lump_size` | 0.5× | 0.05 to 2 |  | Size of the lumps compared to the blob. |
| Orientation | Upright | `upright` | 1 | 0 to 1 |  | Stands straight at 1, follows its branch at 0. |
| Shape | Sink | `sink` | 0.3 | 0 to 1 |  | At 0 it stands on the place it grows at, at 0.5 it surrounds it, at 1 it hangs from it. |
| Segments | Detail | `rounds` | 2 | 0 to 5 |  | How finely the surface is divided at high quality. |
| Look | Colour | `color` | #6a9c45 | a colour |  | The colour of the surface. |
| Look | Tones | `tones` | 0.15 | 0 to 1 |  | How much parts differ in colour. |
| Look | Soft light | `soft` | 0.5 | 0 to 1 |  | Shades the foliage as one round crown instead of single leaves. |
| Wind | Flutter | `flutter` | 0.05 | 0 to 1 |  | How far it trembles at full wind, as a share of its size. |
| Seasons | Cycle | `cycle` | leaf | leaf, evergreen, blossom, late, fruit, straw |  | When there are any. Leaves turn and fall, evergreens stay, blossoms are there in spring, late leaves come after them, fruit is there in summer and autumn, and straw dries but stays. |
| Seasons | Autumn colour | `autumn` | #c9862c | a colour |  | What leaves turn to before they fall. |
| Seasons | Summer colour | `summer` | #55803a | a colour |  | The colour in summer of leaves that are made in another one, as a red maple. |

## Canopy

In the library: Crown, Bough crowns, Leaf plates, Pointed crown.

| Section | Setting | In files | Default | Values | | What it does |
|---|---|---|---|---|---|---|
| Generation | Wraps | `wraps` | all | all, branch |  | Goes around the branch and all branches on it, or around the branch alone. |
| Generation | Knockout | `knockout` | 0 | 0 to 1 | P | Share of the branches that stay bare. |
| Generation | Start | `start` | 0.3 | 0 to 1 |  | Where on the parent it starts. Branches below stay outside, such as roots. |
| Generation | End | `end` | 1 | 0 to 1 | ± | Where on the parent it ends. |
| Shape | Thickness | `size` | 0.7 m | 0.02 to 10 | ± P | How far it reaches out from the wood inside. |
| Shape | Taper | `taper` | 0 | -1 to 1 |  | Gets thinner towards its end, or towards its start if it is negative. |
| Shape | Flat underside | `flat` | 0.3 | 0 to 1 |  | How flat it is below. At 0 it is as thick as above. |
| Shape | Plate | `plate` | 0 | 0 to 1 |  | Gathers it into a flat layer at the top of the wood inside, as in old cedars and bonsai. |
| Shape | Puffs | `lumps` | 0.4 | 0 to 1 |  | How far rounded clumps stand out. |
| Shape | Puff size | `lump_size` | 1.5× | 0.3 to 5 |  | Size of the clumps compared to the thickness. |
| Segments | Face size | `facet` | 0.5× | 0.1 to 1 |  | Length of the faces at high quality, compared to the thickness. |
| Look | Light by side | `facing` | 0.4 | 0 to 1 |  | What decides between the two colours: the height at 0, the way a face points at 1. |
| Look | Colour above | `color` | #8dba46 | a colour |  | The colour at the top. |
| Look | Colour below | `under` | #3f6b3a | a colour |  | The colour at the bottom and in the shade. |
| Look | Tones | `tones` | 0.15 | 0 to 1 |  | How much parts differ in colour. |
| Look | Soft light | `soft` | 0.3 | 0 to 1 |  | Shades the foliage as one round crown instead of single clumps. |
| Wind | Flutter | `flutter` | 0.05 | 0 to 1 |  | How far it trembles at full wind, as a share of its thickness. |
| Seasons | Cycle | `cycle` | leaf | leaf, evergreen, blossom, late, fruit, straw |  | When there are any. Leaves turn and fall, evergreens stay, blossoms are there in spring, late leaves come after them, fruit is there in summer and autumn, and straw dries but stays. |
| Seasons | Autumn colour | `autumn` | #c9862c | a colour |  | What leaves turn to before they fall. |
| Seasons | Summer colour | `summer` | #55803a | a colour |  | The colour in summer of leaves that are made in another one, as a red maple. |

## Cap

In the library: Torn end, Sawn end, Hollow end.

| Section | Setting | In files | Default | Values | | What it does |
|---|---|---|---|---|---|---|
| Generation | Ends | `ends` | broken | broken, all |  | Closes only the ends that broke off, or every end. |
| Shape | Rim | `rim` | 0.12 | 0 to 0.9 |  | Width of the bark around the bare wood, as a share of the radius. |
| Shape | Rim height | `rim_height` | 0.12× | 0 to 2 |  | How far the bark stands up around the wood, compared to the radius. |
| Shape | Middle | `depth` | 0.1× | -3 to 3 |  | Raises the wood in the middle, or hollows it out if it is negative. |
| Shape | Slant | `slant` | 0° | 0 to 70 |  | Tilts the end to one side, as a saw or a storm leaves it. |
| Shape | Splinters | `splinters` | 0.4× | 0 to 2 |  | How far torn wood stands out, compared to the radius. |
| Shape | Splinter size | `splinter_size` | 0.3× | 0.05 to 2 |  | Width of the splinters compared to the radius. |
| Segments | Rings | `rings` | 4 | 1 to 16 |  | Rings of the wood at high quality. |
| Look | Colour | `color` | #c9a97a | a colour |  | The colour of the bare wood. The rim has that of the bark. |
| Look | Tones | `tones` | 0.12 | 0 to 1 |  | How much parts differ in colour. |

## Knot

In the library: Burls, Branch scars, Tree hollow.

| Section | Setting | In files | Default | Values | | What it does |
|---|---|---|---|---|---|---|
| Generation | Mode | `mode` | count | count, interval, tip |  | A fixed number of parts, as many as the parent has room for, or all at its tip as a fork. |
| Generation | Count | `count` | 1 | 0 to 500 | ± | How many parts grow on each parent. Only when `mode` is count or tip. |
| Generation | Interval | `interval` | 0.5 m | 0.005 to 20 |  | Distance between groups along the parent, or between neighbours on a zone. Only when `mode` is interval. |
| Generation | Per group | `together` | 1 | 1 to 24 |  | Parts that grow at the same place: 1 alternates, 2 is opposite, more is a whorl. Only when `mode` is interval. |
| Generation | First | `first` | 0 | 0 to 1 |  | Lowest place on the parent, from its base at 0 to its tip at 1. On a zone, from its middle to its rim. Only when `mode` is count or interval. |
| Generation | Last | `last` | 1 | 0 to 1 |  | Highest place on the parent. Only when `mode` is count or interval. |
| Generation | Spread | `spread` | 0.3 | 0 to 1 |  | Moves parts away from their even places, up to halfway to the next. Only when `mode` is count or interval. |
| Generation | Spiral | `spiral` | 137.5° | 0 to 360 | ± | Turn around the parent from one group to the next. Only when `mode` is count or interval. |
| Generation | Knockout | `knockout` | 0 | 0 to 1 | P | Share of the parts that are left out by chance. |
| Shape | Form | `form` | burl | burl, scar, hollow |  | A round burl, the scar of a lost branch, or a dark hollow. |
| Shape | Size | `size` | 0.15 m | 0 to 10 | ± P | Width of a knot, never more than the branch has. |
| Shape | + Share of parent | `size_share` | 0 | 0 to 2 |  | Adds this share of the parent's radius at that place. |
| Shape | Stretch | `stretch` | 1.2× | 0.1 to 6 | ± | Length along the branch compared to the width. |
| Orientation | Roll | `roll` | 0° | -180 to 180 | ± | Turns the knot on the bark. |
| Shape | Rise | `rise` | 0.25× | 0 to 1.5 |  | How far it stands out compared to its width. |
| Shape | Lumps | `lumps` | 0.3 | 0 to 1 |  | How uneven the surface and the outline are. |
| Shape | Lump size | `lump_size` | 0.5× | 0.05 to 2 |  | Size of the lumps compared to the knot. |
| Shape | Depth | `depth` | 1× | 0 to 4 |  | How deep it goes compared to its width, but not through the branch. At 0 the bark stays closed. Only when `form` is hollow. |
| Segments | Rings | `rings` | 6 | 2 to 16 |  | Rings from the edge to the middle at high quality. |
| Look | Colour | `color` | #8a6a4a | a colour |  | The colour of the wood in the middle. Around it is the bark of the branch. Only when `form` is scar or hollow. |
| Look | Tones | `tones` | 0.12 | 0 to 1 |  | How much parts differ in colour. Only when `form` is scar or hollow. |

## Shell

In the library: Moss, Snow, Lichen.

| Section | Setting | In files | Default | Values | | What it does |
|---|---|---|---|---|---|---|
| Generation | Knockout | `knockout` | 0 | 0 to 1 | P | Share of the branches that stay bare. |
| Generation | Start | `start` | 0 | 0 to 1 |  | Where on the parent it starts. |
| Generation | End | `end` | 1 | 0 to 1 | ± | Where on the parent it ends. |
| Generation | Side | `side` | around | around, above, below, north |  | The side that is covered first: all around, above like snow, below, or north like moss. |
| Generation | Cover | `cover` | 0.5 | 0 to 1 |  | How much of the bark is covered. |
| Generation | Patch size | `patch` | 0.25 m | 0.01 to 10 |  | Size of the patches it grows in. |
| Shape | Thickness | `thickness` | 0.02 m | 0.001 to 1 | B | How far it stands off the bark, never more than the branch is wide. |
| Shape | Lumps | `lumps` | 0.4 | 0 to 1 |  | How uneven the surface is. |
| Segments | Detail | `detail` | 1× | 0.1 to 8 |  | A higher value follows the edges of the patches more closely. |
| Look | Texture | `texture` | plain | plain, own, moss |  | Moss from a photo, a plain colour, or a picture of your own. |
| Look | Tint | `tint` | 0 | 0 to 1 |  | At 0 the texture keeps the colour of its photo, at 1 it gets the one below. Only when `texture` is own or moss. |
| Look | Colour | `color` | #5f7a35 | a colour |  | The colour of the surface. |
| Look | Tones | `tones` | 0.15 | 0 to 1 |  | How much parts differ in colour. |

## Fin

In the library: Shelf mushrooms, Peeling bark.

| Section | Setting | In files | Default | Values | | What it does |
|---|---|---|---|---|---|---|
| Generation | Mode | `mode` | count | count, interval, tip |  | A fixed number of parts, as many as the parent has room for, or all at its tip as a fork. |
| Generation | Count | `count` | 1 | 0 to 500 | ± | How many parts grow on each parent. Only when `mode` is count or tip. |
| Generation | Interval | `interval` | 0.5 m | 0.005 to 20 |  | Distance between groups along the parent, or between neighbours on a zone. Only when `mode` is interval. |
| Generation | Per group | `together` | 1 | 1 to 24 |  | Parts that grow at the same place: 1 alternates, 2 is opposite, more is a whorl. Only when `mode` is interval. |
| Generation | First | `first` | 0 | 0 to 1 |  | Lowest place on the parent, from its base at 0 to its tip at 1. On a zone, from its middle to its rim. Only when `mode` is count or interval. |
| Generation | Last | `last` | 1 | 0 to 1 |  | Highest place on the parent. Only when `mode` is count or interval. |
| Generation | Spread | `spread` | 0.3 | 0 to 1 |  | Moves parts away from their even places, up to halfway to the next. Only when `mode` is count or interval. |
| Generation | Spiral | `spiral` | 137.5° | 0 to 360 | ± | Turn around the parent from one group to the next. Only when `mode` is count or interval. |
| Generation | Knockout | `knockout` | 0 | 0 to 1 | P | Share of the parts that are left out by chance. |
| Shape | Form | `form` | shelf | shelf, strip |  | A shelf mushroom, or a strip of bark that peels off. |
| Shape | Size | `size` | 0.15 m | 0 to 10 | ± P | Width of a fin, never more than the branch has. |
| Shape | + Share of parent | `size_share` | 0 | 0 to 2 |  | Adds this share of the parent's radius at that place. |
| Shape | Reach | `stretch` | 0.6× | 0.1 to 6 | ± | How far it reaches compared to the width. |
| Orientation | Hang down | `hang` | 0.5 | 0 to 1 |  | Share of the strips that come off from above and hang down. Only when `form` is strip. |
| Orientation | Roll | `roll` | 0° | -180 to 180 | ± | Turns the strip on the bark. Only when `form` is strip. |
| Orientation | Level | `level` | 1 | 0 to 1 |  | Grows level at 1, or at a right angle to the bark at 0. Only when `form` is shelf. |
| Shape | Lift | `peel` | 35° | 0 to 120 |  | How far the strip comes off the bark. Only when `form` is strip. |
| Shape | Curl | `curl_in` | 20° | -360 to 360 |  | Bends the rim of a shelf down, and rolls up a strip. |
| Shape | Thickness | `thickness` | 0.12× | 0.01 to 1 |  | Compared to the width. |
| Shape | Lumps | `lumps` | 0.3 | 0 to 1 |  | How uneven the edge is. |
| Shape | Lump size | `lump_size` | 0.5× | 0.05 to 2 |  | Size of the lumps compared to the fin. |
| Segments | Rows | `rings` | 5 | 2 to 16 |  | Rows of triangles at high quality. |
| Look | Colour | `color` | #b98a5a | a colour |  | The colour above, or outside. |
| Look | Colour below | `under` | #e6d5b4 | a colour |  | The colour below, or inside. |
| Look | Tones | `tones` | 0.15 | 0 to 1 |  | How much parts differ in colour. |

## Zone

In the library: Scatter area, Flower head.

| Section | Setting | In files | Default | Values | | What it does |
|---|---|---|---|---|---|---|
| Generation | Mode | `mode` | count | count, interval, tip |  | A fixed number of parts, as many as the parent has room for, or all at its tip as a fork. |
| Generation | Count | `count` | 1 | 0 to 500 | ± | How many parts grow on each parent. Only when `mode` is count or tip. |
| Generation | Interval | `interval` | 0.5 m | 0.005 to 20 |  | Distance between groups along the parent, or between neighbours on a zone. Only when `mode` is interval. |
| Generation | Per group | `together` | 1 | 1 to 24 |  | Parts that grow at the same place: 1 alternates, 2 is opposite, more is a whorl. Only when `mode` is interval. |
| Generation | First | `first` | 0 | 0 to 1 |  | Lowest place on the parent, from its base at 0 to its tip at 1. On a zone, from its middle to its rim. Only when `mode` is count or interval. |
| Generation | Last | `last` | 1 | 0 to 1 |  | Highest place on the parent. Only when `mode` is count or interval. |
| Generation | Spread | `spread` | 0.3 | 0 to 1 |  | Moves parts away from their even places, up to halfway to the next. Only when `mode` is count or interval. |
| Generation | Spiral | `spiral` | 137.5° | 0 to 360 | ± | Turn around the parent from one group to the next. Only when `mode` is count or interval. |
| Generation | Knockout | `knockout` | 0 | 0 to 1 | P | Share of the parts that are left out by chance. |
| Orientation | Angle | `angle` | 0° | 0 to 180 | ± | Which way it looks: along the parent at 0, away from it at 90. |
| Orientation | Upright | `upright` | 0 | 0 to 1 |  | Turns it to look at the sky. |
| Shape | Radius | `radius` | 1 m | 0.001 to 200 | ± P | From its middle to its rim. |
| Shape | Hole | `hole` | 0 | 0 to 0.99 |  | Share of the radius that stays empty in the middle. |
| Shape | Dome | `dome` | 0× | -2 to 2 |  | Raises the middle compared to the radius, or makes a bowl if it is negative. |
| Shape | Rise | `rise` | 0 m | -10 to 10 |  | Distance from its parent. |
| Generation | Scatter | `scatter` | 0.5 | 0 to 1 |  | Even like the seeds of a sunflower at 0, entirely by chance at 1. |

## Reference

In the library: Reference.

| Section | Setting | In files | Default | Values | | What it does |
|---|---|---|---|---|---|---|

## Mesh

In the library: Own mesh.

| Section | Setting | In files | Default | Values | | What it does |
|---|---|---|---|---|---|---|
| Generation | Mode | `mode` | count | count, interval, tip |  | A fixed number of parts, as many as the parent has room for, or all at its tip as a fork. |
| Generation | Count | `count` | 1 | 0 to 500 | ± | How many parts grow on each parent. Only when `mode` is count or tip. |
| Generation | Interval | `interval` | 0.5 m | 0.005 to 20 |  | Distance between groups along the parent, or between neighbours on a zone. Only when `mode` is interval. |
| Generation | Per group | `together` | 1 | 1 to 24 |  | Parts that grow at the same place: 1 alternates, 2 is opposite, more is a whorl. Only when `mode` is interval. |
| Generation | First | `first` | 0 | 0 to 1 |  | Lowest place on the parent, from its base at 0 to its tip at 1. On a zone, from its middle to its rim. Only when `mode` is count or interval. |
| Generation | Last | `last` | 1 | 0 to 1 |  | Highest place on the parent. Only when `mode` is count or interval. |
| Generation | Spread | `spread` | 0.3 | 0 to 1 |  | Moves parts away from their even places, up to halfway to the next. Only when `mode` is count or interval. |
| Generation | Spiral | `spiral` | 137.5° | 0 to 360 | ± | Turn around the parent from one group to the next. Only when `mode` is count or interval. |
| Generation | Knockout | `knockout` | 0 | 0 to 1 | P | Share of the parts that are left out by chance. |
| Orientation | Angle | `angle` | 55° | 0 to 180 | ± P | Angle to the direction in which the parent grows. |
| Shape | Size | `size` | 0.05 m | 0.001 to 50 | ± P | The longest side of the mesh. |
| Orientation | Upright | `upright` | 0 | 0 to 1 |  | Stands straight at 1, follows its angle at 0. |
| Orientation | Twist | `twist` | 1 | 0 to 1 |  | How far each is turned around itself by chance. |
| Shape | Sink | `sink` | 0× | -1 to 1 |  | Moves it into what it grows on, compared to its size. |
| Look | Surface | `surface` | solid | solid, thin |  | Solid like a stone, or thin like a flower, which is seen from both sides and lets light through. |
| Look | Colour | `color` | #a08a70 | a colour |  | The colour of the surface. |
| Look | Tones | `tones` | 0.15 | 0 to 1 |  | How much parts differ in colour. |
| Wind | Flutter | `flutter` | 0 | 0 to 1 |  | How far it trembles at full wind, as a share of its size. |

## Examples

- **Oak**: An old tree, sculpted with its roots, knots and moss. Every leaf at Cinematic, 30,000 triangles for games at High.
- **Birch**: A slender trunk with hanging twigs.
- **Spruce**: Whorls of boughs that become shorter towards the top.
- **Shrub**: Many stems from one place.
- **Palm**: Fronds with many leaflets on a ringed trunk.
- **Grass**: A clump of single blades.
- **Ivy trunk**: A broken trunk with vines that carry leaves.
- **Low-poly tree**: Forks with faceted leaf clouds.
- **Chunky tree**: A stout trunk with one crown in large faces, light above and dark below.
- **Block oak**: An old mossy tree of cubes with plates of leaves. Any plant can be made of them.
- **Toy pine**: A stylized conifer made of cones.
- **Game maple**: Every twig is a card, ready for a game.
- **Old stump**: Torn wood, moss, mushrooms and a hollow, among fallen leaves.
- **Sunflower**: Petals and seeds on a zone, which side stems repeat.
- **Sakura**: An old cherry in blossom, leaning and twisted, for games at High.
- **Pine**: An old Scots pine, orange above and grey below, for games at High.
- **Red maple**: A round crown in red, green in summer.
- **Golden ash**: A tall crown of narrow leaves in gold.
- **Beech**: A wide dome on smooth grey bark.
- **Linden**: A dense crown that narrows towards the top.
- **Poplar**: A slender column, for avenues.
- **Weeping willow**: Long whips with narrow leaves that hang to the ground.
- **Acacia**: A flat umbrella over a bent trunk, as in the savanna.
- **Olive**: An old twisted trunk under silvery leaves, with fruit.
- **Apple tree**: A low round crown full of apples.
- **Blue spruce**: An even cone of blue needles.
- **Fir**: Tall and dark, with boughs that hang a little.
- **Larch**: A conifer that turns gold and loses its needles.
- **Cypress**: A narrow dark flame, as in the south.
- **Banana plant**: Broad torn leaves on soft stems.
- **Bamboo**: A stand of jointed canes.
- **Cactus**: A ribbed column with arms, thorns and blooms.
- **Agave**: A rosette of thick pointed leaves.
- **Boxwood**: A dense evergreen ball.
- **Hydrangea**: Large leaves under round heads of blue flowers.
- **Rose bush**: Red roses, petal by petal.
- **Berry bush**: Red berries among round leaves.
- **Juniper**: Low and wide, with blue-green needles.
- **Lavender**: Violet spikes over grey leaves.
- **Fern**: Arching fronds with young ones rolled up between them.
- **Meadow grass**: Low grass with ripe stalks above it.
- **Wheat**: Ripe ears with beards.
- **Reeds**: Tall leaves with cattails, for the edge of water.
- **Pampas grass**: A fountain of leaves with pale plumes.
- **Daisies**: White petals around yellow hearts.
- **Poppies**: Red cups on thin stalks.
- **Tulips**: Closed cups over broad leaves, in spring.
- **Cornflowers**: Blue flowers with fringed petals.
- **Foxglove**: Tall spikes of purple bells.
