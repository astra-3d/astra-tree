# The node library

A plant is a tree of generators. There are fourteen kinds, each for a family of parts; the entries in the library are presets of them. This page explains how they work. [settings.md](settings.md) lists every setting.

| Kind | Makes | Grows on |
|---|---|---|
| [Tree](#tree) | the ground, and what is true for the whole plant | |
| [Branch](#branch) | trunks, boughs, twigs, roots, stalks, forks | Tree, Zone, Branch, Vine |
| [Vine](#vine) | stems that climb around a branch | Branch |
| [Frond](#frond) | blades along a branch: grass, palms, ferns | Branch, Vine |
| [Leaf](#leaf) | leaves, needles, petals | Zone, Branch, Vine |
| [Blob](#blob) | rounded masses: leaf clouds, cones, fruit, rocks | Tree, Zone, Branch, Vine |
| [Canopy](#canopy) | one chunky crown around a branch and its twigs | Branch, Vine |
| [Mesh](#mesh) | your own models from OBJ files | Tree, Zone, Branch, Vine |
| [Cap](#cap) | torn, sawn and hollow ends | Branch |
| [Knot](#knot) | burls, scars and hollows in bark | Branch, Vine |
| [Shell](#shell) | moss, snow, lichen | Branch, Vine |
| [Fin](#fin) | shelf mushrooms, peeling bark | Branch, Vine |
| [Zone](#zone) | an area for others to grow on, not seen itself | Tree, Branch, Vine |
| [Reference](#reference) | another part of the plant once more | wherever that grows |

The methods are our own unless a source is named.

## Placing parts

Branch, Leaf, Blob, Mesh, Knot, Fin and Zone share how they are placed.

- **Count** puts a number of parts at even distances between First and Last. **Spread** moves them by chance, never past their neighbour, so there are no heaps and no holes.
- **Interval** goes by distance, so long boughs get more twigs than short ones. **Per group** parts share a place: 1 alternates, 2 is opposite, 3 or more a whorl.
- **Tip** puts them at the end of the parent, in a ring. The parent keeps enough thickness at its tip to carry them, which makes a fork.
- **Spiral** turns each group further around the parent. 137.5° is the golden angle that many plants use; 180° makes flat sprays, 90° crossed pairs.
- **Knockout** leaves parts out by chance, with a curve over the parent.
- **Angle** is between the part and its parent, with a curve: boughs that stand up at the top and out at the bottom.

On a **Zone**, places go from its middle to its rim, and *Interval* is the distance between neighbours, so a larger zone gets more parts.

On the ground, parts spread over a disc of the size *Ground radius*, evenly by area.

## Tree

One per model, cannot be deleted. **Scale** resizes everything. **Style** is *smooth*, *faceted*, which gives each triangle one flat face, or *blocks*. **Ambient shade** darkens the inside of the crown. **Sway** is how far the top moves in the wind; places below move less, with the square of their height.

### Blocks

Turns the whole plant into cubes that stand on a grid from the ground up, so they fit the grid of a voxel world with the same **Block size**. A cube is filled when there is enough surface in it, which **Fullness** decides, and gets the colour of whatever fills most of it. Hollows inside are left out. Neighbours move together in the wind, so no gaps open. **Ragged leaves** adds single cubes to the edge of the foliage and **Block tones** gives each cube its own shade. **Block faces** are *worn*, with bevelled edges and the grain of wood or leaves from a picture, or *plain*; plain ones show 0 to 1 of a texture, for games that put their own pictures on blocks.

The size of the blocks is that of High, with faces of neighbours joined where they look alike, for games. Medium and Low have blocks 1.5 and 2.5 times as large; Cinematic has blocks half as large, each with faces of its own. The Block oak has 19,000 triangles at High.

Loose leaves make a noisy lump of cubes. Canopies on thick boughs look better: see the example Block oak.

## Branch

**Spine.** The branch grows in steps. In each its direction turns by:

- *gravity*: towards the ground, or up towards the light. The turn is largest when the branch lies flat, and nothing when it already points there;
- *gnarl*: smooth noise with as many waves as *Bends*, so a branch wanders instead of trembling;
- *curl*: an even roll, for tendrils and young ferns;
- *zigzag*: left and right in turn, at every bend.

**Length** is a number plus a share of the parent's length. **Crown** multiplies it with an outline (cone, dome, ball, flame, column, umbrella) at the height where the branch grows. **Broken** cuts some branches off; their end is closed with a plain cap, or with a better one by the generator [Cap](#cap).

**Radius** is a number plus a share of the parent's radius *at that place*, and never more than the parent has there. **Flare** and **Ridges** widen the foot and give it buttresses.

**Repeat** lets a generator grow on itself: *Fork* with three repeats is a whole tree from one card. Each repeat is shorter by *Shrink*.

**Drawn limbs.** A generator can hold limbs with a path of their own, `drawn` in the file: points in metres with the radius there, each limb on the parent or on one before it. They take the place of those that would grow by chance, and everything else grows on them as usual, so a tree can have the skeleton of a certain one. *Sakura* is made like this. References do not repeat them.

The tools at the left of the viewport make and change them with the pointer:

| Tool | Key | |
| --- | --- | --- |
| Turn the view | H | The first button turns the plant, and nothing is changed |
| Select | V | Click a limb or a point, or drag a rectangle beside them. Drag a point to bend the limb there, or a limb to move it along the wood. Double-click a chosen limb for one more point |
| Lasso | L | Draw a line around points of any number of limbs |
| Draw | P | Drag from the wood for a new limb, as thick as its length and the wood below ask for. From a trunk it joins the boughs, so that leaves grow on it; with Alt it stays with the trunk. Alt and drag from the ground makes another trunk |
| Rotate | R | Turns limbs around their base, or what is beyond the first chosen point around that. Shift: steps of 15° |
| Turn around itself | W | Drag left or right to roll limbs around the line from base to tip, with all that is on them. Shift: steps of 15° |
| Longer or shorter | S | The same with their length |
| Thickness | T | Drag to the right for thicker wood |
| Cut | C | Click a limb to cut it off there, with all that is drawn beyond |
| Brush | B | Paint density, colour, size or the way they grow on leaves and twigs, see below |
| Stamp | K | Put a burl, scar, hollow, mushrooms or a broken stub on the bark, see below |

Everything that is chosen is changed at once. With *Select* and *Lasso*, Shift adds to it, and Alt with a region takes away; `Cmd/Ctrl A` chooses all limbs of the generator. *Soft* says how far a limb bends around a point, in percent of its length; Alt moves the points alone. *Thinner*, *Thicker* (`-`, `+`), *Smooth*, *Duplicate* (`Cmd/Ctrl D`) and *Delete* are in the row above. Escape lets go of all, then of the tool. The second button turns the plant with every tool.

**Brush.** The upper row says what it changes, on *Leaves* (with blossoms, blobs and meshes) or on *Twigs* that carry them; with one of those generators selected, only on that.

| | First way | Second way (X, or Alt for one stroke) |
| --- | --- | --- |
| Density | More of them | Fewer |
| Colour | Covers leaves with a colour; the arrow opens an editor for any other | Brings their own back |
| Size | Larger, up to three times | Smaller, down to a quarter |
| Comb | They turn the way you paint, twigs more towards their tips | They let go again |

*Strength* is how much one stroke does; `[` and `]` change the size of the brush. Dots and lines show what will change, and the plant follows when the button is let go. Dabs are kept in the model (`brushed`, up to 4,096 for each generator) and hold on to the nearest limb, so they move with it when it is bent; without that limb they do nothing. *Reset* takes all of them back, *Brushed* in the details those of one generator. More leaves are more triangles: the number is at the bottom right.

Colours are in the corners of the mesh, so glTF files have them; most programs do not read them from OBJ. Where leaves are cards, those that are coloured share one more picture without a colour. Where twigs are cards, there is one more picture for each kind of twig that the brush changed (its colour, and whether it is bare, sparse or dense), up to five for each generator, so both are coarser from afar.

![A side of Sakura in autumn, with the brush](images/brush.png)

**Stamp.** Click any bark, whatever is selected: the ring shows where it goes and how wide it gets. *Size* (`[` and `]`) is in percent of the branch there. Drag one to move it along branches of the same generator; Delete, or Alt and a click, takes it away. Each kind has a generator of its own under that of the branch (*Placed hollows* and so on), made with the first one, so its form and colours can be changed in the details like those of any other. They are kept as places on their branch (`stamped`, up to 1,024 for each generator), and go along when it is bent or rolled; without that branch they are not there. On sculpted trunks burls, scars and hollows are part of the form.

The other tools work on the limbs of one generator. A click on a limb of another one goes there. With more than 300 points, only those of the chosen limbs are shown; a lasso reaches the others too.

Limbs that grew by chance are taken over with the first change, in the same places and with the same twigs. Limbs that grow on a bent one move with it, also those of other generators. At most 256 can be drawn for each generator, so this is for trunks and boughs, not for twigs. A new limb lies as far from the camera as the place it starts from; turn the plant to bend it in depth. *Drawn* in the details removes all of them, and limbs grow by chance again.

![Bending a limb of Sakura](images/drawing.png)

**The joint.** A branch starts inside its parent. Near the joint its normals change into those of the parent, so light runs across the seam (*Blend*). That costs no triangles. Thicker branches also get a collar, and thin ones on a trunk as well (not at Low): they widen in a curve, and their bark runs out on the parent along its own cracks. Where the two have different bark, as a dead branch on a living trunk, that of the parent runs up on the branch. A sculpted trunk swells towards thick branches. Exported files have collars with a plain edge for now. *Blend* says how wide a collar is. Where the two barks meet shows least if their cracks are about as large (*Bark tiling*).

**Body** *sculpted* makes a trunk from one piece. *Ridge count* roots run out of it by *Root reach*, and knots and shells on it are no meshes of their own but part of its form and its one picture, in which moss sits in the cracks and *Dirt* at the foot. The picture is laid from pieces of the scan that keep their shape and join where one stands out over the other, so nothing repeats or is stretched. *Second bark* takes over some of the pieces, and *Bark depth* makes the cracks deeper. In Cinematic that depth is in the mesh. *Twist* winds the muscles, the bark and the foot of the trunk around it, as old cherries do. It is for what grows from the ground, up to three of each generator. On branches, *sculpted* means that all of a generator share one picture of the same kind, which repeats along them, so they look like the trunk they grow on; moss on them is part of it. Vines still follow the round trunk.

**Materials.** Branches and leaves can wear a material in place of their texture: nodes that hand on layers (colour, height, roughness) and masks. *Scan*, *Own texture* and *Plain* make layers, *Blend*, *Settle* and *Adjust* change them, *Noise*, *Place*, *Leaf part*, *Marks* and *Combine* make masks. Trunks of one piece get a picture of their own from it, and branches one that repeats along them, so both look alike. Knots, dirt and shells come on top. *Second bark*, *Bark depth*, *Tint* and the texture do nothing then. *Sakura* wears one.

On leaves, the texture keeps giving the outline, and *Own texture* shows it inside. *Leaf part* finds the edge, the tip and the middle, *Place* the veins (*cracks*, *ridges*) and the stalk (*foot*). Sizes count a tenth there, so patches of 0.3 m are 3 cm large. Leaves that are drawn have no picture and wear nothing. On branches, *Own texture* brings your own picture into a material. The petals and the young leaves of *Sakura* are made this way.

*Material* in the details of a branch or of leaves chooses one or makes a new one, which begins as what they look like. The *Material* tab beside the hierarchy shows its nodes: add them from the library, with a right click, or by letting go of a wire over empty ground; orange wires carry layers, grey ones masks. The tree changes with every edit. Every node shows a small picture of what it makes, on a piece of bark or on the leaf; masks are white where there is much. The arrow in its title hides it. One material can be worn by many; *Copy it for the selected generator* makes one that can be changed alone.

![The bark of Sakura as nodes](images/material.png)

![Its petals](images/petals.png)

**Cards** turn the branch with all that grows on it into a picture: *never*, *far* (Medium and below), *games* (High and below, while Cinematic has every leaf) or *always*. **Fold** bends both halves of a card down along its branch, so that it is never seen as a line. *Pictures* is how many different ones there are, *Planes* how many cross in each. **Faces** *viewer* makes cards that a shader turns to the camera ([wind.md](wind.md#cards-that-face-the-viewer)). See [architecture.md](architecture.md#meshes).

**Texture** gives it one of six barks from photos; *Bark tiling* says how often it repeats around the base, and *Tint* how much of your own colour it gets. Thick trunks need 2 or more, or the furrows look too large. *Plain* has only the colour, which suits low-poly plants. *Own* takes a picture of yours.

Presets: Trunk, Rough trunk, Pale trunk, Roots, Boughs, Whorls, Twigs, Fork, Twig cards, Facing cards, Fiddlehead, Stalks.

### Pictures of your own

Set *Texture* to *own* and choose a file below it.

- **Bark**: a PNG or JPEG. It repeats, so its left and right edges have to fit together, and its upper and lower ones; libraries call that *tileable* or *seamless*. It can be higher than wide.
- **A leaf**: a PNG of one leaf with its stalk down and nothing around it. The free space is cut off. It is used four times, twice mirrored.

The model keeps a copy, so you can send it to others as one file. The copy is at most 1024 pixels long and holds only the pixels: a photo from a phone also says where it was taken, and that is left out. The relief is guessed from what is light and dark. A model can hold 32 different pictures.

## Vine

Winds around its parent between First and Last, at the parent's radius plus its own plus *Lift*, so it lies on the bark even where the trunk bends or gets thinner. *Wander* moves it off its even winding with smooth noise. Vines carry twigs, leaves and fronds like branches do. They do not leave the parent yet or cross from tree to tree.

Presets: Climber, Lianas.

## Frond

A blade that follows its parent from Start to End, with a width along it. **Fold** lifts both halves, **Curl** rolls the edges, **Blades** crosses several. **Cuts** splits each side into leaflets with gaps between them, which makes a palm from the same blade as a banana leaf. At Low quality the cuts close.

Presets: Blade, Palm frond, Banana leaf.

## Leaf

**Outline** is one of seven shapes made for this program: oval, lance, drop, heart, oak, maple, needle. **Made of** chooses how much it costs: the full outline (10 to 20 triangles), four folded triangles, one card, two crossed cards, or one card that *faces* the viewer, with a picture of the outline. **Fold** and **Droop** bend it; **Face the sky** turns its upper side to the light.

**Texture** takes a photo instead of the outline: four different leaves of one kind, on a sheet that bends with fold and droop. That costs 2 to 12 triangles for a leaf, less than most outlines. *Tint* colours them. *Own* takes a picture of yours.

Presets: Leaves, Oak leaves, Ivy leaves, Broad leaves, Needle sprays, Needles, Maple leaves, Leaf cards, Petals, Fallen leaves.

## Blob

A ball, dome, cone or drop of nearly equal triangles, moved in and out by smooth noise (*Lumps*). A few of them make a stylized or low-poly crown. **Sink** sets how it sits: on its place, around it or hanging from it.

Presets: Leaf cloud, Cone tiers, Fruit.

## Canopy

One closed shape around a branch and all branches on it, for crowns in large plain faces. On a trunk it makes one crown, on boughs one for each. *Wraps* can leave out what grows on the branch, and *Start* keeps the lower trunk and the roots outside.

**Thickness** is how far it reaches from the wood; all its other sizes follow from that. **Plate** gathers it into a flat layer at the top of its twigs, with the wood showing below. **Taper** makes it pointed, **Flat underside** cuts it off below, and **Puffs** push rounded clumps out of it. **Face size** sets how coarse it is. It has two colours, above and below, and *Light by side* chooses between a change by height and one by the way a face points.

The shape is found on a grid of cells: every stretch of wood fills its surroundings, and one corner goes into each cell that the edge crosses. That method is known as surface nets. The skin has no holes at any quality.

Presets: Crown, Bough crowns, Leaf plates, Pointed crown. For flat faces, set the Tree to *faceted*.

## On the bark

Cap, Knot, Shell and Fin ask for the bark *as it is drawn* at the current quality, not for an ideal round trunk. So they lie on a trunk of five sides as well as on one of fifty, and move with it in the wind.

A hollow is a hole with walls. **Depth** says how far it goes in compared to its width, but never through the branch, and 0 keeps the bark closed. A sculpted trunk stays closed too where two hollows would meet, and close to the ground or the tip; there they are dents.

### Cap

Closes the end of a branch: a **Rim** of bark, then bare wood that is raised or hollow (*Middle*), tilted (*Slant*) and torn (*Splinters*). *Ends* chooses between branches that broke and all of them.

Presets: Torn end, Sawn end, Hollow end.

### Knot

A patch that swells out of the bark. *Burl* is a lump, *scar* a collar around old wood, *hollow* the same with a dark inside. With *Depth* a hollow is a real hole with walls; at 0 the bark stays closed and is only dark there. SpeedTree's decals are partly covered by this; there are no single pictures on bark yet.

Presets: Burls, Branch scars, Tree hollow.

### Shell

A second skin over a part of the bark. *Side* says where it starts (above for snow, north for moss), *Cover* how far it gets, and smooth noise of *Patch size* makes its edge uneven. The edge dips under the bark, so there is no gap and no seam.

Presets: Moss, Snow, Lichen.

### Fin

*Shelf* is a closed half disc that grows level, however the trunk leans. *Strip* is a piece of bark that comes off at one end and rolls up; it keeps the round shape of its trunk.

Presets: Shelf mushrooms, Peeling bark.

## Zone

A disc or ring on the ground or on a branch, flat, domed or like a bowl, that others grow on. It has no triangles. *Scatter* 0 places parts like the seeds of a sunflower, 1 entirely by chance. What leans away from a zone leans outwards, which makes rosettes and flowers.

Presets: Scatter area, Flower head.

## Reference

Repeats a generator, with everything on it, on another parent. A change to the original changes all of them; chance still makes each one different. It can never lead back to itself, and there is a limit for references to references.

## Mesh

Puts a model from an OBJ file on every place. The file becomes a part of the model, with its longest side as *Size* and its origin on the bark. At Medium and below it is made simpler. *Surface* is solid, or thin for petals and leaves. Up to 50,000 corners. Materials in the file are left out for now.

Preset: Own mesh.

## Age and seasons

The panel at the bottom of the viewport shows the plant at another time. Nothing in the hierarchy changes, so *Grown* and *As made* always bring back what you built.

- **Age** goes from 10 % to 150 % of a grown plant. Young ones are smaller and slimmer, with fewer limbs, no roots that stand out, and leaves that are large for their size. Old ones have thicker trunks and gaps.
- **Health** takes leaves away, lets them hang and turn brown, and greys the bark. At 0 a tree is dead wood; grass and flowers stay as straw.
- **Season** follows two or three settings that leaves, fronds, blobs and canopies have in their group *Seasons*. *Cycle* says how they live through the year: *leaf* falls in winter, *evergreen* stays, *blossom* is there in spring, *late* comes after the blossoms, *fruit* from summer on, *straw* dries. *Autumn* and *Summer* are their colours then; summer only matters for leaves that are not green as made.
- **Snow** lies on trunks and thick limbs, and whitens leaves.

The model keeps the time that is chosen, and exports have it too. While you work with a tool in the viewport, it shows the plant as it was made, as that is what the tool changes.

## Recipes

| Plant | Generators |
|---|---|
| Broad-leaved tree | Trunk → Boughs → Twigs → Twigs → Leaves |
| Conifer | Trunk → Whorls → Twigs → Needles |
| Tree for a game | the same, with the last Twigs set to cards *games*, as the Oak has it |
| Low-poly tree | Trunk → Fork → Leaf cloud, with the Tree set to *faceted* |
| Chunky tree | a thick Trunk → Fork, and Crown on the Trunk, with the Tree set to *faceted* |
| Voxel tree | any of these, with the Tree set to *blocks* |
| Stylized conifer | Trunk → Cone tiers, or Pointed crown |
| Palm | Trunk → Stalks (from First 0.96) → Palm frond |
| Grass | Stalks → Blade, on a ground of 0.2 m |
| Fern | Fiddlehead or Stalks → Frond with cuts |
| Ruin with ivy | Trunk with *Broken* → Climber → Twigs → Leaves |
| Old stump | Trunk with *Broken* → Hollow end, Moss, Shelf mushrooms |
| Leaves on the ground | Scatter area → Fallen leaves |
| Flower | Trunk → Flower head → Petals (*Tip*) and Fruit as seeds |

## Planned

| Generator | What for | Idea |
|---|---|---|
| **Attractor** | crowns that fill a shape or grow to the light | branches compete for points in space (Runions et al. 2007) |
| **Obstacle** | walls, wires, other trees | branches turn away from it or along it |
| **Surface zone** | roots over stones, plants on a wall | a zone on a mesh that is not the plant |

And for existing kinds: welded joints for Branch; hollows that cut the bark open; pictures on bark; vines that hang free and cross over; leaf outlines from a picture; growth and seasons for all.

## How this compares with SpeedTree

SpeedTree 10 lists 20 current generators and 5 legacy ones ([generator types](https://docs.unity.com/en-us/speedtree-modeler/10/generator-types)). This is where each stands here:

| SpeedTree | Astra Tree | State |
|---|---|---|
| **Main** | | |
| Tree | Tree | here |
| Branch | Branch; drawn and changed by hand too | here |
| Leaf mesh | Leaf, with seven outlines, or Mesh with your own | here |
| Batched leaf | not needed: leaves are always made in bulk | here |
| Frond | Frond | here |
| Vine | Vine; does not leave its parent yet | here |
| Card (always faces the camera) | Leaf made of a *facing* card, or a Branch as cards that face the viewer | here |
| Zone (a disc or mesh to grow on) | Zone; discs, rings and domes, no meshes yet | partly |
| Base (grows on objects of the scene) | Zone on the ground; no objects of a scene | partly |
| Reference (one generator used in several places) | Reference | here |
| **Decorators** | | |
| Cap | Cap | here |
| Knot, Decal | Knot; no single pictures on bark yet | partly |
| Fin | Fin | here |
| Shell | Shell | here |
| **Scans** | | |
| Mesh | Mesh, from OBJ files, placed like leaves; no branches along a scan | partly |
| Mesh detail | Mesh on a branch | partly |
| Mesh converter, Stitch, Target | | not planned |
| **Legacy** | | |
| Spine, Subdivision, Cage, Leaf, Proxy | replaced or removed there too | not needed |

[speedtree-reference.md](speedtree-reference.md) has the research.
