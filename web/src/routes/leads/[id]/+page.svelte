<script lang="ts">
  import { page } from '$app/state';
  import CounsellorView from '#lib/components/CounsellorView.svelte';
</script>
<svelte:head><title>Lead details — PRAGYA</title></svelte:head>
<div class="page-head"><h1>Lead details</h1><p class="small-muted">Masked record, valid stage changes, follow-ups and simulated interaction history.</p></div>
<CounsellorView mode="detail" leadId={page.params.id} />
