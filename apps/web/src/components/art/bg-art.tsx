import { ComponentProps, useEffect, useRef } from 'react';
import { tv } from 'tailwind-variants/lite';

const vertex = `#version 300 es
in vec2 position;
void main() {
	gl_Position = vec4(position, 0.0, 1.0);
}`

const fragment = `#version 300 es
precision highp float;
uniform vec2 resolution;
uniform int circles;
uniform float noise;
uniform float time;
uniform float seed;
out vec4 color;

float hash(float n) {
	return fract(sin(n * 127.1 + seed * 311.7) * 43758.5453);
}

void main() {
	vec2 p = (gl_FragCoord.xy - 0.5 * resolution) / (0.5 * min(resolution.x, resolution.y));
	float keep = 1.0;
	for (int i = 0; i < 256; i++) {
		if (i >= circles) break;
		float id = float(i) + 1.0;
		vec2 drift = 0.5 + 0.5 * sin(time * (vec2(hash(id * 1.3), hash(id * 2.1)) + 0.2) * 0.5 + 6.2831853 * vec2(hash(id * 3.7), hash(id * 4.9)));
		vec2 offset = (drift - 0.5) * 0.4 * noise;
		vec2 q = p - offset;
		float direction = hash(id * 7.7) > 0.5 ? 1.0 : -1.0;
		float speed = direction * mix(0.1, 0.7, hash(id * 9.1));
		float theta = atan(q.y, q.x) - speed * time;
		float wobble = 0.0;
		for (int k = 2; k <= 9; k++) {
			float fk = float(k);
			float phase = 6.2831853 * hash(id * 3.1 + fk) + time * (hash(id * 4.3 + fk * 1.9) - 0.5) * 2.4;
			float swell = 0.6 + 0.4 * sin(time * (hash(id * 6.7 + fk * 2.3) + 0.2) * 1.2 + 6.2831853 * hash(id * 8.9 + fk));
			wobble += swell * sin(fk * theta + phase) / pow(fk, 0.7);
		}
		float base = mix(0.42, 0.72, hash(id * 5.3));
		float f = length(q) - base * (1.0 + noise * 0.35 * wobble);
		float line = 1.0 - smoothstep(0.0, 1.0, abs(f) / max(fwidth(f), 1e-6));
		keep *= 1.0 - line * 0.3;
	}
	float alpha = (1.0 - keep) * smoothstep(0.0, 0.75 * resolution.y, gl_FragCoord.y * 0.5);
	color = vec4(vec3(alpha), alpha);
}`

const compile = (gl: WebGL2RenderingContext, type: number, source: string) => {
	const shader = gl.createShader(type)
	if (!shader) return null
	gl.shaderSource(shader, source)
	gl.compileShader(shader)
	return gl.getShaderParameter(shader, gl.COMPILE_STATUS) ? shader : null
}

const styles = tv({
	base: 'pointer-events-none fixed top-0 right-0 z-0 aspect-square h-[75dvh]',
})


type BgArtProps = ComponentProps<'canvas'> & {
	readonly circles?: number
	readonly noise?: number
	readonly seed?: number
}

const BgArt = ({ circles = 83, noise = 0.205, seed = 1, className, ...props }: BgArtProps) => {
	const ref = useRef<HTMLCanvasElement>(null)

	useEffect(() => {
		const canvas = ref.current
		const gl = canvas?.getContext('webgl2', { premultipliedAlpha: true, alpha: true })
		if (!canvas || !gl) return

		const vs = compile(gl, gl.VERTEX_SHADER, vertex)
		const fs = compile(gl, gl.FRAGMENT_SHADER, fragment)
		const program = gl.createProgram()
		if (!vs || !fs || !program) return

		gl.attachShader(program, vs)
		gl.attachShader(program, fs)
		gl.linkProgram(program)
		if (!gl.getProgramParameter(program, gl.LINK_STATUS)) return
		gl.useProgram(program)

		const buffer = gl.createBuffer()
		gl.bindBuffer(gl.ARRAY_BUFFER, buffer)
		gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW)
		const position = gl.getAttribLocation(program, 'position')
		gl.enableVertexAttribArray(position)
		gl.vertexAttribPointer(position, 2, gl.FLOAT, false, 0, 0)

		const resolution = gl.getUniformLocation(program, 'resolution')
		const circlesLocation = gl.getUniformLocation(program, 'circles')
		const noiseLocation = gl.getUniformLocation(program, 'noise')
		const seedLocation = gl.getUniformLocation(program, 'seed')
		const timeLocation = gl.getUniformLocation(program, 'time')
		const still = window.matchMedia('(prefers-reduced-motion: reduce)').matches

		const draw = (now = 0) => {
			const dpr = window.devicePixelRatio || 1
			const width = Math.max(1, Math.round(canvas.clientWidth * dpr))
			const height = Math.max(1, Math.round(canvas.clientHeight * dpr))
			if (canvas.width !== width || canvas.height !== height) {
				canvas.width = width
				canvas.height = height
			}
			gl.viewport(0, 0, width, height)
			gl.uniform2f(resolution, width, height)
			gl.uniform1i(circlesLocation, Math.min(256, Math.max(0, Math.round(circles))))
			gl.uniform1f(noiseLocation, noise)
			gl.uniform1f(seedLocation, seed)
			gl.uniform1f(timeLocation, now / 1000)
			gl.clearColor(0, 0, 0, 0)
			gl.clear(gl.COLOR_BUFFER_BIT)
			gl.drawArrays(gl.TRIANGLES, 0, 3)
		}

		let frame = 0
		const tick = (now: number) => {
			draw(now)
			frame = requestAnimationFrame(tick)
		}

		draw()
		if (!still) frame = requestAnimationFrame(tick)
		const observer = new ResizeObserver(() => draw(performance.now()))
		observer.observe(canvas)

		return () => {
			cancelAnimationFrame(frame)
			observer.disconnect()
			gl.deleteProgram(program)
			gl.deleteShader(vs)
			gl.deleteShader(fs)
			gl.deleteBuffer(buffer)
		}
	}, [circles, noise, seed])

	return <canvas ref={ref} aria-hidden className={styles({class: className})} {...props} />
}


export { BgArt };
