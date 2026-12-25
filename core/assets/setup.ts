// Loaded only into the short-lived Pi process behind Lala's Setup and model picker. It reads and changes Pi with
// Pi's own code, so a change made here is a change in Pi: the same files, the same locks, the same rules.
// Lala sends `/lala {"do": ...}` and gets the answer back as a status.
import * as api from "@earendil-works/pi-coding-agent";
import { existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { basename, dirname, join, relative } from "node:path";

const P: any = api;
const BUILT_IN = ["llama.cpp", "codemode", "tool-search", "mcp"];
const KINDS = { extensions: "Extension", skills: "Skill", prompts: "PromptTemplate", themes: "Theme" } as Record<string, string>;
const LEVELS = ["off", "minimal", "low", "medium", "high", "xhigh", "max"];

const read = (f: string) => { try { return JSON.parse(readFileSync(f, "utf8")); } catch { return undefined; } };
const save = (f: string, v: unknown) => {
  mkdirSync(dirname(f), { recursive: true });
  writeFileSync(f + ".saving", JSON.stringify(v, null, 2) + "\n", { mode: 0o600 });
  renameSync(f + ".saving", f);
};
/// A file that is there but broken must never be replaced by an empty one.
const edit = (f: string, change: (v: any) => void) => {
  const v = existsSync(f) ? read(f) : {};
  if (!v || typeof v !== "object") throw new Error(`${f} has a mistake in it. Fix it by hand first.`);
  change(v);
  save(f, v);
};

export default function (pi: any) {
  const dir: string = P.getAgentDir();

  const settings = async (cwd: string) => {
    if (!P.SettingsManager || !P.DefaultPackageManager || !P.ModelRuntime) throw new Error("This Pi is too old for Setup. Update it by running: pi update pi");
    const trusted = new P.ProjectTrustStore(dir).get(cwd) === true;
    const sm = P.SettingsManager.create(cwd, dir, { projectTrusted: trusted });
    return { sm, trusted, pm: new P.DefaultPackageManager({ cwd, agentDir: dir, settingsManager: sm, commandOutput: "capture", builtinExtensions: BUILT_IN }) };
  };

  const levels = (m: any) => (!m.reasoning ? ["off"] : LEVELS.filter((l) => { const v = m.thinkingLevelMap?.[l]; return v !== null && (v !== undefined || (l !== "xhigh" && l !== "max")); }));

  const resources = async (pm: any) => {
    const all = await pm.resolve(async () => "skip"), out: any[] = [];
    for (const kind of ["extensions", "skills", "prompts"]) {
      for (const r of all[kind]) {
        const own = r.path.replace(/[\\/]SKILL\.md$/i, ""), base = basename(own).replace(/\.(md|ts|js|mjs)$/, "");
        let name = /^index$/.test(base) ? basename(dirname(own)) : base, about = "";
        if (kind !== "extensions") {
          try {
            const { frontmatter: f } = P.parseFrontmatter(readFileSync(r.path, "utf8"));
            if (kind === "skills") name = f?.name ?? name;
            about = String(f?.description ?? "").replace(/\s+/g, " ").slice(0, 400);
          } catch { /* a file Pi can't read shows by its name */ }
        }
        out.push({ kind, name: r.metadata.source === "builtin" ? r.path : name, about, path: r.path, on: r.enabled, scope: r.metadata.scope, from: r.metadata.origin === "package" ? r.metadata.source : r.metadata.source === "builtin" ? "builtin" : "" });
      }
    }
    return out;
  };

  const look = async (ctx: any, cwd: string) => {
    const { sm, pm, trusted } = await settings(cwd), reg = ctx.modelRegistry;
    const plan = (m: any) => !!reg.isUsingOAuth?.(m) && reg.getProvider?.(m.provider)?.auth?.oauth?.isSubscription !== false;
    const models = reg.getAvailable().map((m: any) => ({ provider: m.provider, id: m.id, name: m.name ?? m.id, context: m.contextWindow, levels: levels(m), images: !!m.input?.includes("image"), cost: m.cost ? [m.cost.input, m.cost.output] : null, plan: plan(m) }));
    const signed = new Set(models.map((m: any) => m.provider));
    const providers = [...new Set<string>(reg.getAll().map((m: any) => m.provider))].map((id) => {
      const p = reg.getProvider?.(id), s = reg.getProviderAuthStatus?.(id) ?? {};
      return { id, name: reg.getProviderDisplayName?.(id) ?? id, on: signed.has(id), plan: models.some((m: any) => m.provider === id && m.plan), from: s.source ?? "", label: s.label ?? "", oauth: !!p?.auth?.oauth, key: !!p?.auth?.apiKey?.login };
    });
    const mcpFile = join(dir, "mcp.json"), mcp = existsSync(mcpFile) ? read(mcpFile) : {};
    const all = await resources(pm);
    const at = [sm.getDefaultProvider(), sm.getDefaultModel()];
    return {
      version: P.VERSION, dir, trusted, wants: P.hasTrustRequiringProjectResources?.(cwd) ?? false,
      // Pi falls back to a model of its own choice when none is saved. Without any it names one "unknown".
      model: at[0] && at[1] ? at.join("/") : ctx.model && models.length ? `${ctx.model.provider}/${ctx.model.id}` : null,
      thinking: (at[0] && at[1] && sm.getModelThinkingLevel?.(at[0], at[1])) ?? sm.getDefaultThinkingLevel() ?? "medium",
      models, providers, problem: reg.getError?.() ?? "",
      resources: all,
      packages: pm.listConfiguredPackages().map((p: any) => {
        const j = p.installedPath ? read(join(p.installedPath, "package.json")) : undefined;
        return { source: p.source, scope: p.scope, name: j?.name ?? p.source, version: j?.version ?? "", about: j?.description ?? "", path: p.installedPath ?? "", on: all.some((r) => r.from === p.source && r.on) };
      }),
      mcp: mcp ? Object.entries(mcp.mcpServers ?? {}).map(([name, s]: any) => ({ name, target: s.url ?? [s.command, ...(s.args ?? [])].join(" "), web: !!s.url, on: s.enabled !== false })) : null,
      mcpOn: !!all.find((r) => r.path === "builtin:mcp")?.on,
      commands: pi.getCommands().filter((c: any) => c.name !== "lala").map((c: any) => ({ name: c.name, about: c.description ?? "", source: c.source })),
      settings: {
        compaction: sm.getCompactionEnabled(), retry: sm.getRetryEnabled(), images: !sm.getBlockImages(), warm: sm.getCacheWarmingMode?.() ?? "",
        steering: sm.getSteeringMode(), analytics: sm.getEnableAnalytics?.() ?? false,
      },
    };
  };

  const tell = (ctx: any, key: string, v: unknown) => ctx.ui.setStatus("lala:" + key, JSON.stringify(v));

  const change = async (a: any, ctx: any): Promise<any> => {
    const cwd = a.cwd ?? ctx.cwd ?? process.cwd();
    if (a.do === "look") return look(ctx, cwd);
    const { sm, pm } = await settings(cwd), scope = a.scope === "project" ? { local: true } : {};
    const saved = async () => { await sm.flush(); const bad = sm.drainErrors?.() ?? []; if (bad.length) throw new Error(String(bad[0].error?.message ?? bad[0])); };
    pm.setProgressCallback?.((e: any) => { if (e.message || e.type === "start") tell(ctx, "progress", e.message ?? `${e.action} ${e.source}`); });
    switch (a.do) {
      case "model": {
        const i = a.model.indexOf("/"), [p, id] = [a.model.slice(0, i), a.model.slice(i + 1)];
        if (!ctx.modelRegistry.find(p, id)) throw new Error(`Pi has no model called ${a.model}.`);
        sm.setDefaultModelAndProvider(p, id);
        if (a.thinking) {
          sm.setDefaultThinkingLevel(a.thinking);
          if (sm.getModelThinkingLevel?.(p, id) !== undefined) sm.setModelThinkingLevel(p, id, a.thinking);
        }
        return saved();
      }
      case "turn": {
        // The same patterns `pi config` writes: "+path" and "-path", relative to where Pi found the file.
        const all = await pm.resolve(async () => "skip"), r = (all[a.kind] ?? []).find((x: any) => x.path === a.path);
        if (!r || !KINDS[a.kind]) throw new Error("Pi can't find that any more.");
        const m = r.metadata, project = m.scope === "project", from = project ? sm.getProjectSettings() : sm.getGlobalSettings();
        const pattern = m.source === "builtin" ? r.path : relative(m.baseDir ?? (project ? join(cwd, ".pi") : dir), r.path);
        const next = (l: string[] = []) => [...l.filter((x) => x.replace(/^[!+-]/, "") !== pattern), (a.on ? "+" : "-") + pattern];
        if (m.origin === "package") {
          const packages = [...(from.packages ?? [])], i = packages.findIndex((x: any) => (typeof x === "string" ? x : x.source) === m.source);
          if (i < 0) throw new Error("Pi's settings don't list that package.");
          const x = typeof packages[i] === "string" ? { source: packages[i] } : { ...packages[i] };
          x[a.kind] = next(x[a.kind]);
          packages[i] = x;
          project ? sm.setProjectPackages(packages) : sm.setPackages(packages);
        } else sm[`set${project ? "Project" : ""}${KINDS[a.kind]}Paths`](next(from[a.kind]));
        return saved();
      }
      case "package-on": {
        // Off keeps the package installed and loads nothing from it. On clears every filter.
        const packages = (sm.getGlobalSettings().packages ?? []).map((x: any) => ((typeof x === "string" ? x : x.source) !== a.source ? x : a.on ? a.source : { source: a.source, extensions: [], skills: [], prompts: [], themes: [] }));
        sm.setPackages(packages);
        return saved();
      }
      case "install": await pm.installAndPersist(a.source, scope); return saved();
      case "remove": if (!(await pm.removeAndPersist(a.source, scope))) throw new Error("Pi's settings don't list that package."); return saved();
      case "update": await pm.update(a.source); return saved();
      case "trust": new P.ProjectTrustStore(dir).set(cwd, a.on ? true : null); return;
      case "set": {
        const set: Record<string, () => void> = {
          compaction: () => sm.setCompactionEnabled(!!a.value), retry: () => sm.setRetryEnabled(!!a.value), images: () => sm.setBlockImages(!a.value),
          warm: () => sm.setCacheWarmingMode(a.value), steering: () => sm.setSteeringMode(a.value), analytics: () => sm.setEnableAnalytics(!!a.value),
        };
        if (!set[a.key]) throw new Error("Pi has no such setting here.");
        set[a.key]();
        return saved();
      }
      case "mcp-on":
        return edit(join(dir, "mcp.json"), (v) => {
          const s = v.mcpServers?.[a.name];
          if (!s) throw new Error(`There is no server called ${a.name}.`);
          if (a.on) delete s.enabled; else s.enabled = false;
        });
      case "provider":
        return edit(join(dir, "models.json"), (v) => {
          v.providers ??= {};
          if (a.off) { delete v.providers[a.id]; return; }
          v.providers[a.id] = { ...v.providers[a.id], name: a.name || a.id, baseUrl: a.url, api: a.api, apiKey: a.key || v.providers[a.id]?.apiKey || "none", models: a.models.map((id: string) => ({ ...v.providers[a.id]?.models?.find((m: any) => m.id === id), id })) };
        });
      case "logout": await (await P.ModelRuntime.create({ authPath: join(dir, "auth.json"), modelsPath: join(dir, "models.json") })).logout(a.provider); return;
      case "login": {
        const stop = new AbortController();
        await (await P.ModelRuntime.create({ authPath: join(dir, "auth.json"), modelsPath: join(dir, "models.json") })).login(a.provider, a.key ? "api_key" : "oauth", {
          signal: stop.signal,
          async prompt(q: any) {
            const opts = { signal: q.signal };
            if (q.type === "select") {
              const pick = await ctx.ui.select(q.message, q.options.map((o: any) => o.label), opts), o = q.options.find((o: any) => o.label === pick);
              if (o) return o.id;
            } else {
              const t = await ctx.ui.input((q.type === "secret" ? "secret:" : "") + q.message, q.placeholder ?? "", opts);
              if (t !== undefined) return t;
            }
            if (!q.signal?.aborted) stop.abort();
            throw new Error("Sign-in cancelled.");
          },
          notify(e: any) {
            if (e.type === "auth_url") tell(ctx, "open", { url: e.url, text: e.instructions ?? "Finish signing in in your browser." });
            else if (e.type === "device_code") tell(ctx, "open", { url: e.verificationUri, text: `Enter this code in your browser: ${e.userCode}` });
            else if (e.message) tell(ctx, "progress", e.message);
          },
        });
        return;
      }
      default: throw new Error("Setup doesn't know that step.");
    }
  };

  pi.registerCommand("lala", {
    description: "Used by Lala's Setup",
    handler: async (args: string, ctx: any) => {
      let out;
      try { out = { ok: (await change(JSON.parse(args), ctx)) ?? true }; } catch (e: any) { out = { error: String(e?.message ?? e) }; }
      tell(ctx, "answer", out);
    },
  });
}
