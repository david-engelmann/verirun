"""Typed Python SDK and CLI wrapper for ``verirun``."""

from __future__ import annotations

from dataclasses import dataclass
import heapq
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import sysconfig
import tempfile
import textwrap
from types import MappingProxyType
from typing import Any, Mapping, Sequence, overload

__all__ = [
    "__version__",
    "ArtifactSummary",
    "AttestResult",
    "BundleVerifyResult",
    "DiffFieldChanges",
    "DiffResult",
    "ExplainResult",
    "ExplainTask",
    "ExportResult",
    "ExtractResult",
    "ExtractedFileSummary",
    "GcResult",
    "GraphEdge",
    "GraphResult",
    "ImportResult",
    "LogsResult",
    "ManifestSummary",
    "PinResult",
    "PipelineBuilder",
    "RunEvent",
    "RunResult",
    "TaskDiffSummary",
    "TaskFailure",
    "TaskRecordSummary",
    "TaskSpec",
    "TaskSummary",
    "VerifyResult",
    "VerirunError",
    "attest",
    "completions",
    "diff",
    "explain",
    "export_bundle",
    "extract",
    "find_binary",
    "gc",
    "graph",
    "import_bundle",
    "pin",
    "read_artifact",
    "read_blob",
    "read_logs",
    "run",
    "run_tasks",
    "show",
    "unpin",
    "verify",
    "verify_bundle",
    "version",
]

__version__ = "0.4.0"

PathInput = str | os.PathLike[str]

_MAX_SAFE_INTEGER = 9_007_199_254_740_991
_MAX_U64 = 18_446_744_073_709_551_615
_RESERVED_ENV_KEYS = frozenset(
    {"PATH", "HOME", "TMPDIR", "TZ", "LC_ALL", "SOURCE_DATE_EPOCH"}
)


# Measured corrections to the fold below. The two runtimes'
# Unicode tables skew by version: a character whose case
# mapping a Python's table predates folds to identity here
# while the pinned toolchain folds it to its case partner.
# Probing every supported Python (3.10 through 3.14, Unicode
# 13.0 through 16.0) against the core fold found 115 such
# characters, every one of them one-way, and this table is
# their union, so the fold consults it first and the mirror
# agrees with the core fold on every measured codepoint
# whatever table the running Python carries. Both test
# suites pin the same entries from their sides, the SDK
# suite against a literal second writing of this table and
# the core suite against the live fold. Regenerate all
# three writings by the same probe when the toolchain pin
# or the Python floor moves.
_FOLD_CORRECTIONS = {
    "\u1c89": "\u1c8a",
    "\u2c2f": "\u2c5f",
    "\ua7c0": "\ua7c1",
    "\ua7cb": "\u0264",
    "\ua7cc": "\ua7cd",
    "\ua7ce": "\ua7cf",
    "\ua7d0": "\ua7d1",
    "\ua7d2": "\ua7d3",
    "\ua7d4": "\ua7d5",
    "\ua7d6": "\ua7d7",
    "\ua7d8": "\ua7d9",
    "\ua7da": "\ua7db",
    "\ua7dc": "\u019b",
    "\ua7dd": "\u0277",
    "\ua7e2": "\u027c",
    "\uab6c": "\uab4b",
    "\uab6d": "\uab4c",
    "\U00010570": "\U00010597",
    "\U00010571": "\U00010598",
    "\U00010572": "\U00010599",
    "\U00010573": "\U0001059a",
    "\U00010574": "\U0001059b",
    "\U00010575": "\U0001059c",
    "\U00010576": "\U0001059d",
    "\U00010577": "\U0001059e",
    "\U00010578": "\U0001059f",
    "\U00010579": "\U000105a0",
    "\U0001057a": "\U000105a1",
    "\U0001057c": "\U000105a3",
    "\U0001057d": "\U000105a4",
    "\U0001057e": "\U000105a5",
    "\U0001057f": "\U000105a6",
    "\U00010580": "\U000105a7",
    "\U00010581": "\U000105a8",
    "\U00010582": "\U000105a9",
    "\U00010583": "\U000105aa",
    "\U00010584": "\U000105ab",
    "\U00010585": "\U000105ac",
    "\U00010586": "\U000105ad",
    "\U00010587": "\U000105ae",
    "\U00010588": "\U000105af",
    "\U00010589": "\U000105b0",
    "\U0001058a": "\U000105b1",
    "\U0001058c": "\U000105b3",
    "\U0001058d": "\U000105b4",
    "\U0001058e": "\U000105b5",
    "\U0001058f": "\U000105b6",
    "\U00010590": "\U000105b7",
    "\U00010591": "\U000105b8",
    "\U00010592": "\U000105b9",
    "\U00010594": "\U000105bb",
    "\U00010595": "\U000105bc",
    "\U00010d50": "\U00010d70",
    "\U00010d51": "\U00010d71",
    "\U00010d52": "\U00010d72",
    "\U00010d53": "\U00010d73",
    "\U00010d54": "\U00010d74",
    "\U00010d55": "\U00010d75",
    "\U00010d56": "\U00010d76",
    "\U00010d57": "\U00010d77",
    "\U00010d58": "\U00010d78",
    "\U00010d59": "\U00010d79",
    "\U00010d5a": "\U00010d7a",
    "\U00010d5b": "\U00010d7b",
    "\U00010d5c": "\U00010d7c",
    "\U00010d5d": "\U00010d7d",
    "\U00010d5e": "\U00010d7e",
    "\U00010d5f": "\U00010d7f",
    "\U00010d60": "\U00010d80",
    "\U00010d61": "\U00010d81",
    "\U00010d62": "\U00010d82",
    "\U00010d63": "\U00010d83",
    "\U00010d64": "\U00010d84",
    "\U00010d65": "\U00010d85",
    "\U00016ea0": "\U00016ebb",
    "\U00016ea1": "\U00016ebc",
    "\U00016ea2": "\U00016ebd",
    "\U00016ea3": "\U00016ebe",
    "\U00016ea4": "\U00016ebf",
    "\U00016ea5": "\U00016ec0",
    "\U00016ea6": "\U00016ec1",
    "\U00016ea7": "\U00016ec2",
    "\U00016ea8": "\U00016ec3",
    "\U00016ea9": "\U00016ec4",
    "\U00016eaa": "\U00016ec5",
    "\U00016eab": "\U00016ec6",
    "\U00016eac": "\U00016ec7",
    "\U00016ead": "\U00016ec8",
    "\U00016eae": "\U00016ec9",
    "\U00016eaf": "\U00016eca",
    "\U00016eb0": "\U00016ecb",
    "\U00016eb1": "\U00016ecc",
    "\U00016eb2": "\U00016ecd",
    "\U00016eb3": "\U00016ece",
    "\U00016eb4": "\U00016ecf",
    "\U00016eb5": "\U00016ed0",
    "\U00016eb6": "\U00016ed1",
    "\U00016eb7": "\U00016ed2",
    "\U00016eb8": "\U00016ed3",
    "\U0001df40": "\U0001df41",
    "\U0001df48": "\U0001df49",
    "\U0001df4a": "\U0001df4b",
    "\U0001df4d": "\U0001df4e",
    "\U0001df51": "\U0001df52",
    "\U0001df68": "\U0001df69",
    "\U0001df6a": "\U0001df6b",
    "\U0001df6c": "\U0001df6d",
    "\U0001df6e": "\U0001df6f",
    "\U0001df72": "\U0001df73",
    "\U0001df74": "\U0001df75",
    "\U0001df76": "\U0001df77",
    "\U0001df78": "\U0001df79",
    "\U0001df7a": "\U0001df7b",
    "\U0001df7c": "\U0001df7d",
    "\U0001df7e": "\U0001df7f"
}


