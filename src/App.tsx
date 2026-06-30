import { useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import {
  ArchiveX,
  ArrowLeft,
  Binary,
  Braces,
  CalendarClock,
  Check,
  ChevronRight,
  CircleAlert,
  Clock3,
  Copy,
  FileOutput,
  FileCode2,
  FileText,
  Folder,
  FolderOpen,
  Home,
  Image,
  Languages,
  LayoutGrid,
  ListTodo,
  LoaderCircle,
  LockKeyhole,
  Moon,
  MoreHorizontal,
  Plus,
  RefreshCw,
  Search,
  Settings,
  ShieldCheck,
  Sparkles,
  Square,
  Sun,
  Table2,
  Trash2,
  UploadCloud,
  WandSparkles,
  X
} from "lucide-react";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { t } from "./i18n";
import { inDesktopApp, selectImageFiles, selectOutputDirectory, selectPdfFiles } from "./lib/desktop";
import { fileName, formatTime, isFinished, statusLabel } from "./lib/format";
import {
  asciiTable,
  base64ToText,
  hexToText,
  localDateTimeToTimestamps,
  parseTimestamp,
  textToBase64,
  textToHex,
  toLocalDateTimeValue
} from "./lib/utilities";
import { useJobsStore } from "./store/jobs";
import { useSettingsStore } from "./store/settings";
import { getTool, toolRegistry } from "./tools/registry";
import type { JobSnapshot, OcrLanguage, OcrMode, ToolId, ToolManifest } from "./types";
import { Button } from "./components/ui/button";

type Route =
  | "tools"
  | "document"
  | "tasks"
  | "settings"
  | "pdf-to-word"
  | "pdf-to-markdown"
  | "image-to-text"
  | "hex-to-text"
  | "text-to-hex"
  | "json-formatter"
  | "timestamp-converter"
  | "ascii-table"
  | "base64-codec";

const navigation: Array<{ id: Route; label: string; icon: typeof Home }> = [
  { id: "tools", label: t("nav.allTools"), icon: LayoutGrid },
  { id: "tasks", label: t("nav.tasks"), icon: ListTodo },
  { id: "settings", label: t("nav.settings"), icon: Settings }
];

function currentRoute(): Route {
  const value = window.location.hash.slice(1);
  return (!value || value === "home" ? "tools" : value) as Route;
}

export default function App() {
  const [route, setRoute] = useState<Route>(currentRoute);
  const [lastActiveTool, setLastActiveTool] = useState<ToolId | undefined>(() => {
    const initial = currentRoute();
    return getTool(initial) ? initial as ToolId : undefined;
  });
  const [openTools, setOpenTools] = useState<ToolId[]>(() => {
    const initial = currentRoute();
    return getTool(initial) ? [initial as ToolId] : [];
  });
  const initializeJobs = useJobsStore((state) => state.initialize);
  const initializeSettings = useSettingsStore((state) => state.initialize);
  const theme = useSettingsStore((state) => state.theme);

  useEffect(() => {
    void initializeJobs();
    void initializeSettings();
  }, [initializeJobs, initializeSettings]);

  useEffect(() => {
    const onHash = () => setRoute(currentRoute());
    window.addEventListener("hashchange", onHash);
    return () => window.removeEventListener("hashchange", onHash);
  }, []);

  useEffect(() => {
    if (!getTool(route)) return;
    setLastActiveTool(route as ToolId);
    setOpenTools((current) =>
      current.includes(route as ToolId) ? current : [...current, route as ToolId]
    );
  }, [route]);

  useEffect(() => {
    const media = window.matchMedia("(prefers-color-scheme: dark)");
    const applyTheme = () => {
      const resolved = theme === "system" ? (media.matches ? "dark" : "light") : theme;
      document.documentElement.dataset.theme = resolved;
      document.documentElement.style.colorScheme = resolved;
      if (inDesktopApp) {
        void getCurrentWindow().setTheme(resolved).catch(() => undefined);
      }
    };
    applyTheme();
    media.addEventListener("change", applyTheme);
    return () => media.removeEventListener("change", applyTheme);
  }, [theme]);

  const navigate = (next: Route) => {
    window.location.hash = next;
    setRoute(next);
  };

  const closeTool = (toolId: ToolId) => {
    const index = openTools.indexOf(toolId);
    const next = openTools.filter((id) => id !== toolId);
    setOpenTools(next);
    if (route === toolId) {
      const fallback = next[Math.min(index, next.length - 1)];
      setLastActiveTool(fallback);
      navigate((fallback || "tools") as Route);
    }
  };

  return (
    <div className="app-frame">
      <Sidebar
        route={route}
        navigate={navigate}
        toolsLandingRoute={(lastActiveTool || "tools") as Route}
      />
      <main className="main-panel">
        <TopBar navigate={navigate} />
        {(route === "tools" || Boolean(getTool(route))) && (
          <WorkspaceTabs
            route={route}
            openTools={openTools}
            navigate={navigate}
            closeTool={closeTool}
          />
        )}
        <div className="page-scroll">
          {(route === "tools" || route === "document") && (
            <ToolsPage navigate={navigate} documentOnly={route === "document"} />
          )}
          {route === "tasks" && <TasksPage />}
          {route === "settings" && <SettingsPage />}
          {openTools.map((toolId) => (
            <div className="tool-workspace-panel" hidden={route !== toolId} key={toolId}>
              <ToolWorkspacePage
                toolId={toolId}
                active={route === toolId}
                navigate={navigate}
              />
            </div>
          ))}
        </div>
      </main>
    </div>
  );
}

function ToolWorkspacePage({
  toolId,
  active,
  navigate
}: {
  toolId: ToolId;
  active: boolean;
  navigate: (route: Route) => void;
}) {
  if (toolId === "pdf-to-word" || toolId === "pdf-to-markdown" || toolId === "image-to-text") {
    return <PdfConverterPage navigate={navigate} toolId={toolId} active={active} />;
  }
  if (toolId === "hex-to-text") return <HexToolPage navigate={navigate} mode="decode" />;
  if (toolId === "text-to-hex") return <HexToolPage navigate={navigate} mode="encode" />;
  if (toolId === "json-formatter") return <JsonFormatterPage navigate={navigate} />;
  if (toolId === "timestamp-converter") return <TimestampPage navigate={navigate} />;
  if (toolId === "ascii-table") return <AsciiTablePage navigate={navigate} />;
  return <Base64Page navigate={navigate} />;
}

function WorkspaceTabs({
  route,
  openTools,
  navigate,
  closeTool
}: {
  route: Route;
  openTools: ToolId[];
  navigate: (route: Route) => void;
  closeTool: (toolId: ToolId) => void;
}) {
  if (openTools.length === 0) return null;
  return (
    <div className="workspace-tabs" aria-label={t("workspace.openTools")}>
      <button
        className={`workspace-home-tab ${route === "tools" ? "active" : ""}`}
        onClick={() => navigate("tools")}
        title={t("workspace.allTools")}
      >
        <LayoutGrid size={15} />
      </button>
      <div className="workspace-tab-list">
        {openTools.map((toolId) => {
          const tool = getTool(toolId)!;
          return (
            <button
              key={toolId}
              className={`workspace-tab ${route === toolId ? "active" : ""}`}
              onClick={() => navigate(toolId as Route)}
            >
              <ToolGlyph id={toolId} size={14} />
              <span>{t(tool.nameKey as Parameters<typeof t>[0])}</span>
              <i
                role="button"
                tabIndex={0}
                aria-label={t("workspace.close")}
                onClick={(event) => {
                  event.stopPropagation();
                  closeTool(toolId);
                }}
                onKeyDown={(event) => {
                  if (event.key === "Enter" || event.key === " ") {
                    event.preventDefault();
                    event.stopPropagation();
                    closeTool(toolId);
                  }
                }}
              >
                <X size={13} />
              </i>
            </button>
          );
        })}
      </div>
    </div>
  );
}

function Sidebar({
  route,
  navigate,
  toolsLandingRoute
}: {
  route: Route;
  navigate: (route: Route) => void;
  toolsLandingRoute: Route;
}) {
  return (
    <aside className="sidebar">
      <button
        className="brand"
        onClick={() => navigate(toolsLandingRoute)}
        aria-label={t("nav.allTools")}
      >
        <span className="brand-mark">
          <WandSparkles size={20} strokeWidth={2.2} />
        </span>
        <span>
          <strong>{t("app.name")}</strong>
          <small>DESKTOP</small>
        </span>
      </button>

      <nav className="navigation" aria-label="主导航">
        <p className="nav-eyebrow">工作台</p>
        {navigation.slice(0, 1).map((item) => (
          <NavButton
            key={item.id}
            item={item}
            active={
              route === item.id ||
              (item.id === "tools" &&
                ["pdf-to-word", "pdf-to-markdown", "image-to-text", "hex-to-text", "text-to-hex", "json-formatter", "timestamp-converter", "ascii-table", "base64-codec"].includes(route))
            }
            onClick={() => navigate(item.id === "tools" ? toolsLandingRoute : item.id)}
          />
        ))}
        <p className="nav-eyebrow nav-section">管理</p>
        {navigation.slice(1).map((item) => (
          <NavButton
            key={item.id}
            item={item}
            active={route === item.id}
            onClick={() => navigate(item.id)}
          />
        ))}
      </nav>

      <div className="privacy-note">
        <span className="privacy-icon"><ShieldCheck size={17} /></span>
        <div>
          <strong>隐私优先</strong>
          <p>{t("common.localOnly")}</p>
        </div>
      </div>
    </aside>
  );
}

function NavButton({
  item,
  active,
  onClick
}: {
  item: (typeof navigation)[number];
  active: boolean;
  onClick: () => void;
}) {
  const Icon = item.icon;
  return (
    <button className={`nav-button ${active ? "active" : ""}`} onClick={onClick}>
      <Icon size={18} strokeWidth={active ? 2.2 : 1.8} />
      <span>{item.label}</span>
      {active && <span className="active-dot" />}
    </button>
  );
}

function TopBar({ navigate }: { navigate: (route: Route) => void }) {
  const theme = useSettingsStore((state) => state.theme);
  const updateSettings = useSettingsStore((state) => state.update);
  const [query, setQuery] = useState("");
  const [searchOpen, setSearchOpen] = useState(false);
  const [activeIndex, setActiveIndex] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);
  const results = useMemo(() => {
    const normalized = query.trim().toLocaleLowerCase("zh-CN");
    if (!normalized) return [...toolRegistry];
    return toolRegistry.filter((tool) =>
      [tool.nameKey, tool.descriptionKey, tool.categoryKey]
        .map((key) => t(key as Parameters<typeof t>[0]).toLocaleLowerCase("zh-CN"))
        .some((value) => value.includes(normalized))
    );
  }, [query]);

  useEffect(() => {
    const onShortcut = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") {
        event.preventDefault();
        setSearchOpen(true);
        inputRef.current?.focus();
      }
      if (event.key === "Escape") {
        setSearchOpen(false);
        inputRef.current?.blur();
      }
    };
    window.addEventListener("keydown", onShortcut);
    return () => window.removeEventListener("keydown", onShortcut);
  }, []);

  const openTool = (tool: ToolManifest) => {
    navigate(tool.route as Route);
    setQuery("");
    setSearchOpen(false);
    inputRef.current?.blur();
  };

  return (
    <header className="topbar">
      <div className={`search-shell ${searchOpen ? "focused" : ""}`}>
        <Search size={16} />
        <input
          ref={inputRef}
          value={query}
          placeholder={t("search.placeholder")}
          aria-label={t("search.placeholder")}
          aria-expanded={searchOpen}
          role="combobox"
          onFocus={() => setSearchOpen(true)}
          onBlur={() => window.setTimeout(() => setSearchOpen(false), 120)}
          onChange={(event) => {
            setQuery(event.target.value);
            setActiveIndex(0);
          }}
          onKeyDown={(event) => {
            if (event.key === "ArrowDown") {
              event.preventDefault();
              setActiveIndex((index) => Math.min(index + 1, results.length - 1));
            }
            if (event.key === "ArrowUp") {
              event.preventDefault();
              setActiveIndex((index) => Math.max(index - 1, 0));
            }
            if (event.key === "Enter" && results[activeIndex]) {
              event.preventDefault();
              openTool(results[activeIndex]);
            }
          }}
        />
        {!query && <kbd>Ctrl K</kbd>}
        {searchOpen && (
          <div className="search-results" role="listbox">
            {results.length === 0 ? (
              <div className="search-empty">{t("search.empty")}</div>
            ) : (
              results.map((tool, index) => (
                <button
                  key={tool.id}
                  className={index === activeIndex ? "active" : ""}
                  onMouseDown={(event) => event.preventDefault()}
                  onMouseEnter={() => setActiveIndex(index)}
                  onClick={() => openTool(tool)}
                >
                  <span className={`search-result-icon ${tool.accent}`}>
                    <ToolGlyph id={tool.id} size={17} />
                  </span>
                  <span>
                    <strong>{t(tool.nameKey as Parameters<typeof t>[0])}</strong>
                    <small>{t(tool.descriptionKey as Parameters<typeof t>[0])}</small>
                  </span>
                  <ChevronRight size={15} />
                </button>
              ))
            )}
            <p>{t("search.hint")}</p>
          </div>
        )}
      </div>
      <div className="topbar-actions">
        <button
          className="icon-button"
          aria-label={t("settings.appearance")}
          title={t("settings.appearance")}
          onClick={() => void updateSettings({ theme: theme === "dark" ? "light" : "dark" })}
        >
          {theme === "dark" ? <Sun size={18} /> : <Moon size={18} />}
        </button>
      </div>
    </header>
  );
}

