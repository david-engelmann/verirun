//! Deterministic shell completion scripts for `verirun`.
//!
//! Generates static completion definitions for `bash`, `zsh`,
//! `fish`, and `powershell` without adding external build or
//! runtime dependencies. Every script covers the full subcommand
//! and option surface of `verirun`.

use std::fmt;
use std::str::FromStr;

use crate::CliError;

/// Supported interactive shells for completion script generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Shell {
    /// GNU Bourne-Again Shell (`bash`).
    Bash,
    /// Z shell (`zsh`).
    Zsh,
    /// Friendly interactive shell (`fish`).
    Fish,
    /// PowerShell (`powershell`).
    PowerShell,
}

impl Shell {
    /// Canonical lowercase name of this shell (`"bash"`, `"zsh"`,
    /// `"fish"`, or `"powershell"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Bash => "bash",
            Self::Zsh => "zsh",
            Self::Fish => "fish",
            Self::PowerShell => "powershell",
        }
    }
}

impl fmt::Display for Shell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Shell {
    type Err = CliError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        if raw.eq_ignore_ascii_case("bash") {
            Ok(Self::Bash)
        } else if raw.eq_ignore_ascii_case("zsh") {
            Ok(Self::Zsh)
        } else if raw.eq_ignore_ascii_case("fish") {
            Ok(Self::Fish)
        } else if raw.eq_ignore_ascii_case("powershell") {
            Ok(Self::PowerShell)
        } else {
            Err(CliError::Argument {
                detail: format!(
                    "unsupported shell {raw:?} (expected bash, zsh, fish, or powershell)"
                ),
            })
        }
    }
}

/// Returns the deterministic completion script for `shell`.
///
/// Each script registers tab completions for the full subcommand
/// and option surface the CLI parser defines, including the
/// parser's own `help` subcommand.
#[must_use]
pub const fn completions_script(shell: Shell) -> &'static str {
    match shell {
        Shell::Bash => BASH_SCRIPT,
        Shell::Zsh => ZSH_SCRIPT,
        Shell::Fish => FISH_SCRIPT,
        Shell::PowerShell => POWERSHELL_SCRIPT,
    }
}

