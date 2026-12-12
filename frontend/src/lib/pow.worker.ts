/// <reference lib="webworker" />
import { searchRange, type PowTask } from "./pow";

self.onmessage = (event: MessageEvent<PowTask>) => {
  const task = event.data;
  const number = searchRange(task, 0, task.max_number);
  self.postMessage({ number });
};
