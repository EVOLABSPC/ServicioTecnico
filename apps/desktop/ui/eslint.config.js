import js from '@eslint/js';
import globals from 'globals';
import reactHooks from 'eslint-plugin-react-hooks';
import tseslint from 'typescript-eslint';

export default tseslint.config(
  {
    // Los tipos de `types-generated/` los produce ts-rs desde `evo-core`: no se
    // editan a mano, así que no se lintan (su deriva la verifica `xtask gen-types`).
    ignores: ['dist/**', 'node_modules/**', 'coverage/**', 'src/types-generated/**'],
  },
  js.configs.recommended,
  {
    files: ['**/*.{ts,tsx}'],
    extends: [tseslint.configs.strictTypeChecked, tseslint.configs.stylisticTypeChecked],
    languageOptions: {
      globals: { ...globals.browser },
      parserOptions: {
        projectService: {
          // El fichero de configuración de ESLint no forma parte del proyecto TS.
          allowDefaultProject: ['eslint.config.js'],
        },
        tsconfigRootDir: import.meta.dirname,
      },
    },
    plugins: {
      'react-hooks': reactHooks,
    },
    rules: {
      ...reactHooks.configs.recommended.rules,
      // Los tipos generados y los DTOs usan nombres tal cual vienen del backend.
      '@typescript-eslint/naming-convention': 'off',
      // Preferimos errores explícitos a no-ops accidentales.
      'no-console': ['error', { allow: ['warn', 'error'] }],
      eqeqeq: ['error', 'always'],
    },
  },
  {
    files: ['**/*.test.{ts,tsx}', 'src/tests/**/*.ts'],
    rules: {
      // En pruebas sí se permite asumir tipos no nulos al comprobar el DOM.
      '@typescript-eslint/no-non-null-assertion': 'off',
      '@typescript-eslint/no-unsafe-assignment': 'off',
      '@typescript-eslint/no-unsafe-member-access': 'off',
    },
  },
  {
    files: ['eslint.config.js'],
    languageOptions: {
      globals: { ...globals.node },
    },
  },
);