def _case_folded(text: str) -> str:
    """The lowercase form of each character's upcase form.

    Mirrors the CLI's collision folding in verirun-core. Each
    character maps to the lowercase form of its upcase form
    where that form is a single character, and to its own
    lowercase form where it is not, so a pair the NTFS upcase
    table maps to one capital folds together here as well,
    the micro sign against mu among them. Where a running
    Python's Unicode table predates a character's case
    mapping, the measured corrections above supply the core
    fold, so the mirror and the CLI fold together on every
    measured codepoint.
    """
    folded = []
    for ch in text:
        corrected = _FOLD_CORRECTIONS.get(ch)
        if corrected is not None:
            folded.append(corrected)
            continue
        up = ch.upper()
        base = up if len(up) == 1 else ch
        folded.append(base.lower())
    return "".join(folded)


def _win32_stripped(text: str) -> str:
    """The path with trailing spaces and dots stripped per component.

    Mirrors the CLI's Win32-stripped form. Win32 strips those
    characters from each path component when it opens a file.
    """
    return "/".join(part.rstrip(" .") for part in text.split("/"))


def _is_reserved_env_key(key: str) -> bool:
    """Whether an env key names a reserved key, under the case fold.

    Mirrors the CLI's comparison, which runs through the same
    fold as its path collision checks. Environment lookup on
    Windows is case-insensitive under the NTFS upcase table as
    well, so a declared Path is refused as PATH and a key
    spelled with a long s is refused as the fixed key it
    resembles.
    """
    return _case_folded(key) in _RESERVED_ENV_KEYS_FOLDED


_RESERVED_ENV_KEYS_FOLDED = frozenset(
    _case_folded(name) for name in _RESERVED_ENV_KEYS
)
_TASK_FIELDS = frozenset(
    {
        "task_id",
        "executable",
        "args",
        "env",
        "inputs",
        "outputs",
        "depends_on",
        "timeout_ms",
    }
)
_EMPTY_ENV: Mapping[str, str] = MappingProxyType({})
_UNSET = object()


class VerirunError(RuntimeError):
    """Raised on integrity failures (exit 2), invalid inputs (exit 3), or task failures."""

    def __init__(
        self,
        message: str,
        *,
        exit_code: int,
        kind: str | None = None,
        payload: dict[str, Any] | None = None,
    ) -> None:
        super().__init__(message)
        self.exit_code = exit_code
        self.kind = kind
        self.payload = payload or {}


def _invalid_spec(message: str) -> VerirunError:
    return VerirunError(message, exit_code=3, kind="invalid_spec")


def _normalize_str_tuple(value: Any, field_name: str) -> tuple[str, ...]:
    if isinstance(value, (str, bytes, bytearray)) or not isinstance(value, Sequence):
        raise _invalid_spec(f"{field_name!r} must be a sequence of strings")
    items: list[str] = []
    for item in value:
        if not isinstance(item, str):
            raise _invalid_spec(f"{field_name!r} items must be strings")
        items.append(item)
    return tuple(items)


def _normalize_env_mapping(value: Any) -> Mapping[str, str]:
    if value is None:
        return _EMPTY_ENV
    if not isinstance(value, Mapping):
        raise _invalid_spec("'env' must be a mapping of string keys to string values")
    pairs: dict[str, str] = {}
    for key, val in value.items():
        if not isinstance(key, str) or not isinstance(val, str):
            raise _invalid_spec("'env' keys and values must be strings")
        pairs[key] = val
    if not pairs:
        return _EMPTY_ENV
    return MappingProxyType(dict(sorted(pairs.items())))


def _validate_relative_path(raw: str, *, task_id: str, field_name: str) -> str:
    """Validate a declared path and return its normalized form.

    Mirrors the CLI's path rules in verirun-core. Dot components
    and empty components are normalized away, so spellings such
    as ./seed.txt, dir//file.txt, and dir/ name the same path
    here as they do at the CLI.
    """
    if not raw:
        raise _invalid_spec(f"task {task_id!r} {field_name} path must not be empty")
    if raw.startswith("/") or (
        len(raw) >= 2 and raw[0].isascii() and raw[0].isalpha() and raw[1] == ":"
    ):
        raise _invalid_spec(
            f"task {task_id!r} {field_name} path {raw!r} must be relative"
        )
    if "\\" in raw:
        raise _invalid_spec(
            f"task {task_id!r} {field_name} path {raw!r} must not contain backslashes"
        )
    parts: list[str] = []
    for part in raw.split("/"):
        if part == "..":
            raise _invalid_spec(
                f"task {task_id!r} {field_name} path {raw!r} contains unsafe component {part!r}"
            )
        if part in {"", "."}:
            continue
        if all(char in {" ", "."} for char in part):
            raise _invalid_spec(
                f"task {task_id!r} {field_name} path {raw!r} contains a component "
                f"made only of spaces and dots {part!r}"
            )
        parts.append(part)
    if not parts:
        raise _invalid_spec(f"task {task_id!r} {field_name} path must not be empty")
    return "/".join(parts)


@dataclass(frozen=True, init=False, slots=True)
class TaskSpec:
    """Declarative specification for one deterministic task in a run graph."""

    task_id: str
    executable: str
    args: tuple[str, ...] = ()
    env: Mapping[str, str] = _EMPTY_ENV
    inputs: tuple[str, ...] = ()
    outputs: tuple[str, ...] = ()
    depends_on: tuple[str, ...] = ()
    timeout_ms: int | None = None

    def __init__(
        self,
        task_id: str,
        executable: str,
        args: Sequence[str] = (),
        env: Mapping[str, str] | None = None,
        inputs: Sequence[str] = (),
        outputs: Sequence[str] = (),
        depends_on: Sequence[str] = (),
        timeout_ms: int | None = None,
    ) -> None:
        if not isinstance(task_id, str):
            raise _invalid_spec("'task_id' must be a string")
        if not isinstance(executable, str):
            raise _invalid_spec("'executable' must be a string")
        if timeout_ms is not None and (
            isinstance(timeout_ms, bool) or not isinstance(timeout_ms, int)
        ):
            raise _invalid_spec("'timeout_ms' must be an integer of at least 1")
        if timeout_ms is not None and not 1 <= timeout_ms <= _MAX_SAFE_INTEGER:
            raise _invalid_spec(
                f"'timeout_ms' must be between 1 and {_MAX_SAFE_INTEGER}"
            )
        object.__setattr__(self, "task_id", task_id)
        object.__setattr__(self, "executable", executable)
        object.__setattr__(self, "args", _normalize_str_tuple(args, "args"))
        object.__setattr__(self, "env", _normalize_env_mapping(env))
        object.__setattr__(self, "inputs", _normalize_str_tuple(inputs, "inputs"))
        object.__setattr__(self, "outputs", _normalize_str_tuple(outputs, "outputs"))
        object.__setattr__(
            self, "depends_on", _normalize_str_tuple(depends_on, "depends_on")
        )
        object.__setattr__(self, "timeout_ms", timeout_ms)

    def to_dict(self) -> dict[str, Any]:
        """Serialize this task into its ``verirun`` JSON object representation."""
        out: dict[str, Any] = {
            "task_id": self.task_id,
            "executable": self.executable,
            "args": list(self.args),
            "env": dict(self.env),
            "inputs": list(self.inputs),
            "outputs": list(self.outputs),
            "depends_on": list(self.depends_on),
        }
        if self.timeout_ms is not None:
            out["timeout_ms"] = self.timeout_ms
        return out


def _coerce_task_spec(item: TaskSpec | Mapping[str, Any]) -> TaskSpec:
    if isinstance(item, TaskSpec):
        return item
    if isinstance(item, Mapping):
        unknown = [key for key in item if key not in _TASK_FIELDS]
        if unknown:
            raise _invalid_spec(f"unknown task field {unknown[0]!r}")
        if "task_id" not in item:
            raise _invalid_spec("task is missing required field 'task_id'")
        if "executable" not in item:
            raise _invalid_spec("task is missing required field 'executable'")
        return TaskSpec(
            task_id=item["task_id"],
            executable=item["executable"],
            args=item.get("args", ()),
            env=item.get("env"),
            inputs=item.get("inputs", ()),
            outputs=item.get("outputs", ()),
            depends_on=item.get("depends_on", ()),
            timeout_ms=item.get("timeout_ms"),
        )
    raise _invalid_spec("each task must be a TaskSpec or mapping")


