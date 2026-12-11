// Which cards the board shows: all, assigned to me, where I am mentioned, where I am only added
// (reporter or watcher), or my own tasks outside Jira.
import { FILTERS, type BoardFilter } from '../../../core/tasks/jira.ts';
import { useT } from '../../../shared/i18n/useT.ts';

interface Props {
  value: BoardFilter;
  counts: Record<BoardFilter, number>;
  onChange: (filter: BoardFilter) => void;
}

export function TasksFilter({ value, counts, onChange }: Props) {
  const t = useT();
  return (
    <div className="tasks-filter" role="group" aria-label={t('tasks.filter')}>
      {FILTERS.map((filter) => (
        <button
          key={filter}
          type="button"
          className={`tasks-chip ${filter} ${filter === value ? 'on' : ''}`}
          aria-pressed={filter === value}
          onClick={() => onChange(filter)}
        >
          {t(`tasks.filter_${filter}`)} <small>{counts[filter]}</small>
        </button>
      ))}
    </div>
  );
}
