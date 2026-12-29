/* Disable LeakSanitizer at build time (ASan/UBSan stay on); linked into every fuzz binary. */
int __lsan_is_turned_off() { return 1; }