class PipelineBuilder:
    """Fluent builder and upfront validator for ``verirun`` task DAG specifications."""

    def __init__(
        self, tasks: Sequence[TaskSpec | Mapping[str, Any]] = ()
    ) -> None:
        if isinstance(tasks, (str, bytes, bytearray, Mapping)) or not isinstance(
            tasks, Sequence
        ):
            raise _invalid_spec("'tasks' must be a sequence of TaskSpec or mappings")
        self._tasks: list[TaskSpec] = [_coerce_task_spec(item) for item in tasks]

    @property
    def tasks(self) -> tuple[TaskSpec, ...]:
        """Return the tasks added so far in declaration order."""
        return tuple(self._tasks)

    @overload
    def add_task(self, task_id: TaskSpec, /) -> PipelineBuilder: ...

    @overload
    def add_task(
        self,
        task_id: str,
        executable: str,
        args: Sequence[str] = (),
        env: Mapping[str, str] | None = None,
        inputs: Sequence[str] = (),
        outputs: Sequence[str] = (),
        depends_on: Sequence[str] = (),
        timeout_ms: int | None = None,
    ) -> PipelineBuilder: ...

    def add_task(
        self,
        task_id: TaskSpec | Mapping[str, Any] | str,
        executable: str | object = _UNSET,
        args: Sequence[str] | object = _UNSET,
        env: Mapping[str, str] | None | object = _UNSET,
        inputs: Sequence[str] | object = _UNSET,
        outputs: Sequence[str] | object = _UNSET,
        depends_on: Sequence[str] | object = _UNSET,
        timeout_ms: int | None | object = _UNSET,
    ) -> PipelineBuilder:
        """Append a task via ``TaskSpec`` or field arguments and return ``self``."""
        extras = (executable, args, env, inputs, outputs, depends_on, timeout_ms)
        if isinstance(task_id, (TaskSpec, Mapping)):
            if any(val is not _UNSET for val in extras):
                raise _invalid_spec(
                    "cannot pass field arguments alongside a TaskSpec or mapping"
                )
            self._tasks.append(_coerce_task_spec(task_id))
            return self

        if executable is _UNSET or not isinstance(executable, str):
            raise _invalid_spec("'executable' must be a string")
        spec = TaskSpec(
            task_id=task_id,
            executable=executable,
            args=() if args is _UNSET else args,  # type: ignore[arg-type]
            env=None if env is _UNSET else env,  # type: ignore[arg-type]
            inputs=() if inputs is _UNSET else inputs,  # type: ignore[arg-type]
            outputs=() if outputs is _UNSET else outputs,  # type: ignore[arg-type]
            depends_on=() if depends_on is _UNSET else depends_on,  # type: ignore[arg-type]
            timeout_ms=None if timeout_ms is _UNSET else timeout_ms,  # type: ignore[arg-type]
        )
        self._tasks.append(spec)
        return self

    def infer_dependencies(self) -> PipelineBuilder:
        """Populate ``depends_on`` edges automatically from producer ``outputs`` matching consumer ``inputs``."""
        output_owners: dict[str, str] = {}
        for task in self._tasks:
            for raw_out in task.outputs:
                try:
                    norm_out = _validate_relative_path(
                        raw_out, task_id=task.task_id, field_name="output"
                    )
                except VerirunError:
                    continue
                output_owners.setdefault(norm_out, task.task_id)

        updated: list[TaskSpec] = []
        for task in self._tasks:
            deps = set(task.depends_on)
            for raw_in in task.inputs:
                try:
                    norm_in = _validate_relative_path(
                        raw_in, task_id=task.task_id, field_name="input"
                    )
                except VerirunError:
                    continue
                producer = output_owners.get(norm_in)
                if producer is not None and producer != task.task_id:
                    deps.add(producer)
            updated.append(
                TaskSpec(
                    task_id=task.task_id,
                    executable=task.executable,
                    args=task.args,
                    env=task.env,
                    inputs=task.inputs,
                    outputs=task.outputs,
                    depends_on=tuple(sorted(deps)),
                    timeout_ms=task.timeout_ms,
                )
            )
        self._tasks = updated
        return self

    def add_python_script(
        self,
        task_id: str,
        code: str,
        *,
        inputs: Sequence[str] = (),
        outputs: Sequence[str] = (),
        depends_on: Sequence[str] = (),
        env: Mapping[str, str] | None = None,
        timeout_ms: int | None = None,
        python_executable: str | None = None,
        auto_depends: bool = True,
    ) -> PipelineBuilder:
        """Append an isolated ``python -I -B -c`` task and return ``self``.

        When ``auto_depends`` is True (default), declared ``inputs`` matching
        earlier tasks' declared ``outputs`` are wired into ``depends_on``
        automatically alongside any explicit ``depends_on`` entries.
        """
        if not isinstance(code, str) or not code.strip():
            raise _invalid_spec(f"task {task_id!r} python script must not be blank")
        exe = (
            python_executable
            if python_executable is not None
            else ("python" if os.name == "nt" else "python3")
        )
        script = textwrap.dedent(code).lstrip("\n")
        self.add_task(
            task_id=task_id,
            executable=exe,
            args=("-I", "-B", "-c", script),
            env=env,
            inputs=inputs,
            outputs=outputs,
            depends_on=depends_on,
            timeout_ms=timeout_ms,
        )
        if auto_depends:
            self.infer_dependencies()
        return self

    def validate(self) -> tuple[str, ...]:
        """Validate the task graph upfront and return deterministic topological order."""
        if not self._tasks:
            raise _invalid_spec("pipeline must contain at least one task")

        seen_ids: set[str] = set()
        folded_ids: dict[str, str] = {}
        stripped_ids: dict[str, str] = {}
        for task in self._tasks:
            tid = task.task_id
            if (
                not tid.strip()
                or tid in {".", ".."}
                or "/" in tid
                or "\\" in tid
                or _win32_stripped(tid) == ""
            ):
                raise _invalid_spec(
                    f"invalid task_id {tid!r}: must be a non-blank single path component"
                )
            if tid in seen_ids:
                raise _invalid_spec(f"duplicate task_id {tid!r}")
            seen_ids.add(tid)
            folded = _case_folded(tid)
            if folded in folded_ids:
                raise _invalid_spec(
                    f"task_id {tid!r} differs only in letter case from task_id {folded_ids[folded]!r}"
                )
            folded_ids[folded] = tid
            stripped = _case_folded(_win32_stripped(tid))
            if stripped in stripped_ids:
                raise _invalid_spec(
                    f"task_id {tid!r} and task_id {stripped_ids[stripped]!r} "
                    "name the same directory on Windows, where trailing "
                    "spaces and dots are stripped"
                )
            stripped_ids[stripped] = tid

            if not task.executable.strip():
                raise _invalid_spec(f"task {tid!r} executable must not be blank")

            if "/" in task.executable or "\\" in task.executable:
                _validate_relative_path(
                    task.executable, task_id=tid, field_name="executable"
                )
            if task.timeout_ms is not None and (
                task.timeout_ms < 1 or task.timeout_ms > _MAX_SAFE_INTEGER
            ):
                raise _invalid_spec(
                    f"task {tid!r} timeout_ms must be between 1 and {_MAX_SAFE_INTEGER}"
                )

            for key in task.env:
                if not key.strip():
                    raise _invalid_spec(f"task {tid!r} env key must not be blank")
                if _is_reserved_env_key(key):
                    raise _invalid_spec(
                        f"task {tid!r} env declares reserved key {key!r}"
                    )

        for task in self._tasks:
            for dep in task.depends_on:
                if dep == task.task_id:
                    raise _invalid_spec(
                        f"task {task.task_id!r} cannot depend on itself"
                    )
                if dep not in seen_ids:
                    raise _invalid_spec(
                        f"task {task.task_id!r} depends on unknown task {dep!r}"
                    )

        output_owners: dict[str, str] = {}
        folded_output_owners: dict[str, tuple[str, str]] = {}
        stripped_output_owners: dict[str, tuple[str, str]] = {}
        for task in self._tasks:
            seen_inputs: set[str] = set()
            folded_inputs: dict[str, str] = {}
            stripped_inputs: dict[str, str] = {}
            for raw_in in task.inputs:
                norm_in = _validate_relative_path(
                    raw_in, task_id=task.task_id, field_name="input"
                )
                if norm_in in seen_inputs:
                    raise _invalid_spec(
                        f"task {task.task_id!r} declares duplicate input {norm_in!r}"
                    )
                seen_inputs.add(norm_in)
                folded_in = _case_folded(norm_in)
                if folded_in in folded_inputs:
                    raise _invalid_spec(
                        f"task {task.task_id!r} input {norm_in!r} differs "
                        f"only in letter case from input {folded_inputs[folded_in]!r}"
                    )
                folded_inputs[folded_in] = norm_in
                stripped_in = _case_folded(_win32_stripped(norm_in))
                if stripped_in in stripped_inputs:
                    raise _invalid_spec(
                        f"task {task.task_id!r} input {norm_in!r} and input "
                        f"{stripped_inputs[stripped_in]!r} name the same file "
                        "on Windows, where trailing spaces and dots are stripped"
                    )
                stripped_inputs[stripped_in] = norm_in

            for raw_out in task.outputs:
                norm_out = _validate_relative_path(
                    raw_out, task_id=task.task_id, field_name="output"
                )
                if norm_out in output_owners:
                    first_owner = output_owners[norm_out]
                    raise _invalid_spec(
                        f"output path {norm_out!r} collides between {first_owner!r} and {task.task_id!r}"
                    )
                output_owners[norm_out] = task.task_id
                folded_out = _case_folded(norm_out)
                if folded_out in folded_output_owners:
                    first_path, first_owner = folded_output_owners[folded_out]
                    raise _invalid_spec(
                        f"output path {norm_out!r} differs only in letter "
                        f"case from output path {first_path!r} claimed by {first_owner!r}"
                    )
                folded_output_owners[folded_out] = (norm_out, task.task_id)
                stripped_out = _case_folded(_win32_stripped(norm_out))
                if stripped_out in stripped_output_owners:
                    first_path, first_owner = stripped_output_owners[stripped_out]
                    raise _invalid_spec(
                        f"output path {norm_out!r} and output path "
                        f"{first_path!r} claimed by {first_owner!r} name the "
                        "same file on Windows, where trailing spaces and "
                        "dots are stripped"
                    )
                stripped_output_owners[stripped_out] = (norm_out, task.task_id)

        deps_by_id = {
            task.task_id: sorted(set(task.depends_on)) for task in self._tasks
        }
        indegree = {tid: len(deps) for tid, deps in deps_by_id.items()}
        dependents: dict[str, list[str]] = {tid: [] for tid in deps_by_id}
        for tid, deps in deps_by_id.items():
            for dep in deps:
                dependents[dep].append(tid)

        ready = [tid for tid, deg in indegree.items() if deg == 0]
        heapq.heapify(ready)
        order: list[str] = []
        while ready:
            current = heapq.heappop(ready)
            order.append(current)
            for child in dependents[current]:
                indegree[child] -= 1
                if indegree[child] == 0:
                    heapq.heappush(ready, child)

        if len(order) != len(self._tasks):
            remnants = sorted(tid for tid, deg in indegree.items() if deg > 0)
            raise _invalid_spec(
                f"dependency cycle detected among tasks: {', '.join(remnants)}"
            )

        return tuple(order)

    def to_dict(self) -> dict[str, Any]:
        """Validate and return the run specification dictionary."""
        self.validate()
        return {"tasks": [task.to_dict() for task in self._tasks]}

    def to_json(self, *, indent: int | None = 2) -> str:
        """Validate and serialize the run specification to JSON text."""
        return json.dumps(self.to_dict(), indent=indent) + "\n"

    def write(self, path: PathInput) -> Path:
        """Validate and write the run specification JSON file to ``path``."""
        payload = self.to_json()
        target = Path(path)
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(payload, encoding="utf-8")
        return target

    def run(
        self,
        *,
        cas: PathInput,
        work: PathInput,
        inputs: Mapping[str, PathInput] | None = None,
        jobs: int | None = None,
        pin_manifest: bool = False,
        seed: int | None = None,
        events: bool = False,
        check: bool = False,
        binary: PathInput | None = None,
    ) -> RunResult:
        """Validate, materialize a temporary spec file, and run via ``verirun``."""
        self.validate()
        with tempfile.TemporaryDirectory(prefix="verirun-spec-") as tmp_dir:
            spec_path = self.write(Path(tmp_dir) / "pipeline.json")
            return run(
                spec_path,
                cas=cas,
                work=work,
                inputs=inputs,
                jobs=jobs,
                pin_manifest=pin_manifest,
                seed=seed,
                events=events,
                check=check,
                binary=binary,
            )

    def explain(
        self,
        *,
        cas: PathInput,
        against: str,
        inputs: Mapping[str, PathInput] | None = None,
        binary: PathInput | None = None,
    ) -> ExplainResult:
        """Validate, materialize a temporary spec file, and run ``verirun explain``."""
        self.validate()
        with tempfile.TemporaryDirectory(prefix="verirun-spec-") as tmp_dir:
            spec_path = self.write(Path(tmp_dir) / "pipeline.json")
            return explain(
                spec_path,
                cas=cas,
                against=against,
                inputs=inputs,
                binary=binary,
            )

    def graph(
        self,
        *,
        fmt: str = "mermaid",
        binary: PathInput | None = None,
    ) -> GraphResult:
        """Validate, materialize a temporary spec file, and run ``verirun graph``."""
        self.validate()
        with tempfile.TemporaryDirectory(prefix="verirun-spec-") as tmp_dir:
            spec_path = self.write(Path(tmp_dir) / "pipeline.json")
            return graph(
                spec_path,
                fmt=fmt,
                binary=binary,
            )


