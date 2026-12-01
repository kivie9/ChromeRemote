import { useCallback, useEffect, useRef, useState } from "react";
import { LogDrawer } from "./components/layout/LogDrawer";
import { Sidebar } from "./components/layout/Sidebar";
import { Topbar } from "./components/layout/Topbar";
import {
  DATA_UPDATED_DEBOUNCE_MS,
  DEFAULT_SETTINGS,
  EMPTY_RUNNER_STATUS,
  POSTS_PAGE_SIZE,
  STORAGE_KEYS,
} from "./constants/defaults";
import { NAV_TITLES } from "./constants/navigation";
import {
  LOG_DRAWER_MODE,
  POST_DATE_RANGE,
  TASKS_PAGE_TAB,
  VALID_LOG_DRAWER_MODES,
} from "./constants/statusMaps";
import { useActivityLogs } from "./hooks/useActivityLogs";
import { usePersistedState } from "./hooks/usePersistedState";
import { useTauriEvent } from "./hooks/useTauriEvent";
import { useTheme } from "./hooks/useTheme";
import { useToast } from "./hooks/useToast";
import { api } from "./lib/api";
import { AccountsPage } from "./pages/AccountsPage";
import { AiSettingsPage } from "./pages/AiSettingsPage";
import { DashboardPage } from "./pages/DashboardPage";
import { LogsPage } from "./pages/LogsPage";
import { PostsPage } from "./pages/PostsPage";
import { RulesPage } from "./pages/RulesPage";
import { SettingsPage } from "./pages/SettingsPage";
import { TasksPage } from "./pages/TasksPage";
import type {
  Account,
  AppSettings,
  DashboardSummary,
  LogDrawerMode,
  NavKey,
  PostDateRange,
  PostFilter,
  Rule,
  RunnerStatus,
  ScrapedPost,
  Task,
  TasksPageTab,
} from "./types";
import { EMPTY_DASHBOARD_SUMMARY } from "./utils/dashboardStats";
import { formatError } from "./utils/error";

