// The small "Meet" / "Teams" / "Zoom" button next to an event that has a video call link; nothing
// for events without one. The click joins the call without opening the event's details.
import { callLink, callName } from '../../../core/today/details.ts';
import { commands } from '../../../platform/index.ts';

export function JoinButton({ link }: { link: string }) {
  const url = callLink(link);
  if (!url) return null;
  return (
    <button
      type="button"
      className="today-join"
      onClick={(e) => {
        e.stopPropagation();
        void commands.openUrl(url);
      }}
    >
      {callName(url)}
    </button>
  );
}