@dataclass(frozen=True, slots=True)
class TaskSummary:
    """Per-task status summary inside ``RunResult``."""

    task_id: str
    status: str
    exit_code: int | None


@dataclass(frozen=True, slots=True)
class TaskFailure:
    """Failure detail emitted for a failed or timed-out task."""

    task_id: str
    detail: str


@dataclass(frozen=True, slots=True)
class RunEvent:
    """One scheduler lifecycle event emitted when ``events=True``."""

    event: str
    task_id: str
    status: str | None = None
    exit_code: int | None = None


@dataclass(frozen=True, slots=True)
class RunResult:
    """Outcome of ``verirun run --json``."""

    manifest: str
    exit_code: int
    pinned: bool
    tasks: tuple[TaskSummary, ...]
    failures: tuple[TaskFailure, ...]
    events: tuple[RunEvent, ...] = ()

    @property
    def passed(self) -> bool:
        """True when every task succeeded or hit a verified cache record."""
        return self.exit_code == 0

    def raise_for_failures(self) -> None:
        """Raise ``VerirunError`` when any task failed or timed out."""
        if not self.passed:
            failed = ", ".join(f"{f.task_id}: {f.detail}" for f in self.failures)
            raise VerirunError(
                f"verirun run failed ({failed or 'task failure'})",
                exit_code=self.exit_code,
            )


@dataclass(frozen=True, slots=True)
class VerifyResult:
    """Outcome of ``verirun verify --json``."""

    manifest: str
    verified: bool
    merkle_root: str


