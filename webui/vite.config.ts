// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

export default defineConfig({ base: "./", plugins: [react(), tailwindcss()] });
