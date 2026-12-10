export interface Capability {
  id: string;
  state: string;
  reason: string;
  source: string;
}
export interface Process {
  pid: number;
  start_time: number;
  identity: string | null;
  can_signal: boolean;
  parent: number | null;
  name: string;
  cpu: number;
  memory: number;
  status: string;
  user: string | null;
  executable: string | null;
}
export interface Snapshot {
  timestamp: number;
  distribution: string;
  kernel: string;
  hostname: string;
  desktop: string;
  session: string;
  cpu_model: string;
  cpu: number;
  cores: number[];
  frequency: number;
  uptime: number;
  memory: Record<string, number>;
  pressure: string;
  swap: string;
  volumes: {
    name: string;
    mount: string;
    filesystem: string;
    total: number;
    available: number;
    removable: boolean;
  }[];
  processes: Process[];
  gpus: {
    model: string | null;
    vendor: string | null;
    usage: number | null;
    total_memory: number | null;
    used_memory: number | null;
  }[];
  sensors: {
    name: string;
    temperature: number | null;
    critical: number | null;
  }[];
  networks: {
    name: string;
    received: number;
    transmitted: number;
    total_received: number;
    total_transmitted: number;
  }[];
  batteries: { name: string; values: Record<string, string> }[];
  hardware: Record<string, string>;
  capabilities: Capability[];
}
export interface Plan {
  id: string;
  root: string;
  created_at: number;
  examined: number;
  estimated_bytes: number;
  risk: string;
  reversible: boolean;
  files: { name: string; bytes: number; allocated: number }[];
}
export interface Task {
  id: string;
  status: string;
  completed_steps: number;
  total_steps: number;
  examined: number;
  warnings: string[];
  result: Record<string, unknown>;
  error: unknown;
}
export interface Settings {
  language: string;
  theme: string;
  accent: string;
  interval_ms: number;
  reduced_motion: boolean;
  expert: boolean;
  retention_days: number;
}
