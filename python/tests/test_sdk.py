from __future__ import annotations

from dataclasses import FrozenInstanceError, is_dataclass
import importlib.util
import json
import os
from pathlib import Path
import stat
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
if importlib.util.find_spec("verirun") is None:
    sys.path.insert(0, str(ROOT / "python"))

import verirun  # noqa: E402


def _write_stub(directory: Path, name: str, body: str) -> Path:
    """Write a stub executable that runs ``body`` under this Python."""
    script = directory / f"{name}.py"
    script.write_text(body, encoding="utf-8")
    if os.name == "nt":
        launcher = directory / f"{name}.bat"
        launcher.write_text(
            f'@echo off\r\n"{sys.executable}" "{script}" %*\r\n',
            encoding="utf-8",
        )
        return launcher
    launcher = directory / name
    launcher.write_text(
        f'#!/bin/sh\nexec "{sys.executable}" "{script}" "$@"\n',
        encoding="utf-8",
    )
    launcher.chmod(0o755)
    return launcher


def _shell_copy_cmd(src_rel: str, dst_rel: str) -> tuple[str, list[str]]:
    if os.name == "nt":
        src_win = src_rel.replace("/", "\\")
        dst_win = dst_rel.replace("/", "\\")
        return "cmd", ["/C", f"copy inputs\\{src_win} outputs\\{dst_win} >NUL"]
    return "sh", ["-c", f"cp inputs/{src_rel} outputs/{dst_rel}"]


# The fold correction entries as literals, held independently
# of the module's table so the pin below compares the shipped
# table against a second writing of the same measurement. The
# core suite holds the same entries a third time, against the
# live fold.
_EXPECTED_FOLD_CORRECTIONS = {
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
    "\U0001df7e": "\U0001df7f",
}