const BASH_SCRIPT: &str = r#"_verirun() {
    local i cur prev cmd
    COMPREPLY=()
    cur="${COMP_WORDS[COMP_CWORD]}"
    prev="${COMP_WORDS[COMP_CWORD-1]}"
    cmd=""

    i=1
    while [ "$i" -lt "$COMP_CWORD" ]; do
        case "${COMP_WORDS[$i]}" in
            --cas|--work|--jobs|--input|--grace-secs|--seed|--output|--task|--artifact|--stream|--out|--builder-id|--against|--format)
                i=$((i + 2))
                continue
                ;;
            run|verify|show|diff|cat|logs|extract|pin|unpin|export|verify-bundle|import|attest|explain|graph|gc|completions|help)
                cmd="${COMP_WORDS[$i]}"
                break
                ;;
        esac
        i=$((i + 1))
    done

    case "$prev" in
        --cas|--work|--out)
            COMPREPLY=( $(compgen -d -- "$cur") )
            return 0
            ;;
        --output)
            COMPREPLY=( $(compgen -f -- "$cur") )
            return 0
            ;;
        --stream)
            COMPREPLY=( $(compgen -W "stdout stderr both" -- "$cur") )
            return 0
            ;;
        --format)
            COMPREPLY=( $(compgen -W "mermaid dot" -- "$cur") )
            return 0
            ;;
        --jobs|--input|--grace-secs|--seed|--task|--artifact|--builder-id|--against)
            return 0
            ;;
    esac

    if [ -z "$cmd" ]; then
        if [[ "$cur" == -* ]]; then
            COMPREPLY=( $(compgen -W "--seed --help -h --version -V" -- "$cur") )
        else
            COMPREPLY=( $(compgen -W "run verify show diff cat logs extract pin unpin export verify-bundle import attest explain graph gc completions help" -- "$cur") )
        fi
        return 0
    fi

    case "$cmd" in
        run)
            if [[ "$cur" == -* ]]; then
                COMPREPLY=( $(compgen -W "--cas --work --jobs --input --pin --events --json --seed --help -h" -- "$cur") )
            else
                COMPREPLY=( $(compgen -f -- "$cur") )
            fi
            ;;
        verify|show|pin|unpin)
            COMPREPLY=( $(compgen -W "--cas --json --seed --help -h" -- "$cur") )
            ;;
        attest)
            COMPREPLY=( $(compgen -W "--cas --builder-id --output --dsse --json --seed --help -h" -- "$cur") )
            ;;
        explain)
            if [[ "$cur" == -* ]]; then
                COMPREPLY=( $(compgen -W "--cas --against --input --json --seed --help -h" -- "$cur") )
            else
                COMPREPLY=( $(compgen -f -- "$cur") )
            fi
            ;;
        graph)
            if [[ "$cur" == -* ]]; then
                COMPREPLY=( $(compgen -W "--format --json --seed --help -h" -- "$cur") )
            else
                COMPREPLY=( $(compgen -f -- "$cur") )
            fi
            ;;
        export)
            COMPREPLY=( $(compgen -W "--cas --output --json --seed --help -h" -- "$cur") )
            ;;
        verify-bundle)
            if [[ "$cur" == -* ]]; then
                COMPREPLY=( $(compgen -W "--json --seed --help -h" -- "$cur") )
            else
                COMPREPLY=( $(compgen -f -- "$cur") )
            fi
            ;;
        import)
            if [[ "$cur" == -* ]]; then
                COMPREPLY=( $(compgen -W "--cas --pin --json --seed --help -h" -- "$cur") )
            else
                COMPREPLY=( $(compgen -f -- "$cur") )
            fi
            ;;
        diff)
            COMPREPLY=( $(compgen -W "--cas --ignore-cache-status --json --seed --help -h" -- "$cur") )
            ;;
        cat)
            COMPREPLY=( $(compgen -W "--cas --task --artifact --output --seed --help -h" -- "$cur") )
            ;;
        logs)
            COMPREPLY=( $(compgen -W "--cas --task --stream --json --seed --help -h" -- "$cur") )
            ;;
        extract)
            COMPREPLY=( $(compgen -W "--cas --out --task --force --json --seed --help -h" -- "$cur") )
            ;;
        gc)
            COMPREPLY=( $(compgen -W "--cas --grace-secs --dry-run --json --seed --help -h" -- "$cur") )
            ;;
        completions)
            if [[ "$cur" == -* ]]; then
                COMPREPLY=( $(compgen -W "--json --seed --help -h" -- "$cur") )
            else
                COMPREPLY=( $(compgen -W "bash zsh fish powershell" -- "$cur") )
            fi
            ;;
        help)
            COMPREPLY=( $(compgen -W "run verify show diff cat logs extract pin unpin export verify-bundle import attest explain graph gc completions help" -- "$cur") )
            ;;
    esac
    return 0
}

complete -F _verirun verirun
"#;

const ZSH_SCRIPT: &str = r#"#compdef verirun

