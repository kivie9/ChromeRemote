import {
  Bot,
  CalendarClock,
  FileText,
  LayoutDashboard,
  Moon,
  Settings,
  SlidersHorizontal,
  Sun,
  Terminal,
  Users,
  type LucideIcon,
} from "lucide-react";
import {
  NAV_GROUP_LABELS,
  NAV_GROUP_ORDER,
  NAV_ITEMS,
} from "../../constants/navigation";
import { THEME_MODE } from "../../constants/statusMaps";
import type { NavKey } from "../../types";

const NAV_ICONS: Record<NavKey, LucideIcon> = {
  dashboard: LayoutDashboard,
  accounts: Users,
  tasks: CalendarClock,
  rules: SlidersHorizontal,
  posts: FileText,
  ai: Bot,
  logs: Terminal,
  settings: Settings,
};

interface SidebarProps {
  nav: NavKey;
  onSelectNav: (nav: NavKey) => void;
  pendingCount: number;
  activeTheme: "light" | "dark";
  onSwitchTheme: (theme: "light" | "dark") => void;
}

export function Sidebar({
  nav,
  onSelectNav,
  pendingCount,
  activeTheme,
  onSwitchTheme,
}: SidebarProps) {
  return (
    <aside className="sidebar">
      <div className="brand">
        <div className="brand-mark">QL</div>
        <div>
          <div className="brand-title">Quản Lý Tài Khoản</div>
          <div className="brand-sub">Chrome Profile • Rust</div>
        </div>
      </div>

      <nav className="nav-list">
        {NAV_GROUP_ORDER.map((groupKey) => {
          const items = NAV_ITEMS.filter((i) => i.group === groupKey);
          return (
            <div key={groupKey} className="nav-group">
              <div className="nav-group-label">{NAV_GROUP_LABELS[groupKey]}</div>
              {items.map((item) => {
                const Icon = NAV_ICONS[item.key];
                return (
                  <button
                    key={item.key}
                    type="button"
                    className={`nav-item ${nav === item.key ? "active" : ""}`}
                    onClick={() => onSelectNav(item.key)}
                  >
                    <Icon size={16} />
                    {item.label}
                    {item.key === "posts" && pendingCount > 0 && (
                      <span className="nav-badge">{pendingCount}</span>
                    )}
                  </button>
                );
              })}
            </div>
          );
        })}
      </nav>

      <div className="sidebar-footer">
        <div className="theme-toggle">
          <button
            type="button"
            className={`theme-btn ${activeTheme === THEME_MODE.LIGHT ? "active" : ""}`}
            onClick={() => onSwitchTheme(THEME_MODE.LIGHT)}
          >
            <Sun size={13} />
            Sáng
          </button>
          <button
            type="button"
            className={`theme-btn ${activeTheme === THEME_MODE.DARK ? "active" : ""}`}
            onClick={() => onSwitchTheme(THEME_MODE.DARK)}
          >
            <Moon size={13} />
            Tối
          </button>
        </div>
      </div>
    </aside>
  );
}
