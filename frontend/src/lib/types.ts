// API types – mirror backend/src/model.rs. Reference: docs/api.md.

export type Kind = "problem" | "positive";
export type Mode = "long_distance" | "regional" | "sbahn" | "subway" | "tram" | "bus" | "other";
export type Reason = "delay" | "cancelled" | "partial_cancellation" | "missed_connection" | "overcrowded" | "other";
export type Alternative =
  | "same_later"
  | "rail_replacement"
  | "other_connection"
  | "taxi"
  | "car"
  | "bicycle"
  | "e_scooter"
  | "walk"
  | "other"
  | "none";
export type CostEffect = "more" | "same" | "less" | "unknown";
export type Tag =
  | "on_time"
  | "connection_worked"
  | "friendly_staff"
  | "helpful_passengers"
  | "good_information"
  | "clean_comfortable"
  | "scenic"
  | "other";
export type FlagReason = "offensive" | "personal_data" | "illegal" | "spam" | "other";
export type LegMode =
  | "long_distance"
  | "regional"
  | "sbahn"
  | "subway"
  | "tram"
  | "bus"
  | "rail_replacement"
  | "taxi"
  | "car"
  | "bicycle"
  | "e_scooter"
  | "walk"
  | "other";
export type LegStatus = "on_time" | "delayed" | "cancelled" | "replaced";
export type Refund = "not_claimed" | "claimed" | "refunded" | "rejected";

export interface Leg {
  mode: LegMode;
  line: string | null;
  from: string | null;
  departure: string | null;
  to: string | null;
  arrival: string | null;
  status: LegStatus | null;
}

export interface Section {
  start: string | null;
  end: string | null;
  legs: Leg[];
}

/** Optional details (V6): door-to-door times and legs. */
export interface Details {
  planned: Section;
  actual: Section;
}

export interface Story {
  id: string;
  kind: Kind;
  created_at: string;
  updated_at: string | null;
  date: string;
  origin: string;
  destination: string;
  mode: Mode;
  line: string | null;
  planned_departure: string | null;
  planned_arrival: string | null;
  actual_arrival: string | null;
  planned_minutes: number | null;
  actual_minutes: number | null;
  delay_minutes: number | null;
  reasons: Reason[];
  alternatives: Alternative[];
  cost_effect: CostEffect | null;
  cost_amount_cents: number | null;
  tags: Tag[];
  comment: string;
  details: Details | null;
  door_planned_minutes: number | null;
  door_actual_minutes: number | null;
  ride_planned_minutes: number | null;
  ride_actual_minutes: number | null;
  wait_planned_minutes: number | null;
  wait_actual_minutes: number | null;
  refund: Refund | null;
}

/** Input for create/update (server validates and computes durations). */
export interface StoryInput {
  kind: Kind;
  date: string;
  origin: string;
  destination: string;
  mode: Mode | "";
  line?: string | null;
  planned_departure?: string | null;
  planned_arrival?: string | null;
  actual_arrival?: string | null;
  reasons?: Reason[];
  alternatives?: Alternative[];
  cost_effect?: CostEffect | null;
  cost_amount_cents?: number | null;
  tags?: Tag[];
  comment?: string;
  details?: Details | null;
  refund?: Refund | null;
}

export interface Page {
  items: Story[];
  next_cursor: string | null;
  /** Number of matches; only on the first page. */
  total?: number;
}

/** Filters shared by the list, the statistics and the PDF report (V2). */
export interface Filter {
  from?: string;
  to?: string;
  place?: string;
  line?: string;
}

export interface Count<K extends string = string> {
  key: K;
  count: number;
}

export interface Comparison {
  stories: number;
  avg_planned: number | null;
  avg_actual: number | null;
}

export interface GroupStats {
  name: string;
  stories: number;
  total_delay: number;
  avg_delay: number | null;
  cancelled: number;
  replaced: number;
  extra_cents: number;
}

export interface MonthStats {
  month: string;
  stories: number;
  total_delay: number;
  avg_delay: number | null;
  cancelled: number;
  extra_cents: number;
}

export interface Records {
  month: string;
  biggest_delay: { id: string; origin: string; destination: string; line: string | null; delay_minutes: number } | null;
  top_place: { name: string; delay_minutes: number; stories: number } | null;
}

/** Response of GET /api/stats (backend/src/report/aggregate.rs). */
export interface Stats {
  problems: number;
  positives: number;
  delay: { stories: number; total_minutes: number; avg_minutes: number | null; median_minutes: number | null; max_minutes: number | null };
  cancelled: number;
  costs: { balance_cents: number; extra_cents: number; refunded_cents: number; claimed_cents: number; not_refunded_cents: number };
  refunds: Count<Refund>[];
  door: Comparison;
  ride: Comparison;
  wait: Comparison;
  reasons: Count<Reason>[];
  alternatives: Count<Alternative>[];
  tags: Count<Tag>[];
  months: MonthStats[];
  places: GroupStats[];
  lines_by_delay: GroupStats[];
  lines_by_cancellation: GroupStats[];
  places_by_cancellation: GroupStats[];
  line_min_mentions: number;
  records: Records;
}

/** Admin moderation list item. */
export interface ModerationItem {
  story: Story;
  hidden: boolean;
  flag_count: number;
  flags: { reason: FlagReason; note: string; created_at: string }[];
}

export interface Challenge {
  algorithm: "SHA-256";
  challenge: string;
  salt: string;
  max_number: number;
  signature: string;
  expires: number;
}

export interface CaptchaSolution {
  salt: string;
  challenge: string;
  signature: string;
  number: number;
}

export interface Operator {
  name: string;
  address: string;
  email: string;
  phone: string;
}

export interface PublicConfig {
  operator: Operator;
}

export interface ApiErrorBody {
  error: string;
  message: string;
  field?: string;
}