function PageHeading({
  eyebrow,
  title,
  subtitle,
  action
}: {
  eyebrow?: string;
  title: string;
  subtitle: string;
  action?: ReactNode;
}) {
  return (
    <div className="page-heading">
      <div>
        {eyebrow && <p className="page-eyebrow">{eyebrow}</p>}
        <h1>{title}</h1>
        <p>{subtitle}</p>
      </div>
      {action}
    </div>
  );
}

function HomePage({ navigate }: { navigate: (route: Route) => void }) {
  const jobs = useJobsStore((state) => state.jobs).slice(0, 3);
  return (
    <div className="content">
      <section className="hero">
        <div className="hero-copy">
          <span className="hero-kicker"><Sparkles size={14} /> 本地效率工作台</span>
          <h1>{t("home.greeting")}</h1>
          <p>{t("home.subtitle")}</p>
        </div>
        <div className="hero-orbit" aria-hidden="true">
          <div className="orbit-card orbit-main"><FileText size={28} /></div>
          <div className="orbit-card orbit-small"><Languages size={18} /></div>
          <div className="orbit-card orbit-tiny"><Check size={15} /></div>
        </div>
      </section>

      <section className="section-block">
        <div className="section-title">
          <h2>{t("home.featured")}</h2>
          <button onClick={() => navigate("tools")}>查看全部 <ChevronRight size={15} /></button>
        </div>
        <div className="tool-grid">
          {toolRegistry.map((tool) => (
            <ToolCard
              key={tool.id}
              tool={tool}
              onClick={() => navigate(tool.route as Route)}
            />
          ))}
          <div className="tool-card coming-card">
            <span className="tool-icon muted"><Plus size={25} /></span>
            <div>
              <h3>{t("common.comingSoon")}</h3>
              <p>图片、压缩、编码等工具会以相同模块接入。</p>
            </div>
          </div>
        </div>
      </section>

      <section className="section-block">
        <div className="section-title">
          <h2>{t("home.recent")}</h2>
          {jobs.length > 0 && <button onClick={() => navigate("tasks")}>全部任务 <ChevronRight size={15} /></button>}
        </div>
        {jobs.length === 0 ? (
          <EmptyCompact />
        ) : (
          <div className="recent-list">
            {jobs.map((job) => <RecentJob key={job.id} job={job} />)}
          </div>
        )}
      </section>
    </div>
  );
}