_verirun() {
    local context state state_descr line
    typeset -A opt_args

    local -a commands
    commands=(
        'run:Run a run file and print the manifest digest'
        'verify:Verify a manifest and everything it names'
        'show:Verify a manifest and print its task records'
        'diff:Verify two manifests and compare their records'
        'cat:Stream a verified blob or task artifact from the store'
        'logs:Stream verified task stdout/stderr logs from a manifest'
        'extract:Verify a manifest and extract its declared artifacts into a directory'
        'pin:Verify a manifest and pin it against garbage collection'
        'unpin:Remove a manifest garbage collection pin'
        'export:Package a verified manifest and its blobs into a VRB1 bundle'
        'verify-bundle:Verify a standalone VRB1 bundle offline'
        'import:Verify a VRB1 bundle and import it into a store'
        'attest:Emit deterministic in-toto v1 / SLSA Provenance v1.0 attestation'
        'explain:Explain cache hits and invalidations against a baseline manifest'
        'graph:Validate a run file and render its dependency DAG'
        'gc:Collect unreachable objects older than the grace threshold'
        'completions:Print shell completion script for bash, zsh, fish, or powershell'
        'help:Print this message or the help of the given subcommand(s)'
    )

    _arguments -C \
        '--seed=[The active seed, printed to stderr by every store command]:seed:' \
        '(-h --help)'{-h,--help}'[Print help]' \
        '(-V --version)'{-V,--version}'[Print version]' \
        '1: :->command' \
        '*:: :->args' && return 0

    case "$state" in
        command)
            _describe -t commands 'verirun command' commands
            ;;
        args)
            case "${line[1]}" in
                run)
                    _arguments \
                        '1:run file:_files' \
                        '--cas=[The content-addressed store directory]:cas directory:_files -/' \
                        '--work=[The directory holding task sandboxes]:work directory:_files -/' \
                        '--jobs=[Worker pool size]:jobs:' \
                        '*--input=[Bind a sandbox-relative input path to a host file]:binding:' \
                        '--pin[Pin the produced manifest so garbage collection preserves it]' \
                        '--events[Stream coordinator task lifecycle events as NDJSON to stderr]' \
                        '--json[Render the result as one JSON object]' \
                        '--seed=[The active seed, printed to stderr by every store command]:seed:' \
                        '(-h --help)'{-h,--help}'[Print help]'
                    ;;
                verify|show|pin|unpin)
                    _arguments \
                        '1:manifest digest:' \
                        '--cas=[The content-addressed store directory]:cas directory:_files -/' \
                        '--json[Render the result as one JSON object]' \
                        '--seed=[The active seed, printed to stderr by every store command]:seed:' \
                        '(-h --help)'{-h,--help}'[Print help]'
                    ;;
                export)
                    _arguments \
                        '1:manifest digest:' \
                        '--cas=[The content-addressed store directory]:cas directory:_files -/' \
                        '--output=[Output path for the portable VRB1 bundle]:bundle file:_files' \
                        '--json[Render the result as one JSON object]' \
                        '--seed=[The active seed, printed to stderr by every store command]:seed:' \
                        '(-h --help)'{-h,--help}'[Print help]'
                    ;;
                verify-bundle)
                    _arguments \
                        '1:bundle file:_files' \
                        '--json[Render the result as one JSON object]' \
                        '--seed=[The active seed, printed to stderr by every store command]:seed:' \
                        '(-h --help)'{-h,--help}'[Print help]'
                    ;;
                import)
                    _arguments \
                        '1:bundle file:_files' \
                        '--cas=[The content-addressed store directory]:cas directory:_files -/' \
                        '--pin[Pin the imported manifest so garbage collection preserves it]' \
                        '--json[Render the result as one JSON object]' \
                        '--seed=[The active seed, printed to stderr by every store command]:seed:' \
                        '(-h --help)'{-h,--help}'[Print help]'
                    ;;
                attest)
                    _arguments \
                        '1:manifest digest:' \
                        '--cas=[The content-addressed store directory]:cas directory:_files -/' \
                        '--builder-id=[Builder URI]:uri:' \
                        '--output=[Write attestation JSON to FILE]:output file:_files' \
                        '--dsse[Wrap Statement inside a DSSE envelope]' \
                        '--json[Render the result as one JSON object]' \
                        '--seed=[The active seed, printed to stderr by every store command]:seed:' \
                        '(-h --help)'{-h,--help}'[Print help]'
                    ;;
                explain)
                    _arguments \
                        '1:run file:_files' \
                        '--cas=[The content-addressed store directory]:cas directory:_files -/' \
                        '--against=[Baseline manifest digest]:digest:' \
                        '*--input=[Bind a sandbox-relative input path to a host file]:binding:' \
                        '--json[Render the result as one JSON object]' \
                        '--seed=[The active seed, printed to stderr by every store command]:seed:' \
                        '(-h --help)'{-h,--help}'[Print help]'
                    ;;
                graph)
                    _arguments \
                        '1:run file:_files' \
                        '--format=[Output graph notation]:format:(mermaid dot)' \
                        '--json[Render the result as one JSON object]' \
                        '--seed=[The active seed, printed to stderr by every store command]:seed:' \
                        '(-h --help)'{-h,--help}'[Print help]'
                    ;;
                diff)
                    _arguments \
                        '1:first manifest digest:' \
                        '2:second manifest digest:' \
                        '--cas=[The content-addressed store directory]:cas directory:_files -/' \
                        '--ignore-cache-status[Treat succeeded and cached statuses as equivalent]' \
                        '--json[Render the result as one JSON object]' \
                        '--seed=[The active seed, printed to stderr by every store command]:seed:' \
                        '(-h --help)'{-h,--help}'[Print help]'
                    ;;
                cat)
                    _arguments \
                        '1:digest:' \
                        '--cas=[The content-addressed store directory]:cas directory:_files -/' \
                        '--task=[Manifest task id]:task:' \
                        '--artifact=[Sandbox-relative artifact path]:artifact:' \
                        '--output=[Write verified bytes to FILE]:output file:_files' \
                        '--seed=[The active seed, printed to stderr by every store command]:seed:' \
                        '(-h --help)'{-h,--help}'[Print help]'
                    ;;
                logs)
                    _arguments \
                        '1:manifest digest:' \
                        '--cas=[The content-addressed store directory]:cas directory:_files -/' \
                        '--task=[Task id whose logs to read]:task:' \
                        '--stream=[Log stream to read]:stream:(stdout stderr both)' \
                        '--json[Render the result as one JSON object]' \
                        '--seed=[The active seed, printed to stderr by every store command]:seed:' \
                        '(-h --help)'{-h,--help}'[Print help]'
                    ;;
                extract)
                    _arguments \
                        '1:manifest digest:' \
                        '--cas=[The content-addressed store directory]:cas directory:_files -/' \
                        '--out=[Destination directory for extracted artifacts]:output directory:_files -/' \
                        '--task=[Extract only artifacts produced by this task]:task:' \
                        '--force[Overwrite existing destination files]' \
                        '--json[Render the result as one JSON object]' \
                        '--seed=[The active seed, printed to stderr by every store command]:seed:' \
                        '(-h --help)'{-h,--help}'[Print help]'
                    ;;
                gc)
                    _arguments \
                        '--cas=[The content-addressed store directory]:cas directory:_files -/' \
                        '--grace-secs=[Grace threshold in seconds]:seconds:' \
                        '--dry-run[Print the plan and delete nothing]' \
                        '--json[Render the result as one JSON object]' \
                        '--seed=[The active seed, printed to stderr by every store command]:seed:' \
                        '(-h --help)'{-h,--help}'[Print help]'
                    ;;
                completions)
                    _arguments \
                        '1:shell:(bash zsh fish powershell)' \
                        '--json[Render the result as one JSON object]' \
                        '--seed=[The active seed, printed to stderr by every store command]:seed:' \
                        '(-h --help)'{-h,--help}'[Print help]'
                    ;;
                help)
                    _arguments \
                        '1:command:(run verify show diff cat logs extract pin unpin export verify-bundle import attest explain graph gc completions help)' \
                        '--seed=[The active seed, printed to stderr by every store command]:seed:' \
                        '(-h --help)'{-h,--help}'[Print help]'
                    ;;
            esac
            ;;
    esac
}

