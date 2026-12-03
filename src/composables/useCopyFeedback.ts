import { ref } from 'vue';

// Copy text to the clipboard. `copiedKey` holds the key of what was just copied, for a short "Copied" label.
export function useCopyFeedback() {
  const copiedKey = ref<string | number | null>(null);
  let timer: ReturnType<typeof setTimeout> | undefined;

  const copy = async (text: string, key: string | number = text) => {
    try {
      await navigator.clipboard.writeText(text);
      copiedKey.value = key;
      clearTimeout(timer);
      timer = setTimeout(() => { copiedKey.value = null; }, 1500);
    } catch (error) {
      console.error('Copy error:', error);
    }
  };

  return { copiedKey, copy };
}