export default function App() {
  const [nav, setNav] = useState<NavKey>("dashboard");
  const [tasksTab, setTasksTab] = useState<TasksPageTab>(TASKS_PAGE_TAB.LIST);
  const [accounts, setAccounts] = useState<Account[]>([]);
  const [rules, setRules] = useState<Rule[]>([]);
  const [tasks, setTasks] = useState<Task[]>([]);
  const [posts, setPosts] = useState<ScrapedPost[]>([]);
  const [postLimit, setPostLimit] = useState(POSTS_PAGE_SIZE);
  const [postFilter, setPostFilter] = useState<PostFilter>("all");
  const [dashboardRange, setDashboardRange] = useState<PostDateRange>(POST_DATE_RANGE.LAST_7D);
  const [dashboardSummary, setDashboardSummary] =
    useState<DashboardSummary>(EMPTY_DASHBOARD_SUMMARY);
  const [settings, setSettings] = useState<AppSettings>(DEFAULT_SETTINGS);
  const [runnerStatus, setRunnerStatus] = useState<RunnerStatus>(EMPTY_RUNNER_STATUS);

  const postLimitRef = useRef(postLimit);
  postLimitRef.current = postLimit;
  const dashboardRangeRef = useRef(dashboardRange);
  dashboardRangeRef.current = dashboardRange;
  const refreshTimerRef = useRef<number | null>(null);

  const pendingCount = dashboardSummary.total_pending_all;

  const { toast, notify } = useToast();
  const activeTheme = useTheme(settings.theme);
  const [logDrawerMode, setLogDrawerMode] = usePersistedState<LogDrawerMode>(
    STORAGE_KEYS.LOG_DRAWER_MODE,
    LOG_DRAWER_MODE.COLLAPSED,
    VALID_LOG_DRAWER_MODES
  );
  const { logs, clearLogs } = useActivityLogs(() => {
    setLogDrawerMode((prev) =>
      prev === LOG_DRAWER_MODE.COLLAPSED ? LOG_DRAWER_MODE.NORMAL : prev
    );
  });

  const refreshPosts = useCallback(async (limitOverride?: number) => {
    const limit = limitOverride ?? postLimitRef.current;
    const [allPosts, summary] = await Promise.all([
      api.listPosts("all", limit),
      api.getDashboardStats(dashboardRangeRef.current),
    ]);
    setPosts(allPosts);
    setDashboardSummary(summary);
  }, []);

  const refreshAccounts = useCallback(async () => {
    setAccounts(await api.listAccounts());
  }, []);

  const refreshRules = useCallback(async () => {
    setRules(await api.listRules());
  }, []);

  const refreshTasks = useCallback(async () => {
    setTasks(await api.listTasks());
  }, []);

  const refreshAll = useCallback(async () => {
    const limit = postLimitRef.current;
    const range = dashboardRangeRef.current;
    const [accs, rls, tks, pst, summary, st, runSt] = await Promise.all([
      api.listAccounts(),
      api.listRules(),
      api.listTasks(),
      api.listPosts("all", limit),
      api.getDashboardStats(range),
      api.getSettings(),
      api.getRunnerStatus(),
    ]);
    setAccounts(accs);
    setRules(rls);
    setTasks(tks);
    setPosts(pst);
    setDashboardSummary(summary);
    setSettings(st);
    setRunnerStatus(runSt);
  }, []);

  useEffect(() => {
    refreshAll().catch((err) => notify(`Lỗi tải dữ liệu: ${formatError(err)}`));
  }, [refreshAll, notify]);

  useEffect(() => {
    return () => {
      if (refreshTimerRef.current !== null) {
        window.clearTimeout(refreshTimerRef.current);
      }
    };
  }, []);

  useTauriEvent(api.onRunnerStatus, setRunnerStatus);
  useTauriEvent(api.onDataUpdated, () => {
    if (refreshTimerRef.current !== null) {
      window.clearTimeout(refreshTimerRef.current);
    }
    refreshTimerRef.current = window.setTimeout(() => {
      refreshTimerRef.current = null;
      refreshAll().catch(() => {});
    }, DATA_UPDATED_DEBOUNCE_MS);
  });

  const handleDashboardRangeChange = useCallback(
    (nextRange: PostDateRange) => {
      setDashboardRange(nextRange);
      dashboardRangeRef.current = nextRange;
      api
        .getDashboardStats(nextRange)
        .then(setDashboardSummary)
        .catch((err) => notify(`Lỗi tải thống kê: ${formatError(err)}`));
    },
    [notify]
  );

  const handleLoadMorePosts = useCallback(() => {
    const nextLimit = postLimitRef.current + POSTS_PAGE_SIZE;
    setPostLimit(nextLimit);
    postLimitRef.current = nextLimit;
    refreshPosts(nextLimit).catch((err) => notify(`Lỗi tải thêm bài viết: ${formatError(err)}`));
  }, [refreshPosts, notify]);

  const switchTheme = useCallback(
    async (theme: "light" | "dark") => {
      const next = { ...settings, theme };
      setSettings(next);
      try {
        await api.saveSettings(next);
      } catch {
        // ignore
      }
    },
    [settings]
  );

  const handleStopRunning = useCallback(async () => {
    try {
      await api.stopRunningTask();
      notify("Đã gửi lệnh dừng phiên đang chạy");
    } catch (err) {
      notify(`Không thể dừng: ${formatError(err)}`);
    }
  }, [notify]);

  const handleRemoveQueuedTask = useCallback(
    async (taskId: number) => {
      try {
        const removed = await api.removeQueuedTask(taskId);
        if (removed) {
          notify("Đã bỏ nhiệm vụ khỏi hàng đợi");
        }
      } catch (err) {
        notify(`Không thể bỏ khỏi hàng đợi: ${formatError(err)}`);
      }
    },
    [notify]
  );

  const handleClearTaskQueue = useCallback(async () => {
    try {
      const count = await api.clearTaskQueue();
      if (count > 0) {
        notify(`Đã xóa ${count} nhiệm vụ khỏi hàng đợi`);
      }
    } catch (err) {
      notify(`Không thể xóa hàng đợi: ${formatError(err)}`);
    }
  }, [notify]);

  const handleSelectNav = useCallback((nextNav: NavKey) => {
    if (nextNav === "tasks") {
      setTasksTab(TASKS_PAGE_TAB.LIST);
    }
    setNav(nextNav);
  }, []);

  const openTasksQueue = useCallback(() => {
    setTasksTab(TASKS_PAGE_TAB.QUEUE);
    setNav("tasks");
  }, []);

  return (
    <div className="app-shell">
      <Sidebar
        nav={nav}
        onSelectNav={handleSelectNav}
        pendingCount={pendingCount}
        activeTheme={activeTheme}
        onSwitchTheme={switchTheme}
      />

      <div className="main-area">
        <Topbar
          title={NAV_TITLES[nav]}
          runnerStatus={runnerStatus}
          onStopRunning={handleStopRunning}
          onOpenTasks={openTasksQueue}
        />

        <main className="page-scroll">
          {nav === "dashboard" && (
            <DashboardPage
              summary={dashboardSummary}
              dateRange={dashboardRange}
              onDateRangeChange={handleDashboardRangeChange}
              hasAccounts={accounts.length > 0}
              tasks={tasks}
              rules={rules}
              runnerStatus={runnerStatus}
              hasActiveAi={settings.ai_profiles.some((p) => p.enabled)}
              onNavigate={handleSelectNav}
              onNavigatePosts={(nextFilter) => {
                setPostFilter(nextFilter);
                setNav("posts");
              }}
              onStopRunning={handleStopRunning}
              onRemoveQueued={handleRemoveQueuedTask}
              onClearQueue={handleClearTaskQueue}
              onOpenTaskQueue={openTasksQueue}
            />
          )}
          {nav === "accounts" && (
            <AccountsPage
              accounts={accounts}
              onRefresh={refreshAccounts}
              onNotify={notify}
            />
          )}
          {nav === "tasks" && (
            <TasksPage
              tasks={tasks}
              posts={posts}
              accounts={accounts}
              rules={rules}
              runnerStatus={runnerStatus}
              activeTab={tasksTab}
              onTabChange={setTasksTab}
              onRefresh={refreshTasks}
              onNotify={notify}
              onStopRunning={handleStopRunning}
              onRemoveQueued={handleRemoveQueuedTask}
              onClearQueue={handleClearTaskQueue}
            />
          )}
          {nav === "rules" && (
            <RulesPage rules={rules} onRefresh={refreshRules} onNotify={notify} />
          )}
          {nav === "posts" && (
            <PostsPage
              posts={posts}
              tasks={tasks}
              accounts={accounts}
              rules={rules}
              runnerStatus={runnerStatus}
              filter={postFilter}
              onFilterChange={setPostFilter}
              hasMore={posts.length >= postLimit}
              onLoadMore={handleLoadMorePosts}
              onRefresh={() => refreshPosts()}
              onNotify={notify}
            />
          )}
          {nav === "ai" && (
            <AiSettingsPage
              settings={settings}
              onSaved={(s) => setSettings(s)}
              onNotify={notify}
            />
          )}
          {nav === "logs" && (
            <LogsPage logs={logs} tasks={tasks} onClear={clearLogs} onNotify={notify} />
          )}
          {nav === "settings" && (
            <SettingsPage
              settings={settings}
              onSaved={(s) => setSettings(s)}
              onNotify={notify}
            />
          )}
        </main>

        {nav !== "logs" && (
          <LogDrawer
            logs={logs}
            mode={logDrawerMode}
            onModeChange={setLogDrawerMode}
            onClear={clearLogs}
            onOpenFullTab={() => setNav("logs")}
          />
        )}
      </div>

      {toast && <div className="toast">{toast}</div>}
    </div>
  );
}