if (( $+functions[compdef] )); then
    compdef _verirun verirun
fi
"#;

const FISH_SCRIPT: &str = r"# Fish completions for verirun
# Subcommands: run verify show diff cat logs extract pin unpin export verify-bundle import attest explain graph gc completions help
# Flags: --cas --work --jobs --input --pin --events --output --grace-secs --dry-run --ignore-cache-status --task --artifact --stream --out --force --builder-id --dsse --against --format --json --seed --help --version

function __verirun_subcommand
    set -l words (commandline -opc)
    set -l i 2
    set -l count (count $words)
    while test $i -le $count
        set -l w $words[$i]
        switch $w
            case --cas --work --jobs --input --output --grace-secs --seed --task --artifact --stream --out --builder-id --against --format
                set i (math $i + 2)
                continue
            case run verify show diff cat logs extract pin unpin export verify-bundle import attest explain graph gc completions help
                echo $w
                return 0
        end
        set i (math $i + 1)
    end
    return 1
end

function __verirun_needs_subcommand
    not __verirun_subcommand >/dev/null
end

function __verirun_using_subcommand
    set -l cmd (__verirun_subcommand)
    and contains -- $cmd $argv
end

complete -c verirun -l seed -r -d 'The active seed (--seed)'
complete -c verirun -s h -l help -d 'Print help (--help)'
complete -c verirun -n '__verirun_needs_subcommand' -s V -l version -d 'Print version (--version)'

