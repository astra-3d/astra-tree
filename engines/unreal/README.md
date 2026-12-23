# Astra Tree for Unreal Engine

**Not tried yet.** This was written from Epic's documentation, without an Unreal Engine to run it in. If something fails, the plant itself is ordinary glTF, which Unreal Engine 5 imports on its own, without wind.

1. Switch on the plugin *Python Editor Script Plugin*.
2. Choose *Export for Unreal (untested)…* in Astra Tree. It writes `NAME.glb` and `NAME_import.py`.
3. In Unreal: *Tools > Execute Python Script*, and choose `NAME_import.py`.

It should make a static mesh with four levels, and materials with wind and light through leaves, in `/Game/AstraTree/NAME`.
