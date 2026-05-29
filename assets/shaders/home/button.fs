#version 330

in vec2 fragTexCoord;
in vec4 fragColor;

uniform float time;
uniform int buttonIndex;
uniform float darken;
uniform vec3 baseColor;
uniform vec2 ripplePos;
uniform float rippleAge;
uniform float aspectRatio;

out vec4 finalColor;

void main()
{
    vec2 uv = fragTexCoord;
    float offset = float(buttonIndex) * 0.7;
    float t = time * 0.8 + offset;

    vec3 color = baseColor + vec3(
        0.025 * sin(t + uv.x * 3.14),
        0.025 * sin(t * 1.15 + uv.x * 3.14 + 2.09),
        0.025 * sin(t * 0.9 + uv.x * 3.14 + 4.19)
    );

    // Water ripple effect - single expanding wave
    if (rippleAge >= 0.0 && rippleAge < 2.5)
    {
        vec2 delta = vec2((uv.x - ripplePos.x) * aspectRatio, uv.y - ripplePos.y);
        float dist = length(delta);

        float speed = 0.8;
        float radius = rippleAge * speed;
        float width = 0.08 + rippleAge * 0.06;

        // Single wave pulse (gaussian envelope, not repeating)
        float wave = exp(-pow((dist - radius) / width, 2.0));
        float leading = smoothstep(0.0, width * 0.5, dist - radius + width);

        float fade = exp(-rippleAge * 1.8);

        float intensity = wave * leading * fade;
        float slope = (dist - radius) / width;

        color -= intensity * 0.1 * smoothstep(-0.3, 0.5, slope);
        color += intensity * 0.04 * smoothstep(0.5, -0.3, slope);
    }

    color -= darken;

    finalColor = vec4(color, 1.0);
}
