// Imported only for its type, so it never runs.
import { note } from "./log.ts";

export interface Lid { label: string; }

const never: i32 = note("types ran");
