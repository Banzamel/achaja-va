// Local-time formats the Today cards share: "HH:MM" and the "YYYY-MM-DD" day Jira due dates use.
const pad = (value: number) => String(value).padStart(2, '0');

export const clockTime = (date: Date) => `${pad(date.getHours())}:${pad(date.getMinutes())}`;

export const isoDay = (date: Date) => `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
