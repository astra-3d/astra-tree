# The node library

A plant is a tree of generators. Six kinds are enough for all ten examples, because each covers a family of parts; the 22 entries in the library are presets of them. This page explains how they work. [settings.md](settings.md) lists every setting.

| Kind | Makes | Grows on |
|---|---|---|
| [Tree](#tree) | the ground, and what is true for the whole plant | |
| [Branch](#branch) | trunks, boughs, twigs, roots, stalks, forks | Tree, Branch, Vine |
| [Vine](#vine) | stems that climb around a branch | Branch |
| [Frond](#frond) | blades along a branch: grass, palms, ferns | Branch, Vine |
| [Leaf](#leaf) | leaves, needles, petals | Branch, Vine |
| [Blob](#blob) | rounded masses: leaf clouds, cones, fruit, rocks | Tree, Branch, Vine |

The methods are our own unless a source is named.

## Placing parts

Branch, Leaf and Blob share how they are placed.

- **Count** puts a number of parts at even distances between First and Last. **Spread** moves them by chance, never past their neighbour, so there are no heaps and no holes.
- **Interval** goes by distance, so long boughs get more twigs than short ones. **Per group** parts share a place: 1 alternates, 2 is opposite, 3 or more a whorl.
- **Tip** puts them at the end of the parent, in a ring. The parent keeps enough thickness at its tip to carry them, which makes a fork.
- **Spiral** turns each group further around the parent. 137.5° is the golden angle that many plants use; 180° makes flat sprays, 90° crossed pairs.
- **Knockout** leaves parts out by chance, with a curve over the parent.
- **Angle** is between the part and its parent, with a curve: boughs that stand up at the top and out at the bottom.

On the ground, parts spread over a disc of the size *Ground radius*, evenly by area.

## Tree

One per model, cannot be deleted. **Scale** resizes everything. **Shading** *faceted* gives each triangle one flat face. **Ambient shade** darkens the inside of the crown. **Sway** is how far the top moves in the wind; places below move less, with the square of their height.

## Branch

**Spine.** The branch grows in steps. In each its direction turns by:

- *gravity*: towards the ground, or up towards the light. The turn is largest when the branch lies flat, and nothing when it already points there;
- *gnarl*: smooth noise with as many waves as *Bends*, so a branch wanders instead of trembling;
- *curl*: an even roll, for tendrils and young ferns;
- *zigzag*: left and right in turn, at every bend.

**Length** is a number plus a share of the parent's length. **Crown** multiplies it with an outline (cone, dome, ball, flame, column, umbrella) at the height where the branch grows. **Broken** cuts some branches off; their end is closed with a cap.

**Radius** is a number plus a share of the parent's radius *at that place*, and never more than the parent has there. **Flare** and **Ridges** widen the foot and give it buttresses.

**Repeat** lets a generator grow on itself: *Fork* with three repeats is a whole tree from one card. Each repeat is shorter by *Shrink*.

**The joint.** A branch starts inside its parent. Near the joint its normals change into those of the parent, so light runs across the seam (*Blend*). It is a shading trick and costs no triangles; from very near one can still see the edge. Real welding is planned.

**Cards** turn the branch with all that grows on it into a picture: *never*, *far* (Medium and below) or *always*. *Pictures* is how many different ones there are, *Planes* how many cross in each. See [architecture.md](architecture.md#meshes).

Presets: Trunk, Roots, Boughs, Whorls, Twigs, Fork, Twig cards, Fiddlehead, Stalks.

## Vine

Winds around its parent between First and Last, at the parent's radius plus its own plus *Lift*, so it lies on the bark even where the trunk bends or gets thinner. *Wander* moves it off its even winding with smooth noise. Vines carry twigs, leaves and fronds like branches do. They do not leave the parent yet or cross from tree to tree.

Presets: Climber, Lianas.

## Frond

A blade that follows its parent from Start to End, with a width along it. **Fold** lifts both halves, **Curl** rolls the edges, **Blades** crosses several. **Cuts** splits each side into leaflets with gaps between them, which makes a palm from the same blade as a banana leaf. At Low quality the cuts close.

Presets: Blade, Palm frond, Banana leaf.

## Leaf

**Outline** is one of seven shapes made for this program: oval, lance, drop, heart, oak, maple, needle. **Made of** chooses how much it costs: the full outline (10 to 20 triangles), four folded triangles, one card or two crossed cards with a picture of the outline. **Fold** and **Droop** bend it; **Face the sky** turns its upper side to the light.

Presets: Leaves, Needles, Maple leaves, Leaf cards, Petals.

## Blob

A ball, dome, cone or drop of nearly equal triangles, moved in and out by smooth noise (*Lumps*). A few of them make a stylized or low-poly crown. **Sink** sets how it sits: on its place, around it or hanging from it.

Presets: Leaf cloud, Cone tiers, Fruit.

## Recipes

| Plant | Generators |
|---|---|
| Broad-leaved tree | Trunk → Boughs → Twigs → Twigs → Leaves |
| Conifer | Trunk → Whorls → Twigs → Needles |
| Tree for a game | the same, with the last Twigs set to cards *far* or *always* |
| Low-poly tree | Trunk → Fork → Leaf cloud, with the Tree set to *faceted* |
| Stylized conifer | Trunk → Cone tiers |
| Palm | Trunk → Stalks (from First 0.96) → Palm frond |
| Grass | Stalks → Blade, on a ground of 0.2 m |
| Fern | Fiddlehead or Stalks → Frond with cuts |
| Ruin with ivy | Trunk with *Broken* → Climber → Twigs → Leaves |

## Planned

| Generator | What for | Idea |
|---|---|---|
| **Mesh** | your own leaves, fruit, scans as parts | placed like a Leaf, at each quality with its own version |
| **Knot** | scars, holes and burls in bark | moves the bark of its parent; no triangles of its own |
| **Shell** | moss, snow, lichen | a second skin over chosen sides of a branch, by direction |
| **Fin** | peeling bark, shelf mushrooms | strips that stand off the bark |
| **Attractor** | crowns that fill a shape or grow to the light | branches compete for points in space (Runions et al. 2007) |
| **Obstacle** | walls, wires, other trees | branches turn away from it or along it |
| **Reference** | the same twigs on several boughs | points at another generator, so one change reaches all places |
| **Zone** | several places on the ground, or a mesh, to grow on | a surface without parts of its own |
| **Camera card** | cheap leaves far away | a card that the shader turns to the viewer, so it needs a mark in the mesh |
| **Scatter** | fallen leaves, roots over stones | puts parts on a surface that is not the plant |

And for existing kinds: welded joints and caps with rings for Branch; vines that hang free and cross over; leaf outlines from a picture; growth and seasons for all.

## How this compares with SpeedTree

SpeedTree 10 lists 20 current generators and 5 legacy ones ([generator types](https://docs.unity.com/en-us/speedtree-modeler/10/generator-types)). This is where each stands here:

| SpeedTree | Astra Tree | State |
|---|---|---|
| **Main** | | |
| Tree | Tree | here |
| Branch | Branch; no drawing by hand yet | here |
| Leaf mesh | Leaf, with seven outlines; no meshes of your own yet | partly |
| Batched leaf | not needed: leaves are always made in bulk | here |
| Frond | Frond | here |
| Vine | Vine; does not leave its parent yet | here |
| Card (always faces the camera) | none; *cards* of a Branch or Leaf stand still, *Planes* cross them | planned |
| Zone (a disc or mesh to grow on) | *Ground radius* of the Tree, one disc only | planned |
| Base (grows on objects of the scene) | Scatter | planned |
| Reference (one generator used in several places) | none; *Repeat* only covers a branch on itself | planned |
| **Decorators** | | |
| Cap | *Broken* closes the end with a plain cap | partly |
| Knot, Decal | Knot | planned |
| Fin | Fin | planned |
| Shell | Shell | planned |
| **Scans** | | |
| Mesh | Mesh | planned |
| Mesh detail | Knot and Mesh together | planned |
| Mesh converter, Stitch, Target | | not planned |
| **Legacy** | | |
| Spine, Subdivision, Cage, Leaf, Proxy | replaced or removed there too | not needed |

[speedtree-reference.md](speedtree-reference.md) has the research.