function ToolCard({ tool, onClick }: { tool: ToolManifest; onClick: () => void }) {
  return (
    <button className={`tool-card featured-card accent-${tool.accent}`} onClick={onClick}>
      <span className="tool-icon">
        <ToolGlyph id={tool.id} size={25} />
      </span>
      <div className="tool-card-copy">
        <span className="mini-badge">{t(tool.categoryKey as Parameters<typeof t>[0])}</span>
        <h3>{t(tool.nameKey as Parameters<typeof t>[0])}</h3>
        <p>{t(tool.descriptionKey as Parameters<typeof t>[0])}</p>
      </div>
      <span className="card-arrow"><ChevronRight size={18} /></span>
    </button>
  );
}

function ToolGlyph({ id, size }: { id: ToolId; size: number }) {
  if (id === "pdf-to-markdown") return <FileCode2 size={size} />;
  if (id === "image-to-text") return <Image size={size} />;
  if (id === "hex-to-text" || id === "text-to-hex" || id === "base64-codec") {
    return <Binary size={size} />;
  }
  if (id === "json-formatter") return <Braces size={size} />;
  if (id === "timestamp-converter") return <CalendarClock size={size} />;
  if (id === "ascii-table") return <Table2 size={size} />;
  return <FileOutput size={size} />;
}

