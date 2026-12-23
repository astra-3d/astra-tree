#ifndef ASTRA_WIND
#define ASTRA_WIND
// The wind of Astra Tree: sway, swing, flutter and phase of a corner, see docs/wind.md there.
float3 AstraBlown(float3 p, float4 wind, float3 direction, float strength, float4x4 model, float4x4 back, float time)
{
    // Plants do not move in step.
    float t = time + frac(sin(dot(model._m03_m23, float2(12.9898, 78.233))) * 43758.5453) * 60;
    float3 to = normalize(mul((float3x3)back, float3(direction.x, 0, direction.z)) + float3(1e-5, 0, 0));
    float3 side = float3(-to.z, 0, to.x);
    float gust = 0.6 + 0.25 * sin(t * 0.7) + 0.15 * sin(t * 1.9 + 1);
    float turn = wind.w * 6.2832;
    float3 whole = to * gust + side * 0.12 * sin(t * 1.1);
    float3 bough = to * (0.35 + 0.5 * sin(t * 1.7 + turn))
        + side * 0.4 * sin(t * 1.3 + turn * 2)
        + float3(0, 0.35 * sin(t * 2.3 + turn * 3), 0);
    float3 leaf = float3(
        sin(t * 7.1 + p.x * 9 + p.y * 5),
        sin(t * 8.3 + p.y * 7 + p.z * 11),
        sin(t * 6.7 + p.z * 8 + p.x * 6));
    return p + (whole * wind.x + bough * wind.y * gust + leaf * wind.z * gust) * strength;
}
// Turns a card that faces the viewer.
float3 AstraFaced(float3 p, float2 turn, float3 eye)
{
    if (all(turn == 0)) return p;
    float3 middle = p - float3(turn, 0);
    float3 to = eye - middle;
    float3 right = normalize(cross(float3(0, 1, 0), to) + float3(1e-5, 0, 0));
    float3 up = normalize(cross(to, right));
    return middle + right * turn.x + up * turn.y;
}
// What comes through a leaf from behind: yellowish if it is green, or in its own colour.
float3 AstraGlow(float3 color)
{
    float green = saturate((color.g - max(color.r, color.b)) / max(color.g, 0.001) * 4);
    return color * lerp(1, float3(1.15, 1.2, 0.5), green);
}
// Seen from its edge, a card is only streaks, so it fades there.
float AstraLimit(float3 world, float3 eye, float cutoff)
{
    float3 flat_normal = normalize(cross(ddx(world), ddy(world)) + 1e-12);
    return lerp(1.6, cutoff, smoothstep(0.02, 0.12, abs(dot(flat_normal, normalize(eye - world)))));
}
#endif
