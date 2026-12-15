# Tasks 186: Public Layout & Complex-Table Accuracy Benchmarks

- [x] Create `specs/186-v012-accuracy-benchmarks/spec.md` and `tasks.md`
- [x] Write `paperpilot-py/tests/test_accuracy_benchmarks.py` (RED)
- [x] Implement `paperpilot-py/benchmarks/run_accuracy_benchmarks.py` with deterministic PDF fixture builder and accuracy metrics (GREEN)
- [x] Run `run_accuracy_benchmarks.py` and record exact observed numbers in `paperpilot-py/BENCHMARKS.md` (`## Accuracy Benchmarks`)
- [x] Run `pytest paperpilot-py/tests/test_accuracy_benchmarks.py` and verify all tests pass
- [ ] Run `graphify-rs build .`, commit & push to `feature/v0.12.0` (excluding `.so` binaries)
