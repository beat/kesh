<script lang="ts">
	import type { HTMLTableAttributes } from "svelte/elements";
	import { cn, type WithElementRef } from "$lib/utils.js";

	let {
		ref = $bindable(null),
		class: className,
		children,
		/**
		 * `false` : pas de cadre défilant, la page défile de côté. À poser quand une cellule ouvre
		 * une liste : un cadre qui défile en largeur coupe aussi en hauteur, et la cacherait.
		 */
		scroll = true,
		...restProps
	}: WithElementRef<HTMLTableAttributes> & { scroll?: boolean } = $props();
</script>

<div data-slot="table-container" class={cn("relative w-full", scroll && "overflow-x-auto")}>
	<table bind:this={ref} data-slot="table" class={cn("w-full caption-bottom text-sm", className)} {...restProps}>
		{@render children?.()}
	</table>
</div>