function RecentJob({ job }: { job: JobSnapshot }) {
  return (
    <div className="recent-row">
      <span className={`file-tile status-${job.status}`}><FileText size={20} /></span>
      <div className="recent-main">
        <strong>{fileName(job.inputPath)}</strong>
        <span>{formatTime(job.updatedAt)}</span>
      </div>
      <StatusBadge status={job.status} />
    </div>
  );
}

function EmptyCompact() {
  return (
    <div className="empty-compact">
      <span><Clock3 size={20} /></span>
      <p>{t("home.emptyRecent")}</p>
    </div>
  );
}

function ToolsPage({
  navigate,
  documentOnly
}: {
  navigate: (route: Route) => void;
  documentOnly: boolean;
}) {
  return (
    <div className="content narrow">
      <PageHeading
        eyebrow={documentOnly ? t("nav.document") : undefined}
        title={documentOnly ? t("nav.document") : t("tools.title")}
        subtitle={t("tools.subtitle")}
      />
      <div className="tool-grid">
        {toolRegistry.filter((tool) => !documentOnly || tool.category === "document").map((tool) => (
          <ToolCard
            key={tool.id}
            tool={tool}
            onClick={() => navigate(tool.route as Route)}
          />
        ))}
      </div>
    </div>
  );
}

function PdfConverterPage({
  navigate,
  toolId,
  active
}: {
  navigate: (route: Route) => void;
  toolId: ToolId;
  active: boolean;
}) {
  const isMarkdown = toolId === "pdf-to-markdown";
  const isImage = toolId === "image-to-text";
  const settings = useSettingsStore();
  const enqueue = useJobsStore((state) => state.enqueue);
  const loading = useJobsStore((state) => state.loading);
  const error = useJobsStore((state) => state.error);
  const [files, setFiles] = useState<string[]>([]);
  const [outputDirectory, setOutputDirectory] = useState(settings.outputDirectory);
  const [ocrMode, setOcrMode] = useState<OcrMode>(settings.ocrMode);
  const [languages, setLanguages] = useState<OcrLanguage[]>(settings.ocrLanguages);
  const [overwrite, setOverwrite] = useState(false);
  const [embedImages, setEmbedImages] = useState(true);
  const [password, setPassword] = useState("");
  const [validation, setValidation] = useState("");
  const [dragging, setDragging] = useState(false);

  useEffect(() => {
    if (!outputDirectory && settings.outputDirectory) {
      setOutputDirectory(settings.outputDirectory);
    }
  }, [outputDirectory, settings.outputDirectory]);

  useEffect(() => {
    if (!inDesktopApp || !active) return;
    let dispose: () => void = () => {};
    void getCurrentWebview().onDragDropEvent((event) => {
      if (event.payload.type === "over") setDragging(true);
      if (event.payload.type === "leave") setDragging(false);
      if (event.payload.type === "drop") {
        setDragging(false);
        addFiles(event.payload.paths);
      }
    }).then((unlisten) => {
      dispose = unlisten;
    });
    return () => dispose();
  }, [active]);

  const addFiles = (paths: string[]) => {
    const accepted = isImage
      ? [".png", ".jpg", ".jpeg", ".webp", ".bmp", ".tif", ".tiff"]
      : [".pdf"];
    const selected = paths.filter((path) =>
      accepted.some((extension) => path.toLowerCase().endsWith(extension))
    );
    setFiles((current) => [...new Set([...current, ...selected])]);
    setValidation("");
  };

  const browseFiles = async () =>
    addFiles(isImage ? await selectImageFiles() : await selectPdfFiles());
  const browseOutput = async () => {
    const selected = await selectOutputDirectory();
    if (selected) {
      setOutputDirectory(selected);
      await settings.update({ outputDirectory: selected });
    }
  };

  const toggleLanguage = (language: OcrLanguage) => {
    setLanguages((current) =>
      current.includes(language)
        ? current.length > 1
          ? current.filter((item) => item !== language)
          : current
        : [...current, language]
    );
  };

  const submit = async () => {
    if (!inDesktopApp) {
      setValidation(t("error.desktopOnly"));
      return;
    }
    if (files.length === 0) {
      setValidation(isImage ? t("image.noFiles") : t("pdf.noFiles"));
      return;
    }
    if (!outputDirectory) {
      setValidation(t("pdf.noOutput"));
      return;
    }
    try {
      await enqueue(toolId, {
        inputPaths: files,
        outputDirectory,
        overwrite,
        ocrMode,
        ocrLanguages: languages,
        password: password || undefined,
        embedImages: isMarkdown ? embedImages : undefined
      });
      setFiles([]);
      navigate("tasks");
    } catch {
      setValidation(error || t("error.generic"));
    }
  };

  return (
    <div className="content converter-content">
      <button className="back-button" onClick={() => navigate("tools")}>
        <ArrowLeft size={16} /> {t("common.back")}
      </button>
      <PageHeading
        title={isImage ? t("image.title") : isMarkdown ? t("pdf.markdown.title") : t("pdf.title")}
        subtitle={isImage ? t("image.subtitle") : isMarkdown ? t("pdf.markdown.subtitle") : t("pdf.subtitle")}
      />

      <div className="converter-grid">
        <div className="converter-main">
          <button
            className={`drop-zone ${dragging ? "dragging" : ""}`}
            onClick={browseFiles}
            onDragOver={(event) => {
              event.preventDefault();
              setDragging(true);
            }}
            onDragLeave={() => setDragging(false)}
            onDrop={(event) => {
              event.preventDefault();
              setDragging(false);
            }}
          >
            <span className="upload-art"><UploadCloud size={30} /></span>
            <strong>{isImage ? t("image.dropTitle") : t("pdf.dropTitle")}</strong>
            <p>{isImage ? t("image.dropHint") : t("pdf.dropHint")}</p>
            <span className="select-button">
              <Plus size={16} /> {isImage ? t("image.selectFiles") : t("pdf.selectFiles")}
            </span>
          </button>

          {files.length > 0 && (
            <section className="panel selected-panel">
              <div className="panel-title">
                <h2>{t("pdf.selectedFiles")} <span>{files.length}</span></h2>
                <button onClick={() => setFiles([])}>{t("common.clear")}</button>
              </div>
              <div className="selected-list">
                {files.map((path) => (
                  <div className="selected-file" key={path}>
                    <span className="pdf-tile">{isImage ? "IMG" : "PDF"}</span>
                    <div>
                      <strong>{fileName(path)}</strong>
                      <small>{path}</small>
                    </div>
                    <button onClick={() => setFiles((items) => items.filter((item) => item !== path))}>
                      <X size={17} />
                    </button>
                  </div>
                ))}
              </div>
            </section>
          )}
        </div>

        <aside className="options-panel panel">
          <div className="panel-title">
            <h2>{t("pdf.options")}</h2>
            <SlidersIcon />
          </div>

          <Field label={t("pdf.output")}>
            <button className="path-field" onClick={browseOutput}>
              <Folder size={17} />
              <span className={outputDirectory ? "" : "placeholder"}>
                {outputDirectory || (isImage ? t("image.outputPlaceholder") : t("pdf.outputPlaceholder"))}
              </span>
              <MoreHorizontal size={18} />
            </button>
          </Field>

          {!isImage && <Field label={t("pdf.ocrMode")}>
            <div className="segment-control">
              {(["auto", "always", "never"] as OcrMode[]).map((mode) => (
                <button
                  key={mode}
                  className={ocrMode === mode ? "active" : ""}
                  onClick={() => setOcrMode(mode)}
                >
                  {t(`pdf.ocr.${mode}` as Parameters<typeof t>[0])}
                </button>
              ))}
            </div>
          </Field>}

          {(isImage || ocrMode !== "never") && (
            <Field label={t("pdf.languages")}>
              <div className="check-row">
                <CheckOption
                  checked={languages.includes("chi_sim")}
                  label={t("pdf.language.zh")}
                  onClick={() => toggleLanguage("chi_sim")}
                />
                <CheckOption
                  checked={languages.includes("eng")}
                  label={t("pdf.language.en")}
                  onClick={() => toggleLanguage("eng")}
                />
              </div>
            </Field>
          )}

          {!isImage && <Field label={t("pdf.password")}>
            <div className="text-field">
              <LockKeyhole size={16} />
              <input
                type="password"
                value={password}
                onChange={(event) => setPassword(event.target.value)}
                placeholder={t("pdf.passwordPlaceholder")}
              />
            </div>
          </Field>}

          {!isImage && <CheckOption
            checked={overwrite}
            label={t("pdf.overwrite")}
            onClick={() => setOverwrite((value) => !value)}
          />}
          {isMarkdown && (
            <CheckOption
              checked={embedImages}
              label={t("pdf.embedImages")}
              onClick={() => setEmbedImages((value) => !value)}
            />
          )}

          {(validation || error) && (
            <div className="inline-error"><CircleAlert size={16} /> {validation || error}</div>
          )}

          <Button className="primary-button" disabled={loading} onClick={submit}>
            {loading ? <LoaderCircle className="spin" size={18} /> : <WandSparkles size={18} />}
            {loading
              ? t("pdf.converting")
              : isImage
                ? t("image.extract")
                : isMarkdown
                ? t("pdf.markdown.convert")
                : t("pdf.convert")}
            {files.length > 0 && <span>{files.length}</span>}
          </Button>
          <p className="queue-note"><ShieldCheck size={15} /> {t("pdf.queueNote")}</p>
        </aside>
      </div>
    </div>
  );
}

