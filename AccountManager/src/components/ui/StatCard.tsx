import type { ReactNode } from "react";

interface StatCardProps {
  label: string;
  value: ReactNode;
  compact?: boolean;
}

export function StatCard({ label, value, compact = false }: StatCardProps) {
  return (
    <div className="stat-card">
      <div className="stat-label">{label}</div>
      <div className={`stat-value ${compact ? "stat-value-compact" : ""}`}>{value}</div>
    </div>
  );
}
