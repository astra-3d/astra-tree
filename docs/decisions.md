# Decisions

| Date | Decision | Reason |
|---|---|---|
| 2026-12-22 | Six kinds of generators and a library of presets, instead of one generator for every kind of thing. | People look for "Palm frond", not for a generator with the right settings; the program stays small. |
| 2026-12-22 | A strict hierarchy: one parent, many children. Drawn with the node editor of Astra. | A plant is one. A free graph would allow connections that mean nothing. |
| 2026-12-22 | Core crates without a window or GPU. | Astra Engine and build machines need to grow plants too. |
| 2026-12-22 | Random numbers are a hash of part and setting. | An edit changes only what it is about. |
| 2026-12-22 | Own mathematics (`libm`, scalar glam) for equal bits on every system. | A model in version control must not give a team two different trees. It costs some speed, which was not measured. |
| 2026-12-22 | One skeleton for all qualities. | Levels of detail that grow differently jump when they change. |
| 2026-12-22 | Cards are a switch on a branch; the program draws the pictures, on the processor. | No trip through another file, and exports work on machines without a graphics card. |
| 2026-12-22 | Wind in the corners as metres, from length and thickness. | Works in every engine without a plugin and without painting. Rotation around pivots looks better in storms and is planned as an addition. |
| 2026-12-22 | Joints are hidden by normals at first, not welded. | Costs nothing and works at every quality. Welding needs a method that never makes holes. |
| 2026-12-22 | JSON for models, only with what differs. No scripts in them. | Can be read, compared and merged; a model from a stranger cannot do harm. |
| 2026-12-22 | glTF first, then OBJ. Levels are objects named `_LOD0` and so on. | glTF is open and every engine reads it. |
| 2026-12-22 | Never read code under the GPL, also that of the add-ons that people recommend. | The licence is MIT or Apache-2.0, for games that are sold too. |
| 2026-12-22 | The viewport's pictures of cards get smaller versions that are slightly fuller than the average. | Thin twigs vanish otherwise at a distance. Engines have settings for the same. |
| 2026-12-22 | The window's parts are copied from Astra Terrain. | A shared crate needs two users first to know its shape. Now there are two. |
| 2026-12-22 | Thirteen kinds now: Cap, Knot, Shell, Fin, Zone, Reference and Mesh joined the first six. | Each does something that no preset of the others could, and people who come from other tools look for them. |
| 2026-12-22 | What sits on bark asks for the triangles of the bark, not for the round shape behind them. | It would float over a low-poly trunk or vanish in it. |
| 2026-12-22 | References are worked out into a list of jobs before anything grows, with a limit of 4096. | A small file could otherwise ask for billions of parts. |
| 2026-12-22 | Meshes from files are kept inside the model. | A model stays one file that can be sent to others. The price is a larger file, so there is a limit for corners. |
| 2026-12-22 | Cards that face the viewer have two more numbers in every corner, and lie still without a shader for them. | Every engine shows them; those that know the numbers show them better. |
| 2026-12-22 | Moss, mushrooms and own meshes have a surface apart from bark. | They must not get the texture of the bark once there is one. |
| 2026-12-22 | The nodes came before materials. | What sits on bark decides which materials are needed. |
| 2026-12-22 | Textures come from ambientCG, bundled and made smaller. | They are in the public domain (CC0), so they may be in this repository and in games. Loading them from the network would need consent, a cache and an answer for when it fails. The price is 11 MB. |
| 2026-12-22 | Pictures are divided by their mean colour. | One bark serves many trees, and a plant can have the colour of the photo or any other. |
| 2026-12-22 | Leaves from photos are sheets of 2 to 12 triangles with holes, not cut outlines. | Cheap, and it works for sprays of needles too. Cutting an outline saves drawing empty pixels and may come later. |
| 2026-12-22 | Bare wood is a section of its own. | It must not get the texture of the bark around it. |
| 2026-12-22 | Thin triangles face the way of their normals, one by one. | glTF turns normals around on the back, so leaves that were wound the other way came out dark in other programs. |
| 2026-12-22 | Pictures of cards are drawn four at a time. | They do not depend on each other, so the result is the same. More at once would need too much memory. |
| 2026-12-22 | Pictures of people are kept inside the model, as a small PNG with only the pixels. | A model stays one file. Photos can say where they were taken, which must not travel along unseen. |
| 2026-12-22 | One picture is enough: relief is guessed from brightness. | Most people have a photo, not a set of maps. It is wrong for dark spots, which look like holes. |
| 2026-12-22 | Canopy is a kind of its own and not a form of Blob. | A blob knows one place; a canopy needs the whole branch with its twigs, and is one skin instead of balls that cut into each other. |
| 2026-12-22 | Canopies are closed surfaces, seen from outside only. | Turning their triangles one by one, as for leaves, would make holes, and the back is never seen. |
| 2026-12-22 | Cubes are a style of the whole plant and not a generator. | Trunk and leaves have to become cubes together, and so every plant can be one without being built anew. |
| 2026-12-22 | Edges and grain of cubes are a picture with normals, drawn by our own script. | Real bevels would need many times the triangles. |
| 2026-12-22 | Faces of cubes are joined, but for Cinematic, where they look alike and move alike. The picture brings the tones of single cubes. | A tree for a game should have 10,000 to 20,000 triangles; one face for each side of a cube took 90,000. |
| 2026-12-23 | Cards fold along their branch, and always show the side of it that gets light. | Flat ones are thin lines from the side, and half of them were lit from behind. |
| 2026-12-23 | The Oak is one model for games and films: cards from High down, every leaf at Cinematic. | A studio needs both of the same tree, and 20,000 to 40,000 triangles is what one near the camera may cost. |
| 2026-12-23 | Moss grows in patches that thin out towards its ends; snow stays even. | Moss that followed the side of a trunk alone was a board with straight edges. |
| 2026-12-23 | Layers of bark are mixed here and baked into plain textures on export. Engines add only light, wind, wetness and snow. | Only this program knows where roots, forks and shaded sides are, and a plain texture works in every engine. |
| 2026-12-23 | Trunks can be sculpted: the distance of the bark from the middle is one function of angle and height, with roots and knots in it, and all layers are mixed into one picture of 2048 pixels. | Tubes stuck into each other and moss as a sheet of its own never looked like one tree. A picture for each trunk works in every engine. |
| 2026-12-23 | The picture of a sculpted trunk is laid from up to 900 flat pieces of scanned bark. All layers have a height in metres; the highest one is seen, and normals, shade and roughness come from the result. | One picture bent around roots was smeared, and layers faded over each other looked painted on. Scans of Poly Haven (CC0) have measured heights; those of Megascans must not be passed on in an open project. |
| 2026-12-23 | Exported bark has a third picture with light, roughness and metal, as glTF wants it. | Without it all bark shines alike. |
| 2026-12-23 | Branches with a sculpted body share one layered picture for each generator, half as large as that of a trunk. | A picture for each of hundreds of branches is too much, and a plain texture on them did not look like the trunk. |
| 2026-12-23 | The columns of a trunk's picture follow the length of the bark at each height, but for Low. | Equal angles gave roots so few pixels that they were smeared. The few triangles of Low folded over each other when rows turn. |
| 2026-12-23 | Leaves turn halfway towards the camera that takes the picture of a card. | Seen from their edge they were streaks in it. |
| 2026-12-23 | Blossoms are drawn by a script. | There was no CC0 scan of cherry blossoms with a clean outline. |
| 2026-12-23 | Blossoms are small crossed cards, half a metre long, and clusters are crossed petals. At Low, cards never cross. | One card of a metre smeared into streaks from the side, and flat clusters looked like paper. From afar one card is enough. |
| 2026-12-23 | Blossoms are modelled in 3D and rendered with Blender, in place of the drawn ones. Textures of leaves can have any size. | Drawn petals looked fake from close up: flat, blurred and without shade on each other. No CC0 scan was found. |
| 2026-12-23 | Light of the sky passes through leaves that are not green. | Petals in the shade were grey. |
| 2026-12-23 | Limbs can be drawn: a path with a thickness, in the file. The skeleton of Sakura is. | Chance never gave the few limbs that make a certain tree what it is, however many seeds were tried. |
| 2026-12-23 | Sakura shows every group of blossoms where it grows at High, and twigs become cards only from Medium on. Groups have two to five large flowers. | Pictures of whole twigs looked like paddles from the side, and round groups of twenty flowers had one outline. |
| 2026-12-23 | The sun of the viewport stands in front, and its sky is less blue. | Trunks were in their own shade, and pale petals looked lilac. |
| 2026-12-23 | A material is worked out node by node for every pixel, and all scans in it lie in the same pieces. | Heights of all layers are known at every place, so one can lie in the cracks of another. Without a material, bark is painted as before. |
| 2026-12-23 | A node makes short lines across the bark. | Cherries and birches are known by them, and scans are too small to show how they gather. |
| 2026-12-23 | Materials open on a page in the dock of the hierarchy, and the library and the details follow it. | One place for cards, one for what can be added, one for settings, whatever is edited. |
| 2026-12-23 | Nodes that lead nowhere, places of cards and names are left out of what is sent to be grown. | Moving a card or adding a node does not make anyone wait for the tree. |
| 2026-12-23 | Leaves wear the same materials as bark. Their texture keeps the outline and the relief, and sizes count a tenth. | One system to learn, and every node works on both. An outline made of nodes would change the triangles. |
| 2026-12-23 | The last eight painted pictures of leaves are kept. | Leaves do not change when a branch does, so nobody waits for them again. |
| 2026-12-23 | Nodes are painted for their pictures on a thread of their own, on a flat piece of bark or one leaf. | The tree does not wait for them. A made-up piece with a foot, an upper side and hollows shows every mask, which a trunk seen from one side does not. |
| 2026-12-23 | Pictures of single leaves show the typical tint, evenly spread if there are several, and not that of the leaf that was picked. | All blossoms at High had the luck of one flower, and so another pink than at Medium and Low. |
| 2026-12-23 | The first stroke takes over all limbs of the generator that grew by chance, as if they had been drawn. | Nobody has to begin from nothing, and a tree does not lose its crown to the first new limb. |
| 2026-12-23 | A drawn limb keeps the number by which chance knows it. | Its twigs stay the same when it is taken over, and when others are removed. |
| 2026-12-23 | Dragging a point bends the limb around it, a quarter of its length to each side; Alt moves the point alone. | A single point left kinks that no wood has, and when all that is beyond it went along, a limb could be moved but not bent. |
| 2026-12-23 | A limb drawn on a trunk joins the generator of boughs on it. | The trunk is what is selected at first, and limbs that belonged to it stayed bare where the boughs were drawn. |
| 2026-12-23 | Tools for limbs stand in a panel at the left, each with a key, as in programs for pictures. They change all that is chosen at once. | One mode for everything could move only one point, and hid what it can do. |
| 2026-12-23 | Many limbs turn and stretch around their own bases, not around a common middle. | They would be torn off the wood otherwise. |
| 2026-12-23 | Dabs of the brush are kept as places on the nearest limb, not as a list of parts. | They move with the limb, stay when settings change, and a file does not grow with the number of leaves. |
| 2026-12-23 | Parts that a brush adds have numbers of their own, and no other part changes. | A stroke at one place leaves the rest of the plant as it was. |
| 2026-12-23 | A drawn limb has a roll. Limbs that are taken over keep that of the grown one. | Its twigs can be turned to another side, and no longer jump there with the first change. |
| 2026-12-23 | B is the brush and P draws. | As in programs for pictures. |
| 2026-12-23 | The brush also changes colour, size and direction, with dabs of the same kind. | One tool to learn, and one list in the file. |
| 2026-12-23 | Coloured leaves on cards use a picture without a colour, and get theirs from the corners. | Corners can only darken a picture, so pink blossoms could not become yellow. A picture for each colour would take room from the others. |
| 2026-12-23 | Stamps are ordinary knots, fins and branches with a fixed place, in generators of their own. | They have all settings, wind, levels and export already, and changing them does not touch those that grow by chance. |
| 2026-12-23 | Burls on sculpted trunks are covered with bark. The knots of the oak are scars now. | A burl looked like a hole. |
| 2026-12-23 | Wood within knots on limbs wears the bark of the limb, darkened. | A plain colour looked like a button that was glued on. |
| 2026-12-23 | Exported plants carry a mark (`astra_tree` in the extras of their nodes), and the Godot plugin sets up only what has it. | Nothing has to be chosen by hand, and other scenes are left alone. |
| 2026-12-23 | The Godot plugin switches off Godot's own simplification for plants. | Plants have levels of their own, and thin sheets are what such methods handle worst. Not compared. |
| 2026-12-23 | An export for an engine goes into one of its projects and brings shaders and importers along. Files there that somebody changed are kept. | Nothing has to be installed or set. Work of people is never overwritten. |
| 2026-12-23 | Unity gets glTF with an ending of its own, `.astraplant`, and an importer for it. | Unity reads no glTF without a package, and one that somebody has already must not take our plants. |
| 2026-12-23 | Engines are named, without their logos. | Unity forbids its logo for promoting products of others, and Epic asks for a signed licence first. |
| 2026-12-23 | Growing counts what the brush adds to a branch and takes from it, and cards have four steps of leaves: bare, sparse, as grown, dense. | Twigs that were brushed bare had a picture with leaves again at Medium and below. |
| 2026-12-23 | Hollows are holes with walls. A sculpted trunk leaves out cells of its grid and is joined to the walls without a gap; other branches, and moss on them, are cut under the collar of the hollow. **Depth** 0 keeps the bark closed as before. | A dark dent looked painted from the side. The walls wear the part of the trunk's picture that the hole takes away, so they cost no picture of their own. |
| 2026-12-23 | Thick branches get a collar, a strip that runs from the bark of the parent up to that of the branch in a curve. **Blend** says how wide it is. | Branches looked like pipes stuck into the trunk. Melting both into one mesh would need new pictures and many triangles; the strip costs a few dozen for each limb, so Oak stays under 40,000. |
| 2026-12-23 | The needles of Pine are fewer, longer and thicker than real ones, and empty places in their picture have the colours next to them. | True needles are thinner than a pixel from a few metres on, so shoots closed into leaves, with a pale rim from the mean colour around them. |
| 2026-12-23 | The bark of Pine is one material: grey furrows blended into orange flakes by the distance to the foot. | Limbs have no foot, so they are orange like the trunk where they grow, without a material of their own. |
| 2026-12-23 | Trunks that are more than two and a half times as high as they are around get a picture four times as high as wide, with as many pixels as the square one. | On Pine a pixel was five times as high as wide, so its bark was blurred next to that of its limbs. |
| 2026-12-23 | Scans have **Evenness**, which takes their own colours out and leaves light and dark. | A tint multiplies them, so orange flakes of a scan became glaring red under an orange one. On Pine, grey now lies on the highest flakes instead of in patches by chance. |
| 2026-12-23 | Collars wear the bark of the parent, and what its picture has under the branch. Thinner branches have one as well. | With the bark of the branch, cracks of the trunk ended at a line around it. As in nature, the trunk now grows over the foot of its branches. |
| 2026-12-23 | The viewport follows the view into the height of painted bark (parallax occlusion mapping), with shadows of the sun. Not at Cinematic, where trunks have that relief in the mesh. | Flakes stand out and hide each other without a triangle more. The height was in the pictures already. Exports do not have it yet. |
| 2026-12-23 | Collars end where the bark in their picture is low, in the viewport. How far they have ended travels as a negative flutter, which files get as 0. | A straight edge across a branch looks like a sleeve that was pushed on it. |
| 2026-12-23 | Roots of sculpted trunks come down in a curve, are round at their end, and go on under the ground. Trunks swell under thick branches. | Roots that ran out level were flat tongues with a cut end, with their bark stretched along them. |
| 2026-12-23 | A drawn limb that begins at the edge of its parent is moved inside. The fingerprints of Pine and Sakura changed with it. | Its open end stood beside the trunk, and no collar could hide that. |
| 2026-12-23 | Trunks take what is finer than their picture from the scan of their bark, in the viewport. | One picture for a whole trunk has pixels of about two millimetres, a blur next to the bark of branches. Four times as many pixels would cost far more memory. |
| 2026-12-23 | Collars wear the bark of the branch again if the parent has the same, and end on the parent. | The picture of the trunk was squeezed and stretched on the branch. That of the branch goes on as it is, and is finer. |
| 2026-12-23 | Age, health, season and snow belong to the model as its life. `Model::lived` turns the rules into those of that time before anything grows; the rules themselves stay as people made them. | One place does it for the viewport and for every export, and a sapling can be turned back into the grown tree. |
| 2026-12-23 | Leaves say how they live through the year with **Cycle**, and what colour they have in **Autumn** and **Summer**. "As made" shows them all as they are set. | A maple that was made red still has to turn green, a cherry has blossoms before leaves, and a fir keeps its needles. |
| 2026-12-23 | While there is a tool in the hand, the viewport shows the plant as it was made. | Limbs that are drawn have their places on the grown plant. On a sapling the pointer would miss them. |
| 2026-12-23 | The library shows whole plants as pictures, which `--portraits` and `tools/prepare_portraits.py` make once. They are JPEGs in the program, 392 KB for 49 plants. | Growing them all at every start would take seconds. A test finds examples without a picture. |
| 2026-12-23 | Birch, Spruce, Shrub and Game maple were made anew, so their fingerprints changed. | Birch and Spruce had 400,000 and 840,000 triangles at High, and all were too sparse to stand beside the new ones. |
| 2026-12-23 | What grows on a zone swings with it, also on very small ones. | Petals stood still while the twig under them moved by up to two centimetres. |
| 2026-12-23 | Examples have budgets at High that a test checks: trees 10,000 to 22,000 triangles, Oak, Sakura and Pine up to 40,000, bushes about 2,000, grasses a few hundred. Bushes, grasses, ferns and most twigs are cards from High down; every leaf and blade is there at Cinematic. The fingerprints of 26 examples changed with it. | Bushes had 35,000 triangles and grasses up to 37,000, which no game would place by the hundred. |
| 2026-12-23 | Medium has the pictures and the shape of the cards of High, and Low the same pictures. Files hold them once for all levels. | Medium halved every picture and drew other shapes, so leaves got blurred and bushes changed at one step. Fewer triangles are hardly seen, fewer pixels are. |
| 2026-12-23 | Pictures of cards lie in rows, as wide as what they show. | In squares, a stalk of lavender was as wide as high, so its flowers became a smear. |
| 2026-12-23 | Cards bend along their branch where it bends much, and are as long as the straight way to its tip. | Fronds of a fern stood out like boards, and bent whips stuck out of the willow. |
| 2026-12-23 | Cards that grow from the ground are lit mostly like the ground. | Crossed cards of one tuft were light and dark by turns. |
| 2026-12-23 | Broken branches end in splinters around a hollow middle, in a mix of fresh wood and their bark. Nothing grows from the last tenth of them. | A flat disc looked like a cut pipe, and limbs grew out of it. |
| 2026-12-23 | Smaller copies of pictures in the viewport are as full as the large one, by the share of pixels that are seen. | A fixed factor closed needles into leaves and still lost thin stalks. |
| 2026-12-23 | Dead trees keep their twigs as wood, with few of the smallest. | They cost up to 50,000 triangles, and as pictures bare twigs looked like ribbons. |
| 2026-12-23 | There are no fruit trees among the examples: the apple tree is gone, and the olive bears no olives. | Fruit without a material of its own looks like plastic, and good fruit is a field of its own. |