function UtilityShell({
  navigate,
  title,
  subtitle,
  children
}: {
  navigate: (route: Route) => void;
  title: string;
  subtitle: string;
  children: ReactNode;
}) {
  return (
    <div className="content narrow utility-content">
      <button className="back-button" onClick={() => navigate("tools")}>
        <ArrowLeft size={16} /> {t("common.back")}
      </button>
      <PageHeading title={title} subtitle={subtitle} />
      {children}
    </div>
  );
}

function CopyButton({ value }: { value: string }) {
  const [copied, setCopied] = useState(false);
  const copy = async () => {
    if (!value) return;
    await navigator.clipboard.writeText(value);
    setCopied(true);
    window.setTimeout(() => setCopied(false), 1200);
  };
  return (
    <button className="utility-action" onClick={() => void copy()} disabled={!value}>
      {copied ? <Check size={16} /> : <Copy size={16} />}
      {copied ? t("utility.copied") : t("utility.copy")}
    </button>
  );
}

function HexToolPage({
  navigate,
  mode
}: {
  navigate: (route: Route) => void;
  mode: "encode" | "decode";
}) {
  const [input, setInput] = useState("");
  const [error, setError] = useState("");
  let output = "";
  try {
    output = mode === "encode" ? textToHex(input) : hexToText(input);
  } catch {
    error || undefined;
  }
  useEffect(() => {
    if (!input || mode === "encode") {
      setError("");
      return;
    }
    try {
      hexToText(input);
      setError("");
    } catch {
      setError(t("utility.invalidHex"));
    }
  }, [input, mode]);

  const tool = mode === "encode" ? toolRegistry.find((item) => item.id === "text-to-hex")! :
    toolRegistry.find((item) => item.id === "hex-to-text")!;
  return (
    <UtilityShell
      navigate={navigate}
      title={t(tool.nameKey as Parameters<typeof t>[0])}
      subtitle={t(tool.descriptionKey as Parameters<typeof t>[0])}
    >
      <div className="utility-grid">
        <section className="utility-panel panel">
          <header><span>{t("utility.input")}</span><button onClick={() => setInput("")}>{t("utility.clear")}</button></header>
          <textarea
            autoFocus
            value={input}
            onChange={(event) => setInput(event.target.value)}
            placeholder={mode === "encode" ? t("utility.textPlaceholder") : t("utility.hexPlaceholder")}
          />
        </section>
        <section className="utility-panel panel">
          <header><span>{t("utility.output")}</span><CopyButton value={output} /></header>
          <textarea readOnly value={output} />
          {error && <div className="utility-error"><CircleAlert size={16} />{error}</div>}
        </section>
      </div>
    </UtilityShell>
  );
}

