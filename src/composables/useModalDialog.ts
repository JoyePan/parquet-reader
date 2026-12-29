import { ref, watchEffect } from "vue";

// Native dialogs keep keyboard focus inside the topmost modal and restore it on close.
export function useModalDialog(isVisible: () => boolean) {
  const dialog = ref<HTMLDialogElement>();

  watchEffect(
    () => {
      const element = dialog.value;
      const visible = isVisible();
      if (!element || element.open === visible) return;

      if (visible) element.showModal();
      else element.close();
    },
    { flush: "post" }
  );

  return dialog;
}