@dataclass(frozen=True, slots=True)
class ArtifactSummary:
    """One verified output artifact inside ``TaskRecordSummary``."""

    path: str
    digest: str
    bytes: int
    executable: bool


@dataclass(frozen=True, slots=True)
class TaskRecordSummary:
    """Full task record returned by ``verirun show --json``."""

    task_id: str
    status: str
    exit_code: int | None
    exec_digest: str
    stdout: str
    stderr: str
    artifacts: tuple[ArtifactSummary, ...]


@dataclass(frozen=True, slots=True)
class ManifestSummary:
    """Verified manifest returned by ``verirun show --json``."""

    manifest: str
    merkle_root: str
    tasks: tuple[TaskRecordSummary, ...]


@dataclass(frozen=True, slots=True)
class DiffFieldChanges:
    """Boolean flags naming which task record fields differed."""

    status: bool
    exit_code: bool
    artifacts: bool
    stdout: bool
    stderr: bool


@dataclass(frozen=True, slots=True)
class TaskDiffSummary:
    """One differing task between two verified manifests."""

    task_id: str
    kind: str
    fields: DiffFieldChanges | None = None
    exec_digest: Mapping[str, Any] | None = None
    status_delta: Mapping[str, Any] | None = None
    artifact_deltas: tuple[Mapping[str, Any], ...] = ()


@dataclass(frozen=True, slots=True)
class DiffResult:
    """Outcome of ``verirun diff --json``."""

    first: str
    second: str
    equivalent: bool
    differences: tuple[TaskDiffSummary, ...]
    exit_code: int


@dataclass(frozen=True, slots=True)
class PinResult:
    """Outcome of ``verirun pin --json`` or ``verirun unpin --json``."""

    manifest: str
    pinned: bool
    merkle_root: str | None = None


@dataclass(frozen=True, slots=True)
class GcResult:
    """Outcome of ``verirun gc --json``."""

    dry_run: bool
    objects: int
    object_bytes: int
    tmp_files: int
    tmp_bytes: int
    reachable: int


@dataclass(frozen=True, slots=True)
class ExportResult:
    """Outcome of ``verirun export --json``."""

    manifest: str
    merkle_root: str
    blob_count: int
    bundle_bytes: int
    output: str


@dataclass(frozen=True, slots=True)
class BundleVerifyResult:
    """Outcome of ``verirun verify-bundle --json``."""

    manifest: str
    merkle_root: str
    blob_count: int
    verified: bool


@dataclass(frozen=True, slots=True)
class ImportResult:
    """Outcome of ``verirun import --json``."""

    manifest: str
    merkle_root: str
    blob_count: int
    pinned: bool


@dataclass(frozen=True, slots=True)
class LogsResult:
    """Verified task logs returned by ``verirun.read_logs``."""

    manifest: str
    task_id: str
    stream: str
    stdout_digest: str
    stderr_digest: str
    stdout: str | None
    stderr: str | None


@dataclass(frozen=True, slots=True)
class ExtractedFileSummary:
    """One extracted artifact record returned by ``verirun.extract``."""

    task_id: str
    path: str
    digest: str
    bytes: int
    executable: bool


@dataclass(frozen=True, slots=True)
class ExtractResult:
    """Outcome of ``verirun.extract``."""

    manifest: str
    merkle_root: str
    out_dir: str
    extracted_files: tuple[ExtractedFileSummary, ...]
    total_bytes: int


@dataclass(frozen=True, slots=True)
class AttestResult:
    """Outcome of ``verirun.attest``."""

    manifest: str
    format: str
    builder_id: str
    subject_count: int
    attestation: Mapping[str, Any] | None = None
    output: str | None = None


@dataclass(frozen=True, slots=True)
class ExplainTask:
    """Predicted cache disposition for one task returned by ``verirun.explain``."""

    task_id: str
    disposition: str
    reason: str
    predicted_exec_digest: str | None
    baseline_exec_digest: str | None


@dataclass(frozen=True, slots=True)
class ExplainResult:
    """Outcome of ``verirun.explain``."""

    against: str
    tasks: tuple[ExplainTask, ...]
    removed_tasks: tuple[str, ...]


@dataclass(frozen=True, slots=True)
class GraphEdge:
    """One directed dependency edge returned by ``verirun.graph``."""

    from_task: str
    to_task: str
    artifacts: tuple[str, ...]


@dataclass(frozen=True, slots=True)
class GraphResult:
    """Outcome of ``verirun.graph``."""

    format: str
    order: tuple[str, ...]
    edges: tuple[GraphEdge, ...]
    graph: str


def _is_executable_file(candidate: Path) -> bool:
    """True when ``candidate`` is a file this process can execute."""
    return candidate.is_file() and os.access(candidate, os.X_OK)


def find_binary(binary: PathInput | None = None) -> Path:
    """Locate the bundled or installed ``verirun`` executable.

    The search order is the explicit argument, the ``VERIRUN_BIN``
    environment variable, the Python environment's script
    directories, a checkout's ``target/release`` and ``target/debug``
    builds newest first, and finally ``PATH``. A checkout build
    therefore shadows an installed binary when the SDK is imported
    from inside a checkout. A candidate that is not an executable
    file is never returned, so a file that cannot be run is
    treated the same as a missing one.
    """
    if binary is not None:
        candidate = Path(binary)
        if _is_executable_file(candidate):
            return candidate
        raise FileNotFoundError(
            f"verirun binary not found or not executable at {candidate}"
        )

    env_override = os.environ.get("VERIRUN_BIN", "").strip()
    if env_override:
        candidate = Path(env_override)
        if _is_executable_file(candidate):
            return candidate
        raise FileNotFoundError(
            f"VERIRUN_BIN points to a missing or non-executable file {candidate}"
        )

    exe_names = ("verirun.exe", "verirun") if os.name == "nt" else ("verirun",)
    search_dirs: list[Path] = []
    scripts_dir = sysconfig.get_path("scripts")
    if scripts_dir:
        search_dirs.append(Path(scripts_dir))
    py_dir = Path(sys.executable).resolve().parent
    search_dirs.extend([py_dir, py_dir / "Scripts", py_dir / "bin"])

    repo_root = Path(__file__).resolve().parents[2]
    target_dirs = [
        repo_root / "target" / "release",
        repo_root / "target" / "debug",
    ]

    def _newest_exe_mtime(directory: Path) -> int:
        best = -1
        for name in exe_names:
            candidate = directory / name
            if _is_executable_file(candidate):
                best = max(best, candidate.stat().st_mtime_ns)
        return best

    target_dirs.sort(key=_newest_exe_mtime, reverse=True)
    search_dirs.extend(target_dirs)

    for directory in search_dirs:
        for name in exe_names:
            candidate = directory / name
            if _is_executable_file(candidate):
                return candidate

    found = shutil.which("verirun")
    if found:
        return Path(found)

    raise FileNotFoundError(
        "could not locate verirun; install verirun or set VERIRUN_BIN"
    )


def _decode_stream(raw: bytes, stream: str, returncode: int) -> str:
    """Decode one captured stream as UTF-8.

    A decode failure raises VerirunError naming the stream, so the
    failure shape is the SDK's own on every platform instead of
    depending on how the platform's subprocess text mode surfaces it.
    """
    try:
        return raw.decode("utf-8")
    except UnicodeDecodeError:
        raise VerirunError(
            f"the verirun binary wrote output on {stream} that is not valid UTF-8",
            exit_code=returncode or 3,
        ) from None