function Base64Page({ navigate }: { navigate: (route: Route) => void }) {
  const [mode, setMode] = useState<"encode" | "decode">("encode");
  const [input, setInput] = useState("");
  const result = useMemo(() => {
    try {
      return {
        output: mode === "encode" ? textToBase64(input) : base64ToText(input),
        error: ""
      };
    } catch {
      return { output: "", error: t("utility.invalidBase64") };
    }
  }, [input, mode]);

  return (
    <UtilityShell
      navigate={navigate}
      title={t("tool.base64.name")}
      subtitle={t("tool.base64.description")}
    >
      <div className="codec-mode panel">
        <button
          className={mode === "encode" ? "active" : ""}
          onClick={() => setMode("encode")}
        >
          {t("utility.encode")}
        </button>
        <button
          className={mode === "decode" ? "active" : ""}
          onClick={() => setMode("decode")}
        >
          {t("utility.decode")}
        </button>
      </div>
      <div className="utility-grid">
        <section className="utility-panel panel">
          <header>
            <span>{t("utility.input")}</span>
            <button onClick={() => setInput("")}>{t("utility.clear")}</button>
          </header>
          <textarea
            autoFocus
            value={input}
            onChange={(event) => setInput(event.target.value)}
            placeholder={
              mode === "encode"
                ? t("utility.textPlaceholder")
                : t("utility.base64Placeholder")
            }
          />
        </section>
        <section className="utility-panel panel">
          <header>
            <span>{t("utility.output")}</span>
            <CopyButton value={result.output} />
          </header>
          <textarea readOnly value={result.output} />
          {result.error && (
            <div className="utility-error">
              <CircleAlert size={16} />{result.error}
            </div>
          )}
        </section>
      </div>
    </UtilityShell>
  );
}

function JsonFormatterPage({ navigate }: { navigate: (route: Route) => void }) {
  const [input, setInput] = useState("");
  const [output, setOutput] = useState("");
  const [error, setError] = useState("");
  const transform = (compact: boolean) => {
    try {
      const parsed: unknown = JSON.parse(input);
      setOutput(JSON.stringify(parsed, null, compact ? 0 : 2));
      setError("");
    } catch (cause) {
      setOutput("");
      setError(`${t("utility.invalidJson")}：${cause instanceof Error ? cause.message : String(cause)}`);
    }
  };
  return (
    <UtilityShell navigate={navigate} title={t("tool.jsonFormatter.name")} subtitle={t("tool.jsonFormatter.description")}>
      <div className="utility-toolbar panel">
        <button className="utility-action primary" onClick={() => transform(false)}><Braces size={16} />{t("utility.format")}</button>
        <button className="utility-action" onClick={() => transform(true)}>{t("utility.minify")}</button>
        <CopyButton value={output} />
      </div>
      <div className="utility-grid">
        <section className="utility-panel panel">
          <header><span>{t("utility.input")}</span><button onClick={() => setInput("")}>{t("utility.clear")}</button></header>
          <textarea value={input} onChange={(event) => setInput(event.target.value)} placeholder={t("utility.jsonPlaceholder")} />
        </section>
        <section className="utility-panel panel">
          <header><span>{t("utility.output")}</span></header>
          <textarea readOnly value={output} />
          {error && <div className="utility-error"><CircleAlert size={16} />{error}</div>}
        </section>
      </div>
    </UtilityShell>
  );
}