class VerirunSdkTests(unittest.TestCase):
    def test_gc_missing_pinned_manifest_carries_kind(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            cas = root / "cas"
            seed_file = root / "seed.txt"
            seed_file.write_text("payload\n", encoding="utf-8")
            exe, args = _shell_copy_cmd("seed.txt", "copy.txt")
            result = (
                verirun.PipelineBuilder()
                .add_task(
                    task_id="only",
                    executable=exe,
                    args=args,
                    inputs=["seed.txt"],
                    outputs=["copy.txt"],
                )
                .run(cas=cas, work=root / "work", inputs={"seed.txt": seed_file})
            )
            verirun.pin(result.manifest, cas=cas)

            # Delete the pinned manifest's object. The sweep
            # must refuse with the pinned class named as the
            # error kind, not an unclassed integrity failure.
            digest = result.manifest
            obj = cas / "objects" / digest[:2] / digest
            obj.chmod(stat.S_IWRITE | stat.S_IREAD)
            obj.unlink()
            with self.assertRaises(verirun.VerirunError) as caught:
                verirun.gc(cas=cas, grace_secs=0)
            self.assertEqual(caught.exception.exit_code, 2)
            self.assertEqual(caught.exception.kind, "pinned_manifest_missing")

    def test_cache_hit_across_runs_names_the_asking_task(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            cas = root / "cas"
            seed_file = root / "seed.txt"
            seed_file.write_text("payload\n", encoding="utf-8")
            exe, args = _shell_copy_cmd("seed.txt", "copy.txt")

            def one_task(task_id: str) -> verirun.PipelineBuilder:
                return verirun.PipelineBuilder().add_task(
                    task_id=task_id,
                    executable=exe,
                    args=args,
                    inputs=["seed.txt"],
                    outputs=["copy.txt"],
                )

            first = one_task("b").run(
                cas=cas, work=root / "work1", inputs={"seed.txt": seed_file}
            )
            self.assertEqual([t.task_id for t in first.tasks], ["b"])
            self.assertEqual(first.tasks[0].status, "succeeded")
            second = one_task("a").run(
                cas=cas, work=root / "work2", inputs={"seed.txt": seed_file}
            )
            self.assertEqual([t.task_id for t in second.tasks], ["a"])
            self.assertEqual(second.tasks[0].status, "cached")

    def test_undecodable_output_raises_verirun_error(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            stdout_stub = _write_stub(
                root,
                "badstdout",
                "import sys\n"
                "sys.stdout.buffer.write(b'\\xff\\xfe not json\\n')\n",
            )
            with self.assertRaises(verirun.VerirunError) as caught:
                verirun.completions("bash", binary=stdout_stub)
            self.assertIn("stdout", str(caught.exception))
            self.assertIn("not valid UTF-8", str(caught.exception))
            with self.assertRaises(verirun.VerirunError) as caught:
                verirun.version(binary=stdout_stub)
            self.assertIn("stdout", str(caught.exception))
            self.assertIn("not valid UTF-8", str(caught.exception))

            stderr_stub = _write_stub(
                root,
                "badstderr",
                "import sys\n"
                "sys.stdout.write('{}\\n')\n"
                "sys.stderr.buffer.write(b'\\xff\\xfe\\n')\n"
                "sys.exit(3)\n",
            )
            with self.assertRaises(verirun.VerirunError) as caught:
                verirun.completions("bash", binary=stderr_stub)
            self.assertIn("stderr", str(caught.exception))
            self.assertIn("not valid UTF-8", str(caught.exception))

            probe_stub = _write_stub(
                root,
                "badprobe",
                "import sys\n"
                "if sys.argv[1:] == ['--version']:\n"
                "    sys.stdout.buffer.write(b'\\xff\\xfe\\n')\n"
                "else:\n"
                "    sys.stderr.write('boom\\n')\n"
                "    sys.exit(3)\n",
            )
            with self.assertRaises(verirun.VerirunError) as caught:
                verirun.completions("bash", binary=probe_stub)
            self.assertEqual(str(caught.exception), "boom")

    def test_version_matches_package(self) -> None:
        self.assertEqual(verirun.__version__, "0.4.0")
        self.assertEqual(verirun.version(), verirun.__version__)

    def test_version_rejects_unexpected_output_shapes(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            extra = _write_stub(
                root,
                "extra",
                "import sys\nsys.stdout.write('verirun 0.2.2 extra')\n",
            )
            with self.assertRaises(verirun.VerirunError):
                verirun.version(binary=extra)
            silent = _write_stub(root, "silent", "import sys\n")
            with self.assertRaises(verirun.VerirunError):
                verirun.version(binary=silent)

    @unittest.skipIf(os.name == "nt", "POSIX permission bits")
    def test_find_binary_rejects_a_non_executable_file(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            plain = Path(tmp) / "verirun"
            plain.write_text("not a binary\n", encoding="utf-8")
            plain.chmod(0o644)
            with self.assertRaises(FileNotFoundError):
                verirun.find_binary(plain)

    def test_task_spec_timeout_bounds_at_construction(self) -> None:
        for bad in (0, -5, 2**70):
            with self.assertRaises(verirun.VerirunError):
                verirun.TaskSpec(task_id="a", executable="sh", timeout_ms=bad)
            with self.assertRaises(verirun.VerirunError):
                verirun.PipelineBuilder(
                    [{"task_id": "a", "executable": "sh", "timeout_ms": bad}]
                )
        ok = verirun.TaskSpec(task_id="a", executable="sh", timeout_ms=1)
        self.assertEqual(ok.timeout_ms, 1)

    def test_run_validates_inputs_keys_and_counts_upfront(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            host = root / "host.txt"
            host.write_text("payload\n", encoding="utf-8")
            spec = root / "run.json"
            spec.write_text('{"tasks": []}\n', encoding="utf-8")
            with self.assertRaises(verirun.VerirunError) as caught:
                verirun.run(
                    spec,
                    cas=root / "cas",
                    work=root / "work",
                    inputs={"a=b.txt": host},
                )
            self.assertEqual(caught.exception.kind, "invalid_spec")
            for kwargs in (
                {"jobs": -1},
                {"jobs": 1.5},
                {"jobs": True},
                {"seed": -1},
                {"seed": 2**64},
            ):
                with self.assertRaises(verirun.VerirunError) as caught:
                    verirun.run(spec, cas=root / "cas", work=root / "work", **kwargs)
                self.assertEqual(caught.exception.kind, "invalid_spec")
            with self.assertRaises(verirun.VerirunError) as caught:
                verirun.gc(cas=root / "cas", grace_secs=-1)
            self.assertEqual(caught.exception.kind, "invalid_spec")
            # Zero jobs is the CLI's own value, selecting the
            # available parallelism, and passes validation.
            result = verirun.run(
                spec, cas=root / "cas", work=root / "work", jobs=0
            )
            self.assertEqual(result.tasks, ())
            # A NUL byte in a path argument is a launch failure
            # in the SDK's error shape, not a raw ValueError.
            with self.assertRaises(verirun.VerirunError):
                verirun.run(spec, cas="bad\x00cas", work=root / "work")

    def test_validate_path_checks_separator_executables(self) -> None:
        for bad in ("../escape", ".../run.sh", "/abs/tool", "a\\..\\escape"):
            builder = verirun.PipelineBuilder().add_task(
                task_id="a", executable=bad
            )
            with self.assertRaises(verirun.VerirunError, msg=bad):
                builder.validate()
        for good in ("sh", "tools/run.sh"):
            builder = verirun.PipelineBuilder().add_task(
                task_id="a", executable=good
            )
            self.assertEqual(builder.validate(), ("a",))

    def test_completions_all_shells_and_invalid_shell(self) -> None:
        default_script = verirun.completions()
        self.assertEqual(default_script, verirun.completions("bash"))
        for shell in ("bash", "zsh", "fish", "powershell"):
            script = verirun.completions(shell)
            self.assertTrue(script.endswith("\n"))
            for subcmd in (
                "run",
                "verify",
                "show",
                "diff",
                "gc",
                "pin",
                "unpin",
                "completions",
            ):
                self.assertIn(subcmd, script)
            for flag in (
                "--cas",
                "--work",
                "--jobs",
                "--input",
                "--pin",
                "--dry-run",
                "--json",
                "--seed",
                "--help",
                "--version",
            ):
                self.assertIn(flag, script)

        for invalid_shell in ("tcsh", "invalid-shell", ""):
            with self.assertRaises(verirun.VerirunError) as ctx:
                verirun.completions(invalid_shell)
            self.assertEqual(ctx.exception.exit_code, 3)

        with self.assertRaises(verirun.VerirunError) as type_ctx:
            verirun.completions(123)  # type: ignore[arg-type]
        self.assertEqual(type_ctx.exception.exit_code, 3)

    def test_task_spec_normalization_and_immutability(self) -> None:
        self.assertTrue(is_dataclass(verirun.TaskSpec))
        raw_env = {"Z_KEY": "last", "A_KEY": "first"}
        spec = verirun.TaskSpec(
            task_id="compile",
            executable="sh",
            args=["-c", "echo ok"],
            env=raw_env,
            inputs=["src/in.txt"],
            outputs=["dist/out.txt"],
            depends_on=["prep"],
            timeout_ms=5000,
        )
        raw_env["MUTATED"] = "ignored"
        self.assertEqual(spec.args, ("-c", "echo ok"))
        self.assertEqual(spec.inputs, ("src/in.txt",))
        self.assertEqual(spec.outputs, ("dist/out.txt",))
        self.assertEqual(spec.depends_on, ("prep",))
        self.assertEqual(list(spec.env.items()), [("A_KEY", "first"), ("Z_KEY", "last")])
        self.assertEqual(
            spec.to_dict(),
            {
                "task_id": "compile",
                "executable": "sh",
                "args": ["-c", "echo ok"],
                "env": {"A_KEY": "first", "Z_KEY": "last"},
                "inputs": ["src/in.txt"],
                "outputs": ["dist/out.txt"],
                "depends_on": ["prep"],
                "timeout_ms": 5000,
            },
        )

        no_timeout = verirun.TaskSpec(task_id="noop", executable="sh")
        self.assertNotIn("timeout_ms", no_timeout.to_dict())

        with self.assertRaises(FrozenInstanceError):
            spec.task_id = "other"  # type: ignore[misc]
        with self.assertRaises(TypeError):
            spec.env["NEW"] = "blocked"  # type: ignore[index]

        for bad_kwargs in (
            {"task_id": "t", "executable": "sh", "args": "-c echo"},
            {"task_id": "t", "executable": "sh", "timeout_ms": True},
        ):
            with self.assertRaises(verirun.VerirunError) as ctx:
                verirun.TaskSpec(**bad_kwargs)  # type: ignore[arg-type]
            self.assertEqual(ctx.exception.exit_code, 3)
            self.assertEqual(ctx.exception.kind, "invalid_spec")

    def test_pipeline_builder_topological_order_and_serialization(self) -> None:
        builder = (
            verirun.PipelineBuilder()
            .add_task(
                task_id="join",
                executable="sh",
                args=["-c", "true"],
                depends_on=["right", "left"],
            )
            .add_task(
                verirun.TaskSpec(
                    task_id="right",
                    executable="sh",
                    args=("-c", "true"),
                    depends_on=("root",),
                )
            )
            .add_task(
                task_id="left",
                executable="sh",
                args=["-c", "true"],
                depends_on=["root"],
            )
            .add_task(task_id="root", executable="sh", args=["-c", "true"])
        )
        self.assertEqual(builder.validate(), ("root", "left", "right", "join"))

        with tempfile.TemporaryDirectory() as tmp:
            written = builder.write(Path(tmp) / "nested" / "pipeline.json")
            parsed = json.loads(written.read_text(encoding="utf-8"))
            self.assertEqual(parsed, builder.to_dict())
            self.assertEqual(len(parsed["tasks"]), 4)

    def test_pipeline_builder_rejects_invalid_specs_upfront(self) -> None:
        def assert_invalid(builder: verirun.PipelineBuilder) -> verirun.VerirunError:
            with self.assertRaises(verirun.VerirunError) as ctx:
                builder.validate()
            self.assertEqual(ctx.exception.exit_code, 3)
            self.assertEqual(ctx.exception.kind, "invalid_spec")
            return ctx.exception

        # Empty pipeline
        assert_invalid(verirun.PipelineBuilder())

        # Blank or unsafe task_id and duplicate task_id
        for bad_id in ("", "   ", ".", "..", "a/b", "a\\b"):
            assert_invalid(
                verirun.PipelineBuilder().add_task(task_id=bad_id, executable="sh")
            )
        assert_invalid(
            verirun.PipelineBuilder()
            .add_task(task_id="dup", executable="sh")
            .add_task(task_id="dup", executable="sh")
        )

        # Blank executable and invalid timeout_ms
        for bad_exe in ("", "   "):
            assert_invalid(
                verirun.PipelineBuilder().add_task(task_id="t", executable=bad_exe)
            )
        for bad_timeout in (0, -10, 9_007_199_254_740_992):
            # The range is enforced at construction, so the
            # refusal arrives at add_task rather than validate.
            with self.assertRaises(verirun.VerirunError) as ctx:
                verirun.PipelineBuilder().add_task(
                    task_id="t", executable="sh", timeout_ms=bad_timeout
                )
            self.assertEqual(ctx.exception.kind, "invalid_spec")

        # Reserved env keys
        for reserved in ("PATH", "HOME", "TMPDIR", "TZ", "LC_ALL", "SOURCE_DATE_EPOCH"):
            err = assert_invalid(
                verirun.PipelineBuilder().add_task(
                    task_id="t", executable="sh", env={reserved: "override"}
                )
            )
            self.assertIn(reserved, str(err))

        # Unsafe relative paths in inputs and outputs. Dot
        # components and empty components are not here: they
        # normalize away, as they do at the CLI, and are pinned
        # as accepted spellings in
        # test_pipeline_builder_normalizes_path_spellings.
        unsafe_paths = (
            "",
            "/etc/passwd",
            "C:/temp/out.txt",
            "dir\\file.txt",
            ".",
            "..",
            "../escape.txt",
            "dir/../escape.txt",
            # A component made only of spaces and dots is
            # stripped to nothing by Win32 and would name the
            # parent directory (INV-DAG-11).
            "...",
            " ",
            "a/.../b",
            "x/...",
        )
        for bad_path in unsafe_paths:
            assert_invalid(
                verirun.PipelineBuilder().add_task(
                    task_id="t", executable="sh", inputs=[bad_path]
                )
            )
            assert_invalid(
                verirun.PipelineBuilder().add_task(
                    task_id="t", executable="sh", outputs=[bad_path]
                )
            )

        # Duplicate inputs in one task and colliding outputs across tasks
        assert_invalid(
            verirun.PipelineBuilder().add_task(
                task_id="t", executable="sh", inputs=["same.txt", "same.txt"]
            )
        )
        assert_invalid(
            verirun.PipelineBuilder()
            .add_task(task_id="a", executable="sh", outputs=["shared/out.txt"])
            .add_task(task_id="b", executable="sh", outputs=["shared/out.txt"])
        )

        # Collisions the CLI refuses under INV-DAG-7, 8, 9, and 10:
        # the builder refuses them upfront too.
        assert_invalid(
            verirun.PipelineBuilder()
            .add_task(task_id="a", executable="sh", outputs=["Out.txt"])
            .add_task(task_id="b", executable="sh", outputs=["out.txt"])
        )
        assert_invalid(
            verirun.PipelineBuilder()
            .add_task(task_id="a", executable="sh", outputs=["a.txt "])
            .add_task(task_id="b", executable="sh", outputs=["a.txt"])
        )
        assert_invalid(
            verirun.PipelineBuilder().add_task(
                task_id="t", executable="sh", inputs=["In.txt", "in.txt"]
            )
        )
        assert_invalid(
            verirun.PipelineBuilder().add_task(
                task_id="t", executable="sh", inputs=["a.txt ", "a.txt"]
            )
        )
        assert_invalid(
            verirun.PipelineBuilder()
            .add_task(task_id="Build", executable="sh")
            .add_task(task_id="build", executable="sh")
        )
        assert_invalid(
            verirun.PipelineBuilder()
            .add_task(task_id="build", executable="sh")
            .add_task(task_id="build ", executable="sh")
        )
        assert_invalid(
            verirun.PipelineBuilder().add_task(task_id="...", executable="sh")
        )

        # Collisions under the widened fold: the NTFS upcase
        # table folds long s to S, final sigma to capital
        # sigma, and dotless i to I, so pairs differing only in
        # those spellings are refused like any other case
        # collision.
        assert_invalid(
            verirun.PipelineBuilder()
            .add_task(task_id="a", executable="sh", outputs=["ſong.txt"])
            .add_task(task_id="b", executable="sh", outputs=["song.txt"])
        )
        assert_invalid(
            verirun.PipelineBuilder()
            .add_task(task_id="a", executable="sh", outputs=["aς.txt"])
            .add_task(task_id="b", executable="sh", outputs=["aσ.txt"])
        )
        assert_invalid(
            verirun.PipelineBuilder().add_task(
                task_id="t", executable="sh", inputs=["ıtem.txt", "item.txt"]
            )
        )
        assert_invalid(
            verirun.PipelineBuilder()
            .add_task(task_id="taſk", executable="sh")
            .add_task(task_id="task", executable="sh")
        )

        # Collisions under the general fold, which runs
        # through the upcase form: the micro sign folds to mu
        # and the Greek symbol variants fold to the letters
        # they vary, so pairs differing only in those
        # spellings are refused the same way.
        assert_invalid(
            verirun.PipelineBuilder()
            .add_task(task_id="a", executable="sh", outputs=["µ.txt"])
            .add_task(task_id="b", executable="sh", outputs=["μ.txt"])
        )
        assert_invalid(
            verirun.PipelineBuilder()
            .add_task(task_id="µtask", executable="sh")
            .add_task(task_id="μtask", executable="sh")
        )
        assert_invalid(
            verirun.PipelineBuilder().add_task(
                task_id="t", executable="sh", inputs=["ϰ.txt", "κ.txt"]
            )
        )

        # Reserved env keys under the case fold, the comparison
        # the CLI makes. Environment lookup on Windows is
        # case-insensitive, and keys spelled with a divergent
        # letter are refused as the fixed key they resemble.
        for folded in ("Path", "home", "tz", "ſource_date_epoch", "tmpdır"):
            err = assert_invalid(
                verirun.PipelineBuilder().add_task(
                    task_id="t", executable="sh", env={folded: "override"}
                )
            )
            self.assertIn(folded, str(err))

        # Unknown dependency, self-dependency, and multi-node cycles
        assert_invalid(
            verirun.PipelineBuilder().add_task(
                task_id="a", executable="sh", depends_on=["missing"]
            )
        )
        assert_invalid(
            verirun.PipelineBuilder().add_task(
                task_id="self", executable="sh", depends_on=["self"]
            )
        )
        cycle_err = assert_invalid(
            verirun.PipelineBuilder()
            .add_task(task_id="setup", executable="sh")
            .add_task(task_id="alpha", executable="sh", depends_on=["setup", "gamma"])
            .add_task(task_id="beta", executable="sh", depends_on=["alpha"])
            .add_task(task_id="gamma", executable="sh", depends_on=["beta"])
        )
        self.assertIn("alpha, beta, gamma", str(cycle_err))

    def test_fold_corrections_cover_the_measured_skew(self) -> None:
        # The shipped table equals the literal measurement
        # above, so a corrupted or truncated entry fails here
        # against a second writing, and every literal entry
        # folds to its core partner through the SDK fold,
        # whatever Unicode table the running Python carries.
        # The core suite pins the same entries from its side.
        self.assertEqual(verirun._FOLD_CORRECTIONS, _EXPECTED_FOLD_CORRECTIONS)
        self.assertEqual(len(verirun._FOLD_CORRECTIONS), 115)
        for ch, partner in _EXPECTED_FOLD_CORRECTIONS.items():
            self.assertEqual(verirun._case_folded(ch), partner)
            self.assertEqual(verirun._case_folded(partner), partner)

        # The wiring: a corrected pair collides at validation
        # like any other fold pair, on a runtime whose own
        # table folds the first spelling to identity.
        with self.assertRaises(verirun.VerirunError) as ctx:
            (
                verirun.PipelineBuilder()
                .add_task(
                    task_id="t",
                    executable="sh",
                    inputs=["\u1c89tem.txt", "\u1c8atem.txt"],
                )
                .validate()
            )
        self.assertEqual(ctx.exception.kind, "invalid_spec")

    def test_pipeline_builder_normalizes_path_spellings(self) -> None:
        # Spellings the CLI normalizes (dot components, empty
        # components, a trailing separator) validate here too,
        # and two spellings of one path collide after
        # normalization, as they do at the CLI.
        builder = verirun.PipelineBuilder().add_task(
            task_id="t",
            executable="sh",
            inputs=["./seed.txt", "dir//data.txt"],
            outputs=["out/"],
        )
        self.assertEqual(builder.validate(), ("t",))

        def assert_invalid(builder: verirun.PipelineBuilder) -> None:
            with self.assertRaises(verirun.VerirunError) as ctx:
                builder.validate()
            self.assertEqual(ctx.exception.kind, "invalid_spec")

        assert_invalid(
            verirun.PipelineBuilder()
            .add_task(task_id="a", executable="sh", outputs=["a/./b.txt"])
            .add_task(task_id="b", executable="sh", outputs=["a/b.txt"])
        )
        assert_invalid(
            verirun.PipelineBuilder().add_task(
                task_id="t", executable="sh", inputs=["x.txt", "./x.txt"]
            )
        )

    def test_pipeline_builder_run_and_run_tasks_end_to_end(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            seed_file = root / "seed.txt"
            seed_file.write_text("alpha beta\n", encoding="utf-8")

            exe1, args1 = _shell_copy_cmd("seed.txt", "stage1.txt")
            exe2, args2 = _shell_copy_cmd("stage1.txt", "final.txt")

            builder = (
                verirun.PipelineBuilder()
                .add_task(
                    task_id="stage_one",
                    executable=exe1,
                    args=args1,
                    env={"PIPELINE_STAGE": "1"},
                    inputs=["seed.txt"],
                    outputs=["stage1.txt"],
                )
                .add_task(
                    task_id="stage_two",
                    executable=exe2,
                    args=args2,
                    env={"PIPELINE_STAGE": "2"},
                    inputs=["stage1.txt"],
                    outputs=["final.txt"],
                    depends_on=["stage_one"],
                )
            )
            self.assertEqual(builder.validate(), ("stage_one", "stage_two"))

            cas_builder = root / "cas-builder"
            work_builder = root / "work-builder"
            built_run = builder.run(
                cas=cas_builder,
                work=work_builder,
                inputs={"seed.txt": seed_file},
                pin_manifest=True,
                check=True,
            )
            self.assertTrue(built_run.passed)
            self.assertTrue(built_run.pinned)
            self.assertEqual(
                tuple(t.task_id for t in built_run.tasks),
                ("stage_one", "stage_two"),
            )
            verified = verirun.verify(built_run.manifest, cas=cas_builder)
            self.assertTrue(verified.verified)

            cas_helper = root / "cas-helper"
            work_helper = root / "work-helper"
            helper_run = verirun.run_tasks(
                [
                    builder.tasks[0],
                    builder.tasks[1].to_dict(),
                ],
                cas=cas_helper,
                work=work_helper,
                inputs={"seed.txt": seed_file},
                jobs=2,
                check=True,
            )
            self.assertEqual(built_run.manifest, helper_run.manifest)

    def test_end_to_end_run_verify_diff_gc_and_tamper_conviction(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            cas = root / "cas"
            work = root / "work"
            seed_file = root / "seed.txt"
            seed_file.write_text("hello verirun\n", encoding="utf-8")

            if os.name == "nt":
                executable = "cmd"
                args = ["/C", "copy inputs\\seed.txt outputs\\loud.txt >NUL"]
            else:
                executable = "sh"
                args = ["-c", "tr a-z A-Z < inputs/seed.txt > outputs/loud.txt"]

            spec_path = root / "pipeline.json"
            spec = {
                "tasks": [
                    {
                        "task_id": "upper",
                        "executable": executable,
                        "args": args,
                        "env": {},
                        "inputs": ["seed.txt"],
                        "outputs": ["loud.txt"],
                        "depends_on": [],
                    }
                ]
            }
            spec_path.write_text(json.dumps(spec), encoding="utf-8")

            first = verirun.run(
                spec_path,
                cas=cas,
                work=work,
                inputs={"seed.txt": seed_file},
                pin_manifest=True,
                check=True,
            )
            self.assertTrue(first.passed)
            self.assertTrue(first.pinned)
            self.assertEqual(first.tasks[0].status, "succeeded")

            second = verirun.run(
                spec_path,
                cas=cas,
                work=work,
                inputs={"seed.txt": seed_file},
                jobs=4,
                check=True,
            )
            self.assertNotEqual(first.manifest, second.manifest)
            self.assertEqual(second.tasks[0].status, "cached")

            cold_again = verirun.run(
                spec_path,
                cas=root / "cas-fresh",
                work=root / "work-fresh",
                inputs={"seed.txt": seed_file},
                jobs=4,
                check=True,
            )
            self.assertEqual(first.manifest, cold_again.manifest)

            verified = verirun.verify(first.manifest, cas=cas)
            self.assertTrue(verified.verified)

            shown = verirun.show(first.manifest, cas=cas)
            self.assertEqual(shown.merkle_root, verified.merkle_root)
            artifact_digest = shown.tasks[0].artifacts[0].digest

            diff_res = verirun.diff(first.manifest, second.manifest, cas=cas)
            self.assertFalse(diff_res.equivalent)
            self.assertEqual(diff_res.exit_code, 1)
            self.assertTrue(diff_res.differences[0].fields.status)
            self.assertFalse(diff_res.differences[0].fields.artifacts)

            same_diff = verirun.diff(first.manifest, first.manifest, cas=cas)
            self.assertTrue(same_diff.equivalent)
            self.assertEqual(same_diff.exit_code, 0)

            gc_plan = verirun.gc(cas=cas, grace_secs=0, dry_run=True)
            self.assertTrue(gc_plan.dry_run)
            self.assertGreaterEqual(gc_plan.reachable, 1)

            unpinned = verirun.unpin(first.manifest, cas=cas)
            self.assertFalse(unpinned.pinned)

            blob_path = next(cas.rglob(f"*{artifact_digest[2:]}"))
            os.chmod(blob_path, stat.S_IRUSR | stat.S_IWUSR)
            raw = bytearray(blob_path.read_bytes())
            raw[0] ^= 0x01
            blob_path.write_bytes(bytes(raw))

            with self.assertRaises(verirun.VerirunError) as ctx:
                verirun.verify(first.manifest, cas=cas)
            self.assertEqual(ctx.exception.exit_code, 2)
            self.assertEqual(ctx.exception.kind, "blob_mismatch")


    def test_check_mode_raises_with_failures_in_message(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            spec_path = root / "pipeline.json"
            spec = {
                "tasks": [
                    {
                        "task_id": "boom",
                        "executable": "verirun-no-such-executable",
                        "args": [],
                        "env": {},
                        "inputs": [],
                        "outputs": [],
                        "depends_on": [],
                    }
                ]
            }
            spec_path.write_text(json.dumps(spec), encoding="utf-8")

            with self.assertRaises(verirun.VerirunError) as ctx:
                verirun.run(
                    spec_path, cas=root / "cas", work=root / "work", check=True
                )
            self.assertEqual(ctx.exception.exit_code, 1)
            self.assertIn("boom", str(ctx.exception))
            self.assertEqual(ctx.exception.payload, {})

    def test_check_mode_exit_code_failure_uses_the_generic_message(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            if os.name == "nt":
                executable = "cmd"
                args = ["/C", "exit 3"]
            else:
                executable = "sh"
                args = ["-c", "exit 3"]
            spec_path = root / "pipeline.json"
            spec = {
                "tasks": [
                    {
                        "task_id": "boom",
                        "executable": executable,
                        "args": args,
                        "env": {},
                        "inputs": [],
                        "outputs": [],
                        "depends_on": [],
                    }
                ]
            }
            spec_path.write_text(json.dumps(spec), encoding="utf-8")

            with self.assertRaises(verirun.VerirunError) as ctx:
                verirun.run(
                    spec_path, cas=root / "cas", work=root / "work", check=True
                )
            self.assertEqual(ctx.exception.exit_code, 1)
            self.assertEqual(str(ctx.exception), "verirun run failed (task failure)")
            self.assertEqual(ctx.exception.payload, {})

    def test_export_verify_bundle_and_import_sdk_roundtrip(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            cas_src = root / "cas-src"
            cas_dst = root / "cas-dst"
            cas_bad = root / "cas-bad"
            seed = root / "seed.txt"
            seed.write_text("bundle payload\n", encoding="utf-8")
            exe, args = _shell_copy_cmd("seed.txt", "copied.txt")

            run_res = (
                verirun.PipelineBuilder()
                .add_task(
                    task_id="copy",
                    executable=exe,
                    args=args,
                    inputs=["seed.txt"],
                    outputs=["copied.txt"],
                )
                .run(cas=cas_src, work=root / "work", inputs={"seed.txt": seed})
            )
            bundle_path = root / "artifact.vrb"
            exported = verirun.export_bundle(
                run_res.manifest, cas=cas_src, output=bundle_path
            )
            self.assertEqual(exported.manifest, run_res.manifest)
            self.assertTrue(bundle_path.is_file())

            verified = verirun.verify_bundle(bundle_path)
            self.assertTrue(verified.verified)
            self.assertEqual(verified.manifest, run_res.manifest)

            imported = verirun.import_bundle(bundle_path, cas=cas_dst, pin=True)
            self.assertEqual(imported.manifest, run_res.manifest)
            self.assertTrue(imported.pinned)
            dst_verified = verirun.verify(run_res.manifest, cas=cas_dst)
            self.assertTrue(dst_verified.verified)

            cas_plain = root / "cas-plain"
            imported_plain = verirun.import_bundle(bundle_path, cas=cas_plain)
            self.assertEqual(imported_plain.manifest, run_res.manifest)
            self.assertFalse(imported_plain.pinned)

            bad_bundle = root / "tampered.vrb"
            raw = bytearray(bundle_path.read_bytes())
            raw[-1] ^= 0x01
            bad_bundle.write_bytes(bytes(raw))
            with self.assertRaises(verirun.VerirunError) as ctx:
                verirun.import_bundle(bad_bundle, cas=cas_bad)
            self.assertEqual(ctx.exception.exit_code, 2)
            self.assertFalse(cas_bad.exists())
            with self.assertRaises(verirun.VerirunError) as ctx:
                verirun.verify_bundle(bad_bundle)
            self.assertEqual(ctx.exception.exit_code, 2)

    def test_read_blob_failure_message_carries_no_seed_line(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            cas = root / "cas"
            seed = root / "seed.txt"
            seed.write_text("payload\n", encoding="utf-8")
            exe, args = _shell_copy_cmd("seed.txt", "copied.txt")
            (
                verirun.PipelineBuilder()
                .add_task(
                    task_id="copy",
                    executable=exe,
                    args=args,
                    inputs=["seed.txt"],
                    outputs=["copied.txt"],
                )
                .run(cas=cas, work=root / "work", inputs={"seed.txt": seed})
            )
            with self.assertRaises(verirun.VerirunError) as ctx:
                verirun.read_blob("0" * 64, cas=cas)
            self.assertEqual(ctx.exception.exit_code, 2)
            message = str(ctx.exception)
            self.assertTrue(message.startswith("error:"))
            self.assertNotIn("seed:", message)

    def test_read_blob_artifact_logs_extract_and_diff_ignore_cache_status(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            cas = root / "cas"
            seed = root / "seed.txt"
            seed.write_bytes(b"inspect me\n")
            exe, args = _shell_copy_cmd("seed.txt", "out.txt")

            cold = (
                verirun.PipelineBuilder()
                .add_task(
                    task_id="copy",
                    executable=exe,
                    args=args,
                    inputs=["seed.txt"],
                    outputs=["out.txt"],
                )
                .run(cas=cas, work=root / "work-1", inputs={"seed.txt": seed})
            )
            warm = (
                verirun.PipelineBuilder()
                .add_task(
                    task_id="copy",
                    executable=exe,
                    args=args,
                    inputs=["seed.txt"],
                    outputs=["out.txt"],
                )
                .run(cas=cas, work=root / "work-2", inputs={"seed.txt": seed})
            )
            raw_diff = verirun.diff(cold.manifest, warm.manifest, cas=cas)
            self.assertFalse(raw_diff.equivalent)
            ign_diff = verirun.diff(
                cold.manifest, warm.manifest, cas=cas, ignore_cache_status=True
            )
            self.assertTrue(ign_diff.equivalent)

            manifest_summary = verirun.show(cold.manifest, cas=cas)
            art_digest = manifest_summary.tasks[0].artifacts[0].digest
            self.assertEqual(
                verirun.read_blob(art_digest, cas=cas), b"inspect me\n"
            )
            self.assertEqual(
                verirun.read_artifact(cold.manifest, "copy", "out.txt", cas=cas),
                b"inspect me\n",
            )
            logs = verirun.read_logs(cold.manifest, "copy", cas=cas, stream="both")
            self.assertEqual(logs.stdout, "")
            self.assertEqual(logs.stderr, "")

            out_dir = root / "extracted"
            ext = verirun.extract(cold.manifest, out_dir, cas=cas)
            self.assertEqual(len(ext.extracted_files), 1)
            self.assertEqual((out_dir / "out.txt").read_bytes(), b"inspect me\n")
            with self.assertRaises(verirun.VerirunError) as ctx:
                verirun.extract(cold.manifest, out_dir, cas=cas)
            self.assertEqual(ctx.exception.exit_code, 3)
            ext_forced = verirun.extract(
                cold.manifest, out_dir, cas=cas, force=True
            )
            self.assertEqual(ext_forced.total_bytes, len(b"inspect me\n"))

    def test_infer_dependencies_and_python_script_events_attest_explain_and_graph(
        self,
    ) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            cas = root / "cas"
            seed = root / "raw.json"
            seed.write_text(json.dumps({"values": [10, 20, 30]}), encoding="utf-8")

            pipeline = (
                verirun.PipelineBuilder()
                .add_python_script(
                    "prepare",
                    """
                    import json, pathlib
                    data = json.loads(pathlib.Path("inputs/raw.json").read_text())
                    pathlib.Path("outputs/doubled.json").write_text(
                        json.dumps([x * 2 for x in data["values"]])
                    )
                    """,
                    inputs=["raw.json"],
                    outputs=["doubled.json"],
                )
                .add_python_script(
                    "summarize",
                    """
                    import json, pathlib
                    vals = json.loads(pathlib.Path("inputs/doubled.json").read_text(encoding="utf-8"))
                    pathlib.Path("outputs/total.txt").write_bytes(
                        f"{sum(vals)}\\n".encode("utf-8")
                    )
                    """,
                    inputs=["doubled.json"],
                    outputs=["total.txt"],
                )
            )
            self.assertEqual(pipeline.tasks[1].depends_on, ("prepare",))
            self.assertEqual(pipeline.validate(), ("prepare", "summarize"))

            mmd = pipeline.graph()
            self.assertEqual(mmd.format, "mermaid")
            self.assertEqual(mmd.order, ("prepare", "summarize"))
            self.assertEqual(len(mmd.edges), 1)
            self.assertEqual(mmd.edges[0].from_task, "prepare")
            self.assertEqual(mmd.edges[0].to_task, "summarize")
            self.assertEqual(mmd.edges[0].artifacts, ("doubled.json",))

            dot = pipeline.graph(fmt="dot")
            self.assertTrue(dot.graph.startswith("digraph verirun {"))

            cold = pipeline.run(
                cas=cas,
                work=root / "work-1",
                inputs={"raw.json": seed},
                events=True,
                pin_manifest=True,
                check=True,
            )
            self.assertEqual(len(cold.events), 4)
            self.assertEqual(cold.events[0].event, "task_started")
            self.assertEqual(cold.events[1].status, "succeeded")
            self.assertEqual(
                verirun.read_artifact(
                    cold.manifest, "summarize", "total.txt", cas=cas
                ),
                b"120\n",
            )

            att = verirun.attest(cold.manifest, cas=cas)
            self.assertEqual(att.format, "in-toto")
            self.assertEqual(
                att.builder_id,
                "https://github.com/david-engelmann/verirun/attest/v1",
            )
            self.assertEqual(att.subject_count, 3)
            self.assertIsNotNone(att.attestation)
            assert att.attestation is not None
            self.assertEqual(
                att.attestation["_type"], "https://in-toto.io/Statement/v1"
            )

            dsse_file = root / "att.dsse.json"
            dsse = verirun.attest(
                cold.manifest,
                cas=cas,
                builder_id="https://example.org/py-sdk",
                dsse=True,
                output=dsse_file,
            )
            self.assertEqual(dsse.format, "dsse")
            self.assertEqual(dsse.builder_id, "https://example.org/py-sdk")
            self.assertEqual(dsse.output, str(dsse_file))
            envelope = json.loads(dsse_file.read_text(encoding="utf-8"))
            self.assertEqual(
                envelope["payloadType"], "application/vnd.in-toto+json"
            )

            exp_hit = pipeline.explain(
                cas=cas, against=cold.manifest, inputs={"raw.json": seed}
            )
            self.assertEqual(
                [t.disposition for t in exp_hit.tasks],
                ["cache_hit", "cache_hit"],
            )

            seed_v2 = root / "raw-v2.json"
            seed_v2.write_text(json.dumps({"values": [10, 25, 30]}), encoding="utf-8")
            exp_changed = pipeline.explain(
                cas=cas, against=cold.manifest, inputs={"raw.json": seed_v2}
            )
            self.assertEqual(
                [t.disposition for t in exp_changed.tasks],
                ["spec_or_input_changed", "upstream_changed"],
            )
            self.assertEqual(exp_changed.removed_tasks, ())

            prepare_only = (
                verirun.PipelineBuilder()
                .add_python_script(
                    "prepare",
                    """
                    import json, pathlib
                    data = json.loads(pathlib.Path("inputs/raw.json").read_text())
                    pathlib.Path("outputs/doubled.json").write_text(
                        json.dumps([x * 2 for x in data["values"]])
                    )
                    """,
                    inputs=["raw.json"],
                    outputs=["doubled.json"],
                )
            )
            exp_removed = prepare_only.explain(
                cas=cas, against=cold.manifest, inputs={"raw.json": seed}
            )
            self.assertEqual(exp_removed.removed_tasks, ("summarize",))

    def test_manual_infer_dependencies_wires_explicit_sh_tasks(self) -> None:
        exe, args = _shell_copy_cmd("a.txt", "b.txt")
        builder = (
            verirun.PipelineBuilder()
            .add_task(
                task_id="step1",
                executable=exe,
                args=args,
                inputs=["a.txt"],
                outputs=["b.txt"],
            )
            .add_task(
                task_id="step2",
                executable=exe,
                args=_shell_copy_cmd("b.txt", "c.txt")[1],
                inputs=["b.txt"],
                outputs=["c.txt"],
            )
            .infer_dependencies()
        )
        self.assertEqual(builder.tasks[1].depends_on, ("step1",))
        with self.assertRaises(verirun.VerirunError):
            verirun.PipelineBuilder().add_python_script("empty", "   \n")


if __name__ == "__main__":
    unittest.main()
