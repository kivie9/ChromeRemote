import { useCallback, useMemo } from "react";
import { STORAGE_KEYS } from "../constants/defaults";
import {
  BUILTIN_PROMPT_TEMPLATES,
  isPromptTemplateArray,
  type PromptTemplate,
} from "../constants/promptTemplates";
import { usePersistedJsonState } from "./usePersistedState";

export interface PromptTemplatesController {
  customTemplates: PromptTemplate[];
  allTemplates: PromptTemplate[];
  addTemplate: (name: string, prompt: string) => PromptTemplate;
  updateTemplate: (id: string, name: string, prompt: string) => void;
  deleteTemplate: (id: string) => void;
}

export function usePromptTemplates(): PromptTemplatesController {
  const [customTemplates, setCustomTemplates] = usePersistedJsonState<PromptTemplate[]>(
    STORAGE_KEYS.RULE_PROMPT_TEMPLATES,
    [],
    isPromptTemplateArray
  );

  const allTemplates = useMemo(
    () => [...customTemplates, ...BUILTIN_PROMPT_TEMPLATES],
    [customTemplates]
  );

  const addTemplate = useCallback(
    (name: string, prompt: string): PromptTemplate => {
      const created: PromptTemplate = {
        id: `custom_${Date.now()}_${Math.random().toString(36).slice(2, 6)}`,
        name: name.trim(),
        prompt: prompt.trim(),
        builtin: false,
      };
      setCustomTemplates((prev) => [created, ...prev]);
      return created;
    },
    [setCustomTemplates]
  );

  const updateTemplate = useCallback(
    (id: string, name: string, prompt: string) => {
      const trimmedName = name.trim();
      const trimmedPrompt = prompt.trim();
      setCustomTemplates((prev) =>
        prev.map((t) =>
          t.id === id ? { ...t, name: trimmedName, prompt: trimmedPrompt } : t
        )
      );
    },
    [setCustomTemplates]
  );

  const deleteTemplate = useCallback(
    (id: string) => {
      setCustomTemplates((prev) => prev.filter((t) => t.id !== id));
    },
    [setCustomTemplates]
  );

  return {
    customTemplates,
    allTemplates,
    addTemplate,
    updateTemplate,
    deleteTemplate,
  };
}