def _run_binary(exe: Path, args: Sequence[str]) -> tuple[int, str, str]:
    """Run the binary and return its exit code and decoded streams.

    Output is captured as bytes and decoded explicitly through
    _decode_stream, so undecodable output raises VerirunError on
    every platform.
    """
    try:
        proc = subprocess.run(
            [str(exe), *args],
            capture_output=True,
            check=False,
        )
    except (OSError, ValueError) as exc:
        raise VerirunError(
            f"failed to execute the verirun binary at {exe}: {exc}",
            exit_code=3,
        ) from None
    stdout = _decode_stream(proc.stdout, "stdout", proc.returncode)
    stderr = _decode_stream(proc.stderr, "stderr", proc.returncode)
    return proc.returncode, stdout, stderr


def _probe_version(exe: Path) -> str | None:
    """Best-effort version of a resolved binary, for error messages.

    Returns the version only when the binary answers ``--version``
    in the CLI's own ``verirun <version>`` form. Any failure, and
    any other output shape, yields ``None`` and the caller's
    message stands unchanged.
    """
    try:
        proc = subprocess.run(
            [str(exe), "--version"],
            capture_output=True,
            check=False,
            timeout=10,
        )
        stdout = proc.stdout.decode("utf-8")
        # The stderr decode is deliberate. The text mode this
        # replaces decoded both streams before returning, so
        # garbage on either one made the probe abstain, and
        # the contract keeps that shape.
        proc.stderr.decode("utf-8")
    except (OSError, ValueError, subprocess.SubprocessError):
        return None
    if not stdout:
        return None
    parts = stdout.strip().split()
    if proc.returncode == 0 and len(parts) == 2 and parts[0] == "verirun":
        return parts[1]
    return None


def _strip_seed_line(text: str) -> str:
    """Drop the binary's leading ``seed: N`` report line, if present.

    Since the seed line became unconditional, a failed command's
    stderr opens with it; it is a run report, not part of the
    error that follows, so error messages built from stderr must
    not carry it.
    """
    stripped = text.strip()
    first, _, rest = stripped.partition("\n")
    if first.startswith("seed: ") and first[6:].isdigit():
        return rest.strip()
    return stripped


def _invoke_bytes(
    args: Sequence[str],
    *,
    binary: PathInput | None = None,
) -> bytes:
    exe = find_binary(binary)
    try:
        proc = subprocess.run(
            [str(exe), *args],
            capture_output=True,
            check=False,
        )
    except (OSError, ValueError) as exc:
        raise VerirunError(
            f"failed to execute the verirun binary at {exe}: {exc}",
            exit_code=3,
        ) from None
    if proc.returncode != 0:
        stderr_text = proc.stderr.decode("utf-8", errors="replace")
        raise VerirunError(
            _strip_seed_line(stderr_text) or "verirun failed",
            exit_code=proc.returncode,
        )
    return proc.stdout


def _invoke_json_with_stderr(
    args: Sequence[str],
    *,
    allowed_codes: tuple[int, ...] = (0,),
    binary: PathInput | None = None,
) -> tuple[dict[str, Any], int, str]:
    exe = find_binary(binary)
    returncode, stdout_text, stderr_text = _run_binary(exe, args)
    payload: dict[str, Any] | None = None
    stdout = stdout_text.strip()
    if stdout:
        try:
            payload = json.loads(stdout)
        except json.JSONDecodeError:
            payload = None

    if returncode not in allowed_codes:
        if isinstance(payload, dict) and "error" in payload:
            raise VerirunError(
                str(payload["error"]),
                exit_code=int(payload.get("exit_code", returncode)),
                kind=payload.get("kind"),
                payload=payload,
            )
        message = _strip_seed_line(stderr_text) or stdout or "verirun failed"
        probed = _probe_version(exe)
        if probed is not None:
            message = f"{message} (binary version {probed}, SDK version {__version__})"
        raise VerirunError(
            message,
            exit_code=returncode,
        )

    if not isinstance(payload, dict):
        raise VerirunError(
            "verirun did not return a JSON object",
            exit_code=returncode or 3,
        )
    return payload, returncode, stderr_text


def _invoke_json(
    args: Sequence[str],
    *,
    allowed_codes: tuple[int, ...] = (0,),
    binary: PathInput | None = None,
) -> tuple[dict[str, Any], int]:
    payload, returncode, _ = _invoke_json_with_stderr(
        args, allowed_codes=allowed_codes, binary=binary
    )
    return payload, returncode


def version(*, binary: PathInput | None = None) -> str:
    """Return the version reported by ``verirun --version``.

    The output must take the CLI's own ``verirun <version>``
    form, the same shape ``_probe_version`` accepts. Any other
    shape raises ``VerirunError`` rather than returning a token
    that is not a version.
    """
    exe = find_binary(binary)
    returncode, stdout, stderr = _run_binary(exe, ["--version"])
    if returncode != 0:
        raise VerirunError(
            stderr.strip() or "failed to query verirun version",
            exit_code=returncode,
        )
    parts = stdout.strip().split()
    if len(parts) != 2 or parts[0] != "verirun":
        raise VerirunError(
            f"unexpected --version output from the verirun binary: {stdout.strip()!r}",
            exit_code=3,
        )
    return parts[1]


def completions(
    shell: str = "bash",
    *,
    binary: PathInput | None = None,
) -> str:
    """Return the shell completion script for ``bash``, ``zsh``, ``fish``, or ``powershell``."""
    if not isinstance(shell, str):
        raise _invalid_spec("'shell' must be a string")
    data, _ = _invoke_json(
        ["completions", shell, "--json"],
        allowed_codes=(0,),
        binary=binary,
    )
    return str(data["script"])


def _validate_input_key(rel_path: Any) -> None:
    """Validate one ``inputs`` mapping key before it reaches the CLI.

    The CLI binds inputs as ``rel=host`` pairs split on the first
    ``=``, so a key containing ``=`` would be silently
    reinterpreted as a different binding. Keys are declared
    relative paths and are checked under the same rules as a
    task's declared inputs.
    """
    if not isinstance(rel_path, str):
        raise _invalid_spec("input keys must be strings")
    if "=" in rel_path:
        raise _invalid_spec(f"input key {rel_path!r} must not contain '='")
    try:
        _validate_relative_path(rel_path, task_id="run", field_name="input")
    except VerirunError:
        raise _invalid_spec(
            f"input key {rel_path!r} is not a valid declared relative path"
        ) from None


def _validate_count(
    value: Any, name: str, *, minimum: int, maximum: int
) -> int:
    """Validate one numeric pass-through before it reaches the CLI.

    An out-of-range value would otherwise surface as the CLI
    parser's raw usage text. The SDK refuses it upfront in its
    own error shape instead.
    """
    if (
        isinstance(value, bool)
        or not isinstance(value, int)
        or not minimum <= value <= maximum
    ):
        raise _invalid_spec(
            f"{name!r} must be an integer between {minimum} and {maximum}"
        )
    return value


def _parse_run_events(stderr_text: str) -> tuple[RunEvent, ...]:
    events: list[RunEvent] = []
    for line in stderr_text.splitlines():
        stripped = line.strip()
        if not stripped.startswith("{"):
            continue
        try:
            row = json.loads(stripped)
        except json.JSONDecodeError:
            continue
        if isinstance(row, dict) and row.get("event") in {
            "task_started",
            "task_completed",
        }:
            events.append(
                RunEvent(
                    event=str(row["event"]),
                    task_id=str(row["task_id"]),
                    status=(
                        str(row["status"]) if row.get("status") is not None else None
                    ),
                    exit_code=row.get("exit_code"),
                )
            )
    return tuple(events)


