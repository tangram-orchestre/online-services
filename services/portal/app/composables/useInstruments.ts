import type { Instrument } from "#hey-api/types.gen";

/**
 * Instruments members can play, shared by every page and dialog (same async
 * data key): updating `allInstruments` after a save updates them everywhere.
 */
export const useInstruments = () => {
  const {
    data: allInstruments,
    refresh,
    status,
  } = getInstruments({ composable: "useAsyncData", key: "getInstruments" });

  /** By name. */
  const instruments = computed<Instrument[]>(() =>
    [...(allInstruments.value ?? [])].sort(compareInstruments),
  );

  return { allInstruments, instruments, refresh, status };
};