function TimestampPage({ navigate }: { navigate: (route: Route) => void }) {
  const now = new Date();
  const [timestamp, setTimestamp] = useState(String(Math.floor(now.getTime() / 1000)));
  const [dateTime, setDateTime] = useState(toLocalDateTimeValue(now));
  const [error, setError] = useState("");
  const fromTimestamp = () => {
    try {
      setDateTime(toLocalDateTimeValue(parseTimestamp(timestamp)));
      setError("");
    } catch {
      setError("请输入有效的 Unix 秒或毫秒时间戳。");
    }
  };
  const fromDate = () => {
    try {
      setTimestamp(String(localDateTimeToTimestamps(dateTime).seconds));
      setError("");
    } catch {
      setError("请输入有效的日期和时间。");
    }
  };
  const values = (() => {
    try {
      const date = parseTimestamp(timestamp);
      return {
        seconds: Math.floor(date.getTime() / 1000),
        milliseconds: date.getTime(),
        utc: date.toISOString(),
        local: date.toLocaleString("zh-CN", { hour12: false })
      };
    } catch {
      return undefined;
    }
  })();
  return (
    <UtilityShell navigate={navigate} title={t("tool.timestamp.name")} subtitle={t("tool.timestamp.description")}>
      <section className="timestamp-panel panel">
        <div className="timestamp-input">
          <label>Unix 时间戳（自动识别秒/毫秒）</label>
          <div><input value={timestamp} onChange={(event) => setTimestamp(event.target.value)} /><button onClick={fromTimestamp}>转换为日期</button></div>
        </div>
        <span className="timestamp-swap">⇄</span>
        <div className="timestamp-input">
          <label>本地日期时间</label>
          <div><input type="datetime-local" step="1" value={dateTime} onChange={(event) => setDateTime(event.target.value)} /><button onClick={fromDate}>转换为时间戳</button></div>
        </div>
      </section>
      {error && <div className="utility-error standalone"><CircleAlert size={16} />{error}</div>}
      {values && (
        <div className="timestamp-results">
          {[
            ["秒", String(values.seconds)],
            ["毫秒", String(values.milliseconds)],
            ["本地时间", values.local],
            ["UTC / ISO 8601", values.utc]
          ].map(([label, value]) => (
            <div className="panel" key={label}><span>{label}</span><strong>{value}</strong><CopyButton value={value} /></div>
          ))}
        </div>
      )}
    </UtilityShell>
  );
}

function AsciiTablePage({ navigate }: { navigate: (route: Route) => void }) {
  const [query, setQuery] = useState("");
  const normalized = query.trim().toLowerCase();
  const rows = asciiTable.filter((entry) =>
    !normalized ||
    [entry.character, entry.name, String(entry.decimal), entry.hex, entry.octal, entry.binary]
      .some((value) => value.toLowerCase().includes(normalized))
  );
  return (
    <UtilityShell navigate={navigate} title={t("tool.ascii.name")} subtitle={t("tool.ascii.description")}>
      <div className="ascii-search panel"><Search size={18} /><input value={query} onChange={(event) => setQuery(event.target.value)} placeholder="搜索字符、十进制、十六进制或名称" /><span>{rows.length} / 128</span></div>
      <div className="ascii-table-wrap panel">
        <table>
          <thead><tr><th>字符</th><th>名称</th><th>十进制</th><th>十六进制</th><th>八进制</th><th>二进制</th></tr></thead>
          <tbody>{rows.map((entry) => <tr key={entry.decimal}><td className="ascii-char">{entry.character}</td><td>{entry.name || "—"}</td><td>{entry.decimal}</td><td>0x{entry.hex}</td><td>{entry.octal}</td><td className="ascii-binary">{entry.binary}</td></tr>)}</tbody>
        </table>
      </div>
    </UtilityShell>
  );
}

function SlidersIcon() {
  return (
    <span className="sliders-icon">
      <i /><i /><i />
    </span>
  );
}

function Field({ label, children }: { label: string; children: ReactNode }) {
  return (
    <label className="field">
      <span>{label}</span>
      {children}
    </label>
  );
}

function CheckOption({
  checked,
  label,
  onClick
}: {
  checked: boolean;
  label: string;
  onClick: () => void;
}) {
  return (
    <button type="button" className="check-option" onClick={onClick}>
      <span className={`checkbox ${checked ? "checked" : ""}`}>
        {checked && <Check size={13} strokeWidth={3} />}
      </span>
      {label}
    </button>
  );
}

function TasksPage() {
  const jobs = useJobsStore((state) => state.jobs);
  const cancel = useJobsStore((state) => state.cancel);
  const retry = useJobsStore((state) => state.retry);
  const reveal = useJobsStore((state) => state.reveal);
  const clearFinished = useJobsStore((state) => state.clearFinished);
  const hasFinished = jobs.some((job) => isFinished(job.status));

  return (
    <div className="content narrow">
      <PageHeading
        title={t("tasks.title")}
        subtitle={t("tasks.subtitle")}
        action={hasFinished ? (
          <Button variant="secondary" className="secondary-button" onClick={clearFinished}>
            <Trash2 size={16} /> {t("common.clear")}
          </Button>
        ) : undefined}
      />
      {jobs.length === 0 ? (
        <div className="empty-state">
          <span><ListTodo size={28} /></span>
          <h2>{t("tasks.empty")}</h2>
          <p>{t("tasks.emptyHint")}</p>
        </div>
      ) : (
        <div className="task-list">
          {jobs.map((job) => (
            <TaskCard
              job={job}
              key={job.id}
              cancel={() => void cancel(job.id)}
              retry={() => void retry(job.id)}
              reveal={() => void reveal(job.id)}
            />
          ))}
        </div>
      )}
    </div>
  );
}