complete -c verirun -n '__verirun_needs_subcommand' -f -a run -d 'Run a run file and print the manifest digest'
complete -c verirun -n '__verirun_needs_subcommand' -f -a verify -d 'Verify a manifest and everything it names'
complete -c verirun -n '__verirun_needs_subcommand' -f -a show -d 'Verify a manifest and print its task records'
complete -c verirun -n '__verirun_needs_subcommand' -f -a diff -d 'Verify two manifests and compare their records'
complete -c verirun -n '__verirun_needs_subcommand' -f -a cat -d 'Stream a verified blob or task artifact from the store'
complete -c verirun -n '__verirun_needs_subcommand' -f -a logs -d 'Stream verified task stdout/stderr logs from a manifest'
complete -c verirun -n '__verirun_needs_subcommand' -f -a extract -d 'Verify a manifest and extract its declared artifacts'
complete -c verirun -n '__verirun_needs_subcommand' -f -a pin -d 'Verify a manifest and pin it against garbage collection'
complete -c verirun -n '__verirun_needs_subcommand' -f -a unpin -d 'Remove a manifest garbage collection pin'
complete -c verirun -n '__verirun_needs_subcommand' -f -a export -d 'Package a verified manifest and its blobs into a VRB1 bundle'
complete -c verirun -n '__verirun_needs_subcommand' -f -a verify-bundle -d 'Verify a standalone VRB1 bundle offline'
complete -c verirun -n '__verirun_needs_subcommand' -f -a import -d 'Verify a VRB1 bundle and import it into a store'
complete -c verirun -n '__verirun_needs_subcommand' -f -a attest -d 'Emit deterministic in-toto v1 / SLSA Provenance v1.0 attestation'
complete -c verirun -n '__verirun_needs_subcommand' -f -a explain -d 'Explain cache hits and invalidations against a baseline manifest'
complete -c verirun -n '__verirun_needs_subcommand' -f -a graph -d 'Validate a run file and render its dependency DAG'
complete -c verirun -n '__verirun_needs_subcommand' -f -a gc -d 'Collect unreachable objects older than the grace threshold'
complete -c verirun -n '__verirun_needs_subcommand' -f -a completions -d 'Print shell completion script'
complete -c verirun -n '__verirun_needs_subcommand' -f -a help -d 'Print this message or the help of the given subcommand(s)'

complete -c verirun -n '__verirun_using_subcommand run verify show diff cat logs extract pin unpin export import attest explain gc' -l cas -r -a '(__fish_complete_directories)' -d 'Content-addressed store directory (--cas)'
complete -c verirun -n '__verirun_using_subcommand export cat attest' -l output -r -F -d 'Output file path (--output)'
complete -c verirun -n '__verirun_using_subcommand import' -l pin -d 'Pin imported manifest (--pin)'
complete -c verirun -n '__verirun_using_subcommand attest' -l builder-id -r -d 'Builder URI (--builder-id)'
complete -c verirun -n '__verirun_using_subcommand attest' -l dsse -d 'Wrap Statement inside a DSSE envelope (--dsse)'
complete -c verirun -n '__verirun_using_subcommand explain' -l against -r -d 'Baseline manifest digest (--against)'
complete -c verirun -n '__verirun_using_subcommand explain' -l input -r -d 'Bind sandbox input path to host file (--input)'
complete -c verirun -n '__verirun_using_subcommand graph' -l format -r -f -a 'mermaid dot' -d 'Output graph notation (--format)'
complete -c verirun -n '__verirun_using_subcommand diff' -l ignore-cache-status -d 'Treat succeeded and cached statuses as equivalent (--ignore-cache-status)'
complete -c verirun -n '__verirun_using_subcommand cat logs extract' -l task -r -d 'Task identifier (--task)'
complete -c verirun -n '__verirun_using_subcommand cat' -l artifact -r -d 'Sandbox-relative artifact path (--artifact)'
complete -c verirun -n '__verirun_using_subcommand logs' -l stream -r -f -a 'stdout stderr both' -d 'Log stream (--stream)'
complete -c verirun -n '__verirun_using_subcommand extract' -l out -r -a '(__fish_complete_directories)' -d 'Extraction destination directory (--out)'
complete -c verirun -n '__verirun_using_subcommand extract' -l force -d 'Overwrite existing files (--force)'
complete -c verirun -n '__verirun_using_subcommand run verify show diff logs extract pin unpin export verify-bundle import attest explain graph gc completions' -l json -d 'Render the result as one JSON object (--json)'

complete -c verirun -n '__verirun_using_subcommand run' -F -l work -r -a '(__fish_complete_directories)' -d 'Task sandbox directory (--work)'
complete -c verirun -n '__verirun_using_subcommand run' -l jobs -r -d 'Worker pool size (--jobs)'
complete -c verirun -n '__verirun_using_subcommand run' -l input -r -d 'Bind sandbox input path to host file (--input)'
complete -c verirun -n '__verirun_using_subcommand run' -l pin -d 'Pin produced manifest (--pin)'
complete -c verirun -n '__verirun_using_subcommand run' -l events -d 'Stream task lifecycle NDJSON events (--events)'