def run(
    run_file: PathInput,
    *,
    cas: PathInput,
    work: PathInput,
    inputs: Mapping[str, PathInput] | None = None,
    jobs: int | None = None,
    pin_manifest: bool = False,
    seed: int | None = None,
    events: bool = False,
    check: bool = False,
    binary: PathInput | None = None,
) -> RunResult:
    """Execute ``verirun run --json`` and return a typed ``RunResult``."""
    if jobs is not None:
        jobs = _validate_count(jobs, "jobs", minimum=0, maximum=_MAX_U64)
    if seed is not None:
        seed = _validate_count(seed, "seed", minimum=0, maximum=_MAX_U64)
    if inputs:
        for rel_path in inputs:
            _validate_input_key(rel_path)
    cmd: list[str] = []
    if seed is not None:
        cmd.extend(["--seed", str(seed)])
    cmd.extend(
        [
            "run",
            os.fspath(run_file),
            "--cas",
            os.fspath(cas),
            "--work",
            os.fspath(work),
            "--json",
        ]
    )
    if jobs is not None:
        cmd.extend(["--jobs", str(jobs)])
    if pin_manifest:
        cmd.append("--pin")
    if events:
        cmd.append("--events")
    if inputs:
        for rel_path, host_file in inputs.items():
            cmd.extend(["--input", f"{rel_path}={os.fspath(host_file)}"])
    data, code, stderr_text = _invoke_json_with_stderr(
        cmd, allowed_codes=(0, 1), binary=binary
    )
    tasks = tuple(
        TaskSummary(
            task_id=row["task_id"],
            status=row["status"],
            exit_code=row.get("exit_code"),
        )
        for row in data.get("tasks", ())
    )
    failures = tuple(
        TaskFailure(task_id=row["task_id"], detail=row["detail"])
        for row in data.get("failures", ())
    )
    parsed_events = _parse_run_events(stderr_text) if events else ()
    result = RunResult(
        manifest=str(data["manifest"]),
        exit_code=int(data.get("exit_code", code)),
        pinned=bool(data.get("pinned", False)),
        tasks=tasks,
        failures=failures,
        events=parsed_events,
    )
    if check:
        result.raise_for_failures()
    return result


def run_tasks(
    tasks: Sequence[TaskSpec | Mapping[str, Any]],
    *,
    cas: PathInput,
    work: PathInput,
    inputs: Mapping[str, PathInput] | None = None,
    jobs: int | None = None,
    pin_manifest: bool = False,
    seed: int | None = None,
    events: bool = False,
    check: bool = False,
    binary: PathInput | None = None,
) -> RunResult:
    """Validate and execute an in-memory sequence of tasks via ``PipelineBuilder``."""
    return PipelineBuilder(tasks).run(
        cas=cas,
        work=work,
        inputs=inputs,
        jobs=jobs,
        pin_manifest=pin_manifest,
        seed=seed,
        events=events,
        check=check,
        binary=binary,
    )


def verify(
    digest: str,
    *,
    cas: PathInput,
    binary: PathInput | None = None,
) -> VerifyResult:
    """Verify a manifest and every referenced blob in ``cas``."""
    data, _ = _invoke_json(
        ["verify", digest, "--cas", os.fspath(cas), "--json"],
        allowed_codes=(0,),
        binary=binary,
    )
    return VerifyResult(
        manifest=str(data["manifest"]),
        verified=bool(data["verified"]),
        merkle_root=str(data["merkle_root"]),
    )


def show(
    digest: str,
    *,
    cas: PathInput,
    binary: PathInput | None = None,
) -> ManifestSummary:
    """Verify and inspect a manifest's task records and artifact digests."""
    data, _ = _invoke_json(
        ["show", digest, "--cas", os.fspath(cas), "--json"],
        allowed_codes=(0,),
        binary=binary,
    )
    tasks = tuple(
        TaskRecordSummary(
            task_id=row["task_id"],
            status=row["status"],
            exit_code=row.get("exit_code"),
            exec_digest=row["exec_digest"],
            stdout=row["stdout"],
            stderr=row["stderr"],
            artifacts=tuple(
                ArtifactSummary(
                    path=art["path"],
                    digest=art["digest"],
                    bytes=int(art["bytes"]),
                    executable=bool(art["executable"]),
                )
                for art in row.get("artifacts", ())
            ),
        )
        for row in data.get("tasks", ())
    )
    return ManifestSummary(
        manifest=str(data["manifest"]),
        merkle_root=str(data["merkle_root"]),
        tasks=tasks,
    )


def diff(
    first: str,
    second: str,
    *,
    cas: PathInput,
    ignore_cache_status: bool = False,
    binary: PathInput | None = None,
) -> DiffResult:
    """Verify two manifests and compare their task records."""
    cmd = ["diff", first, second, "--cas", os.fspath(cas), "--json"]
    if ignore_cache_status:
        cmd.append("--ignore-cache-status")
    data, code = _invoke_json(
        cmd,
        allowed_codes=(0, 1),
        binary=binary,
    )
    diffs: list[TaskDiffSummary] = []
    for row in data.get("differences", ()):
        raw_fields = row.get("fields")
        fields = (
            DiffFieldChanges(
                status=bool(raw_fields["status"]),
                exit_code=bool(raw_fields["exit_code"]),
                artifacts=bool(raw_fields["artifacts"]),
                stdout=bool(raw_fields["stdout"]),
                stderr=bool(raw_fields["stderr"]),
            )
            if isinstance(raw_fields, dict)
            else None
        )
        raw_exec = row.get("exec_digest")
        raw_status = row.get("status_delta")
        raw_art_deltas = row.get("artifact_deltas", ())
        diffs.append(
            TaskDiffSummary(
                task_id=row["task_id"],
                kind=row["kind"],
                fields=fields,
                exec_digest=MappingProxyType(dict(raw_exec)) if isinstance(raw_exec, dict) else None,
                status_delta=MappingProxyType(dict(raw_status)) if isinstance(raw_status, dict) else None,
                artifact_deltas=tuple(
                    MappingProxyType(dict(item))
                    for item in raw_art_deltas
                    if isinstance(item, dict)
                ),
            )
        )
    return DiffResult(
        first=str(data["first"]),
        second=str(data["second"]),
        equivalent=bool(data["equivalent"]),
        differences=tuple(diffs),
        exit_code=code,
    )


def pin(
    digest: str,
    *,
    cas: PathInput,
    binary: PathInput | None = None,
) -> PinResult:
    """Verify and pin ``digest`` against garbage collection."""
    data, _ = _invoke_json(
        ["pin", digest, "--cas", os.fspath(cas), "--json"],
        allowed_codes=(0,),
        binary=binary,
    )
    return PinResult(
        manifest=str(data["manifest"]),
        pinned=bool(data["pinned"]),
        merkle_root=data.get("merkle_root"),
    )


def unpin(
    digest: str,
    *,
    cas: PathInput,
    binary: PathInput | None = None,
) -> PinResult:
    """Remove a garbage-collection pin from ``digest``."""
    data, _ = _invoke_json(
        ["unpin", digest, "--cas", os.fspath(cas), "--json"],
        allowed_codes=(0,),
        binary=binary,
    )
    return PinResult(
        manifest=str(data["manifest"]),
        pinned=bool(data["pinned"]),
    )


def gc(
    *,
    cas: PathInput,
    grace_secs: int = 3600,
    dry_run: bool = False,
    binary: PathInput | None = None,
) -> GcResult:
    """Sweep unreachable store objects older than ``grace_secs``."""
    grace_secs = _validate_count(
        grace_secs, "grace_secs", minimum=0, maximum=_MAX_U64
    )
    cmd = [
        "gc",
        "--cas",
        os.fspath(cas),
        "--grace-secs",
        str(grace_secs),
        "--json",
    ]
    if dry_run:
        cmd.append("--dry-run")
    data, _ = _invoke_json(cmd, allowed_codes=(0,), binary=binary)
    return GcResult(
        dry_run=bool(data["dry_run"]),
        objects=int(data["objects"]),
        object_bytes=int(data["object_bytes"]),
        tmp_files=int(data["tmp_files"]),
        tmp_bytes=int(data["tmp_bytes"]),
        reachable=int(data["reachable"]),
    )


