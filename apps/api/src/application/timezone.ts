export const startOfLocalDay = (instant: Date, timeZone: string): Date => {
  const dateParts = new Intl.DateTimeFormat('en-CA', { timeZone, year: 'numeric', month: '2-digit', day: '2-digit' }).formatToParts(instant);
  const part = (type: Intl.DateTimeFormatPartTypes) => Number(dateParts.find((entry) => entry.type === type)?.value);
  const localMidnightAsUtc = Date.UTC(part('year'), part('month') - 1, part('day'));
  let candidate = localMidnightAsUtc;
  for (let iteration = 0; iteration < 3; iteration += 1) {
    const clockParts = new Intl.DateTimeFormat('en-CA', { timeZone, year: 'numeric', month: '2-digit', day: '2-digit', hour: '2-digit', minute: '2-digit', second: '2-digit', hourCycle: 'h23' }).formatToParts(new Date(candidate));
    const clockPart = (type: Intl.DateTimeFormatPartTypes) => Number(clockParts.find((entry) => entry.type === type)?.value);
    const localClockAsUtc = Date.UTC(clockPart('year'), clockPart('month') - 1, clockPart('day'), clockPart('hour'), clockPart('minute'), clockPart('second'));
    candidate = localMidnightAsUtc - (localClockAsUtc - candidate);
  }
  return new Date(candidate);
};