complete -c verirun -n '__verirun_using_subcommand verify show diff pin unpin' -f

complete -c verirun -n '__verirun_using_subcommand gc' -f -l grace-secs -r -d 'Grace threshold in seconds (--grace-secs)'
complete -c verirun -n '__verirun_using_subcommand gc' -f -l dry-run -d 'Print the plan and delete nothing (--dry-run)'

complete -c verirun -n '__verirun_using_subcommand completions' -f -a 'bash zsh fish powershell'
";

const POWERSHELL_SCRIPT: &str = r#"Register-ArgumentCompleter -Native -CommandName verirun -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)

    $elements = $commandAst.CommandElements | ForEach-Object { $_.Extent.Text }
    $subcommands = @('run', 'verify', 'show', 'diff', 'cat', 'logs', 'extract', 'pin', 'unpin', 'export', 'verify-bundle', 'import', 'attest', 'explain', 'graph', 'gc', 'completions', 'help')
    $activeSubcommand = $null

    for ($i = 1; $i -lt $elements.Count; $i++) {
        $token = $elements[$i]
        if ($token -eq $wordToComplete -and $i -eq ($elements.Count - 1)) {
            break
        }
        if ($token -in @('--cas', '--work', '--jobs', '--input', '--output', '--grace-secs', '--seed', '--task', '--artifact', '--stream', '--out', '--builder-id', '--against', '--format')) {
            $i++
            continue
        }
        if ($token -in $subcommands) {
            $activeSubcommand = $token
            break
        }
    }

    $candidates = if ($null -eq $activeSubcommand) {
        if ($wordToComplete.StartsWith('-')) {
            @('--seed', '--help', '-h', '--version', '-V')
        } else {
            $subcommands
        }
    } else {
        switch ($activeSubcommand) {
            'run' {
                if ($wordToComplete.StartsWith('-')) {
                    @('--cas', '--work', '--jobs', '--input', '--pin', '--events', '--json', '--seed', '--help', '-h')
                } else {
                    @(Get-ChildItem -Name "$wordToComplete*" -ErrorAction SilentlyContinue)
                }
            }
            'verify' { @('--cas', '--json', '--seed', '--help', '-h') }
            'show' { @('--cas', '--json', '--seed', '--help', '-h') }
            'diff' { @('--cas', '--ignore-cache-status', '--json', '--seed', '--help', '-h') }
            'cat' { @('--cas', '--task', '--artifact', '--output', '--seed', '--help', '-h') }
            'logs' { @('--cas', '--task', '--stream', '--json', '--seed', '--help', '-h') }
            'extract' { @('--cas', '--out', '--task', '--force', '--json', '--seed', '--help', '-h') }
            'pin' { @('--cas', '--json', '--seed', '--help', '-h') }
            'unpin' { @('--cas', '--json', '--seed', '--help', '-h') }
            'export' { @('--cas', '--output', '--json', '--seed', '--help', '-h') }
            'verify-bundle' { @('--json', '--seed', '--help', '-h') }
            'import' { @('--cas', '--pin', '--json', '--seed', '--help', '-h') }
            'attest' { @('--cas', '--builder-id', '--output', '--dsse', '--json', '--seed', '--help', '-h') }
            'explain' {
                if ($wordToComplete.StartsWith('-')) {
                    @('--cas', '--against', '--input', '--json', '--seed', '--help', '-h')
                } else {
                    @(Get-ChildItem -Name "$wordToComplete*" -ErrorAction SilentlyContinue)
                }
            }
            'graph' {
                if ($wordToComplete.StartsWith('-')) {
                    @('--format', '--json', '--seed', '--help', '-h')
                } else {
                    @(Get-ChildItem -Name "$wordToComplete*" -ErrorAction SilentlyContinue)
                }
            }
            'gc' { @('--cas', '--grace-secs', '--dry-run', '--json', '--seed', '--help', '-h') }
            'completions' {
                if ($wordToComplete.StartsWith('-')) {
                    @('--json', '--seed', '--help', '-h')
                } else {
                    @('bash', 'zsh', 'fish', 'powershell')
                }
            }
            'help' { @('run', 'verify', 'show', 'diff', 'cat', 'logs', 'extract', 'pin', 'unpin', 'export', 'verify-bundle', 'import', 'attest', 'explain', 'graph', 'gc', 'completions', 'help', '--help', '-h') }
            default { @() }
        }
    }

    $candidates | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object {
        [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)
    }
}
"#;