function TaskCard({
  job,
  cancel,
  retry,
  reveal
}: {
  job: JobSnapshot;
  cancel: () => void;
  retry: () => void;
  reveal: () => void;
}) {
  const active = !isFinished(job.status);
  const tool = getTool(job.toolId);
  const toolName = tool
    ? t(tool.nameKey as Parameters<typeof t>[0])
    : job.toolId;
  return (
    <article className="task-card panel">
      <span className={`file-tile large status-${job.status}`}><FileText size={22} /></span>
      <div className="task-body">
        <div className="task-header">
          <div>
            <strong>{fileName(job.inputPath)}</strong>
            <small>{formatTime(job.createdAt)}</small>
            <span className="task-tool-label">
              <ToolGlyph id={job.toolId} size={13} />
              {toolName}
            </span>
          </div>
          <StatusBadge status={job.status} />
        </div>
        <div className="task-path"><span>{t("tasks.input")}</span>{job.inputPath}</div>
        {job.outputPath && (
          <div className="task-path"><span>{t("tasks.output")}</span>{job.outputPath}</div>
        )}
        {job.error && (
          <div className="task-error"><CircleAlert size={15} /> {job.error.message}</div>
        )}
        {active && (
          <div className="progress-wrap">
            <div className="progress-track"><span style={{ width: `${job.progress}%` }} /></div>
            <b>{Math.round(job.progress)}%</b>
          </div>
        )}
      </div>
      <div className="task-actions">
        {active && (
          <button title={t("common.cancel")} onClick={cancel}><Square size={15} /></button>
        )}
        {(job.status === "failed" || job.status === "cancelled") && (
          <button title={t("common.retry")} onClick={retry}><RefreshCw size={16} /></button>
        )}
        {job.status === "completed" && (
          <button title={t("common.reveal")} onClick={reveal}><FolderOpen size={17} /></button>
        )}
      </div>
    </article>
  );
}

function StatusBadge({ status }: { status: JobSnapshot["status"] }) {
  const icon =
    status === "completed" ? <Check size={13} /> :
    status === "failed" ? <CircleAlert size={13} /> :
    status === "cancelled" ? <ArchiveX size={13} /> :
    status === "queued" ? <Clock3 size={13} /> :
    <LoaderCircle className="spin" size={13} />;
  return <span className={`status-badge status-${status}`}>{icon}{statusLabel(status)}</span>;
}

function SettingsPage() {
  const settings = useSettingsStore();
  const chooseOutput = async () => {
    const selected = await selectOutputDirectory();
    if (selected) await settings.update({ outputDirectory: selected });
  };
  const toggleLanguage = (language: OcrLanguage) => {
    const current = settings.ocrLanguages;
    const next = current.includes(language)
      ? current.length > 1 ? current.filter((item) => item !== language) : current
      : [...current, language];
    void settings.update({ ocrLanguages: next });
  };
  return (
    <div className="content settings-content">
      <PageHeading title={t("settings.title")} subtitle={t("settings.subtitle")} />

      <SettingsSection icon={<Settings size={18} />} title={t("settings.general")}>
        <SettingRow title={t("settings.appearance")} description="切换界面颜色并同步系统窗口主题">
          <select
            value={settings.theme}
            onChange={(event) =>
              void settings.update({
                theme: event.target.value as "light" | "dark" | "system"
              })
            }
          >
            <option value="light">{t("settings.theme.light")}</option>
            <option value="dark">{t("settings.theme.dark")}</option>
            <option value="system">{t("settings.theme.system")}</option>
          </select>
        </SettingRow>
        <SettingRow title={t("settings.defaultOutput")} description="新任务默认保存到这里">
          <button className="compact-path" onClick={chooseOutput}>
            <Folder size={16} />
            <span>{settings.outputDirectory || t("pdf.outputPlaceholder")}</span>
            <MoreHorizontal size={17} />
          </button>
        </SettingRow>
        <SettingRow title={t("settings.openAfter")} description="完成后使用系统默认应用打开 DOCX">
          <Switch
            checked={settings.openAfterComplete}
            onClick={() => void settings.update({ openAfterComplete: !settings.openAfterComplete })}
          />
        </SettingRow>
      </SettingsSection>

      <SettingsSection icon={<Languages size={18} />} title={t("settings.ocr")}>
        <SettingRow title={t("settings.defaultOcr")} description="扫描页的默认处理方式">
          <select
            value={settings.ocrMode}
            onChange={(event) => void settings.update({ ocrMode: event.target.value as OcrMode })}
          >
            <option value="auto">{t("pdf.ocr.auto")}</option>
            <option value="always">{t("pdf.ocr.always")}</option>
            <option value="never">{t("pdf.ocr.never")}</option>
          </select>
        </SettingRow>
        <SettingRow title={t("settings.defaultLanguages")} description="至少保留一种识别语言">
          <div className="check-row">
            <CheckOption
              checked={settings.ocrLanguages.includes("chi_sim")}
              label={t("pdf.language.zh")}
              onClick={() => toggleLanguage("chi_sim")}
            />
            <CheckOption
              checked={settings.ocrLanguages.includes("eng")}
              label={t("pdf.language.en")}
              onClick={() => toggleLanguage("eng")}
            />
          </div>
        </SettingRow>
      </SettingsSection>

      <div className="privacy-card">
        <span><ShieldCheck size={22} /></span>
        <div>
          <h3>{t("settings.privacy")}</h3>
          <p>{t("settings.privacyBody")}</p>
        </div>
      </div>
      <p className="saved-note"><Check size={14} /> {t("settings.saved")}</p>
    </div>
  );
}

function SettingsSection({
  icon,
  title,
  children
}: {
  icon: ReactNode;
  title: string;
  children: ReactNode;
}) {
  return (
    <section className="settings-section panel">
      <header><span>{icon}</span><h2>{title}</h2></header>
      {children}
    </section>
  );
}

function SettingRow({
  title,
  description,
  children
}: {
  title: string;
  description: string;
  children: ReactNode;
}) {
  return (
    <div className="setting-row">
      <div><strong>{title}</strong><p>{description}</p></div>
      {children}
    </div>
  );
}

function Switch({ checked, onClick }: { checked: boolean; onClick: () => void }) {
  return (
    <button className={`switch ${checked ? "on" : ""}`} onClick={onClick} role="switch" aria-checked={checked}>
      <span />
    </button>
  );
}