def export_bundle(
    digest: str,
    *,
    cas: PathInput,
    output: PathInput,
    binary: PathInput | None = None,
) -> ExportResult:
    """Verify ``digest`` in ``cas`` and write a portable ``VRB1`` bundle to ``output``."""
    data, _ = _invoke_json(
        [
            "export",
            digest,
            "--cas",
            os.fspath(cas),
            "--output",
            os.fspath(output),
            "--json",
        ],
        allowed_codes=(0,),
        binary=binary,
    )
    return ExportResult(
        manifest=str(data["manifest"]),
        merkle_root=str(data["merkle_root"]),
        blob_count=int(data["blob_count"]),
        bundle_bytes=int(data["bundle_bytes"]),
        output=str(data["output"]),
    )


def verify_bundle(
    bundle: PathInput,
    *,
    binary: PathInput | None = None,
) -> BundleVerifyResult:
    """Verify a standalone ``VRB1`` bundle file offline without a store."""
    data, _ = _invoke_json(
        ["verify-bundle", os.fspath(bundle), "--json"],
        allowed_codes=(0,),
        binary=binary,
    )
    return BundleVerifyResult(
        manifest=str(data["manifest"]),
        merkle_root=str(data["merkle_root"]),
        blob_count=int(data["blob_count"]),
        verified=bool(data["verified"]),
    )


def import_bundle(
    bundle: PathInput,
    *,
    cas: PathInput,
    pin: bool = False,
    binary: PathInput | None = None,
) -> ImportResult:
    """Verify a ``VRB1`` bundle completely and import its manifest and blobs into ``cas``."""
    cmd = ["import", os.fspath(bundle), "--cas", os.fspath(cas), "--json"]
    if pin:
        cmd.append("--pin")
    data, _ = _invoke_json(cmd, allowed_codes=(0,), binary=binary)
    return ImportResult(
        manifest=str(data["manifest"]),
        merkle_root=str(data["merkle_root"]),
        blob_count=int(data["blob_count"]),
        pinned=bool(data["pinned"]),
    )


def read_blob(
    digest: str,
    *,
    cas: PathInput,
    binary: PathInput | None = None,
) -> bytes:
    """Stream and verify raw blob bytes for ``digest`` from ``cas``."""
    return _invoke_bytes(
        ["cat", digest, "--cas", os.fspath(cas)],
        binary=binary,
    )


def read_artifact(
    manifest_digest: str,
    task_id: str,
    artifact_path: str,
    *,
    cas: PathInput,
    binary: PathInput | None = None,
) -> bytes:
    """Verify ``manifest_digest`` and stream verified bytes for one declared task artifact."""
    return _invoke_bytes(
        [
            "cat",
            manifest_digest,
            "--cas",
            os.fspath(cas),
            "--task",
            task_id,
            "--artifact",
            artifact_path,
        ],
        binary=binary,
    )


def read_logs(
    manifest_digest: str,
    task_id: str,
    *,
    cas: PathInput,
    stream: str = "stdout",
    binary: PathInput | None = None,
) -> LogsResult:
    """Verify ``manifest_digest`` and return verified task logs for ``task_id``."""
    data, _ = _invoke_json(
        [
            "logs",
            manifest_digest,
            "--cas",
            os.fspath(cas),
            "--task",
            task_id,
            "--stream",
            stream,
            "--json",
        ],
        allowed_codes=(0,),
        binary=binary,
    )
    return LogsResult(
        manifest=str(data["manifest"]),
        task_id=str(data["task_id"]),
        stream=str(data["stream"]),
        stdout_digest=str(data["stdout_digest"]),
        stderr_digest=str(data["stderr_digest"]),
        stdout=data.get("stdout"),
        stderr=data.get("stderr"),
    )


def extract(
    manifest_digest: str,
    out_dir: PathInput,
    *,
    cas: PathInput,
    task_id: str | None = None,
    force: bool = False,
    binary: PathInput | None = None,
) -> ExtractResult:
    """Verify ``manifest_digest`` and extract its declared artifacts into ``out_dir``."""
    cmd = [
        "extract",
        manifest_digest,
        "--cas",
        os.fspath(cas),
        "--out",
        os.fspath(out_dir),
        "--json",
    ]
    if task_id is not None:
        cmd.extend(["--task", task_id])
    if force:
        cmd.append("--force")
    data, _ = _invoke_json(cmd, allowed_codes=(0,), binary=binary)
    files = tuple(
        ExtractedFileSummary(
            task_id=str(item["task_id"]),
            path=str(item["path"]),
            digest=str(item["digest"]),
            bytes=int(item["bytes"]),
            executable=bool(item["executable"]),
        )
        for item in data.get("extracted_files", ())
    )
    return ExtractResult(
        manifest=str(data["manifest"]),
        merkle_root=str(data["merkle_root"]),
        out_dir=str(data["out_dir"]),
        extracted_files=files,
        total_bytes=int(data["total_bytes"]),
    )


def attest(
    digest: str,
    *,
    cas: PathInput,
    builder_id: str | None = None,
    dsse: bool = False,
    output: PathInput | None = None,
    binary: PathInput | None = None,
) -> AttestResult:
    """Emit an in-toto Statement v1 or DSSE SLSA Provenance v1.0 attestation."""
    cmd = ["attest", digest, "--cas", os.fspath(cas), "--json"]
    if builder_id is not None:
        cmd.extend(["--builder-id", builder_id])
    if dsse:
        cmd.append("--dsse")
    if output is not None:
        cmd.extend(["--output", os.fspath(output)])
    data, _ = _invoke_json(cmd, allowed_codes=(0,), binary=binary)
    return AttestResult(
        manifest=str(data["manifest"]),
        format=str(data["format"]),
        builder_id=str(data["builder_id"]),
        subject_count=int(data["subject_count"]),
        attestation=data.get("attestation"),
        output=data.get("output"),
    )


def explain(
    run_file: PathInput,
    *,
    cas: PathInput,
    against: str,
    inputs: Mapping[str, PathInput] | None = None,
    binary: PathInput | None = None,
) -> ExplainResult:
    """Explain cache hits and rebuild causes against a baseline manifest."""
    if inputs:
        for rel_path in inputs:
            _validate_input_key(rel_path)
    cmd = [
        "explain",
        os.fspath(run_file),
        "--cas",
        os.fspath(cas),
        "--against",
        against,
        "--json",
    ]
    if inputs:
        for rel_path, host_file in inputs.items():
            cmd.extend(["--input", f"{rel_path}={os.fspath(host_file)}"])
    data, _ = _invoke_json(cmd, allowed_codes=(0,), binary=binary)
    tasks = tuple(
        ExplainTask(
            task_id=str(row["task_id"]),
            disposition=str(row["disposition"]),
            reason=str(row["reason"]),
            predicted_exec_digest=row.get("predicted_exec_digest"),
            baseline_exec_digest=row.get("baseline_exec_digest"),
        )
        for row in data.get("tasks", ())
    )
    removed = tuple(str(name) for name in data.get("removed_tasks", ()))
    return ExplainResult(
        against=str(data["against"]),
        tasks=tasks,
        removed_tasks=removed,
    )


def graph(
    run_file: PathInput,
    *,
    fmt: str = "mermaid",
    binary: PathInput | None = None,
) -> GraphResult:
    """Render a validated run file DAG as Mermaid or Graphviz DOT."""
    if not isinstance(fmt, str):
        raise _invalid_spec("'fmt' must be a string")
    data, _ = _invoke_json(
        ["graph", os.fspath(run_file), "--format", fmt, "--json"],
        allowed_codes=(0,),
        binary=binary,
    )
    edges = tuple(
        GraphEdge(
            from_task=str(edge["from"]),
            to_task=str(edge["to"]),
            artifacts=tuple(str(item) for item in edge.get("artifacts", ())),
        )
        for edge in data.get("edges", ())
    )
    return GraphResult(
        format=str(data["format"]),
        order=tuple(str(item) for item in data.get("order", ())),
        edges=edges,
        graph=str(data["graph"]),
    )
