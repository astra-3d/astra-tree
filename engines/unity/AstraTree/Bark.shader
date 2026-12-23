Shader "Astra Tree/Bark"
{
    Properties
    {
        _MainTex ("Colour", 2D) = "white" {}
        [Normal] _BumpMap ("Relief", 2D) = "bump" {}
        _Color ("Tint", Color) = (1, 1, 1, 1)
        _Roughness ("Roughness", Range(0, 1)) = 0.95
        [NoScaleOffset] _SurfaceMap ("Shade in red, roughness in green", 2D) = "white" {}
        _Wind ("Wind", Range(0, 1)) = 0.4
        _WindDirection ("Where it blows to", Vector) = (1, 0, 0.3, 0)
    }

    SubShader
    {
        PackageRequirements { "com.unity.render-pipelines.universal": "17.1" }
        Tags { "RenderPipeline" = "UniversalPipeline" "RenderType" = "Opaque" "Queue" = "Geometry" }
        Cull Back

        HLSLINCLUDE
        #pragma target 3.5
        #pragma multi_compile_instancing
        #pragma multi_compile_fragment _ LOD_FADE_CROSSFADE
        #include "Packages/com.unity.render-pipelines.universal/ShaderLibrary/Core.hlsl"
        #include "Packages/com.unity.render-pipelines.universal/ShaderLibrary/Lighting.hlsl"
        #include "AstraWind.hlsl"

        CBUFFER_START(UnityPerMaterial)
        float4 _MainTex_ST, _Color, _WindDirection;
        float _Roughness, _Wind;

        CBUFFER_END
        TEXTURE2D(_MainTex); SAMPLER(sampler_MainTex);
        TEXTURE2D(_BumpMap); SAMPLER(sampler_BumpMap);
        TEXTURE2D(_SurfaceMap); SAMPLER(sampler_SurfaceMap);

        struct In
        {
            float4 position : POSITION;
            float3 normal : NORMAL;
            float4 tangent : TANGENT;
            float4 color : COLOR;
            float2 uv : TEXCOORD0;
            float4 wind : TEXCOORD2;
            UNITY_VERTEX_INPUT_INSTANCE_ID
        };
        struct Out
        {
            float4 clip : SV_POSITION;
            float2 uv : TEXCOORD0;
            float3 world : TEXCOORD1;
            float3 normal : TEXCOORD2;
            float4 tangent : TEXCOORD3;
            float4 color : COLOR;
            float fog : TEXCOORD4;
            UNITY_VERTEX_INPUT_INSTANCE_ID
            UNITY_VERTEX_OUTPUT_STEREO
        };
        Out vert(In v)
        {
            Out o = (Out)0;
            UNITY_SETUP_INSTANCE_ID(v);
            UNITY_TRANSFER_INSTANCE_ID(v, o);
            UNITY_INITIALIZE_VERTEX_OUTPUT_STEREO(o);
            float3 p = v.position.xyz;
            p = AstraBlown(p, v.wind, _WindDirection.xyz, _Wind, GetObjectToWorldMatrix(), GetWorldToObjectMatrix(), _Time.y);
            o.world = TransformObjectToWorld(p);
            o.clip = TransformWorldToHClip(o.world);
            o.normal = TransformObjectToWorldNormal(v.normal);
            o.tangent = float4(TransformObjectToWorldDir(v.tangent.xyz), v.tangent.w * GetOddNegativeScale());
            o.uv = v.uv;
            o.color = v.color;
            o.fog = ComputeFogFactor(o.clip.z);
            return o;
        }
        // The picture of the relief is stored as it is, not packed as Unity does it.
        float3 Relief(Out i)
        {
            float3 bump = SAMPLE_TEXTURE2D(_BumpMap, sampler_BumpMap, i.uv).xyz * 2 - 1;
            bump = lerp(bump, float3(0, 0, 1), step(bump.z, -0.99));
            float3 n = normalize(i.normal);
            float3 t = i.tangent.xyz;
            return normalize(t * bump.x + cross(n, t) * i.tangent.w * bump.y + n * max(bump.z, 0.01));
        }
        void Cut(float2 uv)
        {
                }
        ENDHLSL

        Pass
        {
            Name "ForwardLit"
            Tags { "LightMode" = "UniversalForward" }

            HLSLPROGRAM
            #pragma vertex vert
            #pragma fragment frag
            #pragma multi_compile_fog
            #pragma multi_compile _ _MAIN_LIGHT_SHADOWS _MAIN_LIGHT_SHADOWS_CASCADE _MAIN_LIGHT_SHADOWS_SCREEN
            #pragma multi_compile _ _ADDITIONAL_LIGHTS_VERTEX _ADDITIONAL_LIGHTS
            #pragma multi_compile _ _CLUSTER_LIGHT_LOOP
            #pragma multi_compile_fragment _ _ADDITIONAL_LIGHT_SHADOWS
            #pragma multi_compile_fragment _ _SHADOWS_SOFT _SHADOWS_SOFT_LOW _SHADOWS_SOFT_MEDIUM _SHADOWS_SOFT_HIGH
            #pragma multi_compile_fragment _ _SCREEN_SPACE_OCCLUSION

            half4 frag(Out i) : SV_Target
            {
                UNITY_SETUP_INSTANCE_ID(i);
                UNITY_SETUP_STEREO_EYE_INDEX_POST_VERTEX(i);
                float4 picture = SAMPLE_TEXTURE2D(_MainTex, sampler_MainTex, i.uv);
    float alpha = 1;
    float2 surface = SAMPLE_TEXTURE2D(_SurfaceMap, sampler_SurfaceMap, i.uv).rg;

                float3 color = picture.rgb * i.color.rgb * _Color.rgb;
                float3 normal = Relief(i);
                InputData input = (InputData)0;
                input.positionWS = i.world;
                input.positionCS = i.clip;
                input.normalWS = normal;
                input.viewDirectionWS = GetWorldSpaceNormalizeViewDir(i.world);
                input.shadowCoord = TransformWorldToShadowCoord(i.world);
                input.fogCoord = i.fog;
                input.bakedGI = SampleSH(normal);
                input.normalizedScreenSpaceUV = GetNormalizedScreenSpaceUV(i.clip);
                input.shadowMask = half4(1, 1, 1, 1);
                SurfaceData s = (SurfaceData)0;
                s.albedo = color;
                s.smoothness = 1 - surface.g * _Roughness;
                s.occlusion = surface.r;
                s.alpha = alpha;
                s.normalTS = float3(0, 0, 1);
                half4 lit = UniversalFragmentPBR(input, s);
                lit.rgb = MixFog(lit.rgb, i.fog);
                return half4(lit.rgb, alpha);
            }
            ENDHLSL
        }
        Pass
        {
            Name "ShadowCaster"
            Tags { "LightMode" = "ShadowCaster" }
            ColorMask 0
            HLSLPROGRAM
            #pragma vertex shadow
            #pragma fragment frag
            #pragma multi_compile_vertex _ _CASTING_PUNCTUAL_LIGHT_SHADOW
            #include "Packages/com.unity.render-pipelines.universal/ShaderLibrary/Shadows.hlsl"
            float3 _LightDirection, _LightPosition;
            Out shadow(In v)
            {
                Out o = vert(v);
                #if _CASTING_PUNCTUAL_LIGHT_SHADOW
                float3 light = normalize(_LightPosition - o.world);
                #else
                float3 light = _LightDirection;
                #endif
                o.clip = ApplyShadowClamping(TransformWorldToHClip(ApplyShadowBias(o.world, o.normal, light)));
                return o;
            }
            half4 frag(Out i) : SV_Target { Cut(i.uv); return 0; }
            ENDHLSL
        }
        Pass
        {
            Name "DepthOnly"
            Tags { "LightMode" = "DepthOnly" }
            ColorMask R
            HLSLPROGRAM
            #pragma vertex vert
            #pragma fragment frag
            half4 frag(Out i) : SV_Target { Cut(i.uv); return i.clip.z; }
            ENDHLSL
        }
        Pass
        {
            Name "DepthNormals"
            Tags { "LightMode" = "DepthNormals" }
            HLSLPROGRAM
            #pragma vertex vert
            #pragma fragment frag
            half4 frag(Out i) : SV_Target { Cut(i.uv); return half4(Relief(i), 0); }
            ENDHLSL
        }
    }

    SubShader
    {
        Tags { "RenderType" = "Opaque" "Queue" = "Geometry" }
        Cull Back

        CGPROGRAM
        #pragma target 3.5
        #pragma surface surf Standard vertex:vert addshadow fullforwardshadows
        #include "UnityPBSLighting.cginc"
        #include "AstraWind.hlsl"
        sampler2D _MainTex, _BumpMap, _SurfaceMap;
        float4 _Color, _WindDirection;
        float _Roughness, _Wind;

        struct Input { float2 uv_MainTex; float4 color : COLOR; };
        float3 AstraNormal(sampler2D map, float2 uv)
        {
            float3 bump = tex2D(map, uv).xyz * 2 - 1;
            return bump.z < -0.99 ? float3(0, 0, 1) : normalize(bump);
        }
        void vert(inout appdata_full v)
        {
            float3 p = v.vertex.xyz;
            v.vertex.xyz = AstraBlown(p, v.texcoord2, _WindDirection.xyz, _Wind, unity_ObjectToWorld, unity_WorldToObject, _Time.y);
        }
        void surf(Input IN, inout SurfaceOutputStandard o)
        {
            float2 surface = tex2D(_SurfaceMap, IN.uv_MainTex).rg;
            o.Albedo = tex2D(_MainTex, IN.uv_MainTex).rgb * IN.color.rgb * _Color.rgb;
            o.Normal = AstraNormal(_BumpMap, IN.uv_MainTex);
            o.Smoothness = 1 - surface.g * _Roughness;
            o.Occlusion = surface.r;
        }
        ENDCG
    }
}
