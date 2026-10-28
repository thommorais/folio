const Logo = ({ className }: { readonly className?: string }) => (
	<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 120 120' fill='currentColor' aria-hidden className={className}>
		<path
			fillRule='evenodd'
			clipRule='evenodd'
			d='M26.875 76.094C45 89.688 54.531 106.563 56.875 120h6.563c1.093-6.719 4.062-14.062 9.062-22.031 10-15.781 30.156-31.25 47.5-34.844v-6.562C111.406 54.687 102.969 50.78 94.844 45 78.28 33.281 66.094 15.781 63.438 0h-6.563c-1.562 8.281-5.156 16.25-10.781 24.375C35 40.469 17.656 52.344 0 56.563v6.562C8.906 65 17.969 69.375 26.875 76.094'
		/>
	</svg>
)

export { Logo }
