import js from "@eslint/js";
import tseslint from "typescript-eslint";

export default tseslint.config(
  js.configs.recommended,
  ...tseslint.configs.recommended,
  {
    files: ["**/*.{ts,tsx}"],
    rules: {
      // Keep functions small and readable.
      complexity: ["error", 10],
    },
  },
  {
    ignores: ["dist/**", "node_modules/**"],
  },
);
