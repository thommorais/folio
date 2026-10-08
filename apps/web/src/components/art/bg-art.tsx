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
uniform float cell;
uniform float radius;
out vec4 color;
void main() {
	vec2 local = mod(gl_FragCoord.xy, cell) - 0.5 * cell;
	float dots = 1.0 - smoothstep(radius - 0.5, radius + 0.5, length(local));
	float fromTop = resolution.y - gl_FragCoord.y;
	float fade = pow(1.0 - clamp(fromTop / (0.75 * resolution.y), 0.0, 1.0), 2.0);
	float alpha = (dots * fade);
	color = vec4(vec3(alpha * 0.25), alpha);
}`

const compile = (gl: WebGL2RenderingContext, type: number, source: string) => {
	const shader = gl.createShader(type)
	if (!shader) return null
	gl.shaderSource(shader, source)
	gl.compileShader(shader)
	return gl.getShaderParameter(shader, gl.COMPILE_STATUS) ? shader : null
}

const CELL = 24
const RADIUS = 1.25

const styles = tv({
	base: 'pointer-events-none fixed inset-0 z-0 h-dvh w-full',
})


type BgArtProps = ComponentProps<'canvas'>

const BgArt = ({ className, ...props }: BgArtProps) => {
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
		const cell = gl.getUniformLocation(program, 'cell')
		const radius = gl.getUniformLocation(program, 'radius')

		const draw = () => {
			const dpr = window.devicePixelRatio || 1
			const width = Math.max(1, Math.round(canvas.clientWidth * dpr))
			const height = Math.max(1, Math.round(canvas.clientHeight * dpr))
			if (canvas.width !== width || canvas.height !== height) {
				canvas.width = width
				canvas.height = height
			}
			gl.viewport(0, 0, width, height)
			gl.uniform2f(resolution, width, height)
			gl.uniform1f(cell, CELL * dpr)
			gl.uniform1f(radius, RADIUS * dpr)
			gl.clearColor(0, 0, 0, 0)
			gl.clear(gl.COLOR_BUFFER_BIT)
			gl.drawArrays(gl.TRIANGLES, 0, 3)
		}

		draw()
		const observer = new ResizeObserver(draw)
		observer.observe(canvas)

		return () => {
			observer.disconnect()
			gl.deleteProgram(program)
			gl.deleteShader(vs)
			gl.deleteShader(fs)
			gl.deleteBuffer(buffer)
		}
	}, [])

	return <canvas ref={ref} aria-hidden className={styles({class: className})} {...props} />
}


export { BgArt };
