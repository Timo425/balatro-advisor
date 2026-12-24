"""One agent conversation through another vendor's official CLI, for `tools/agent_play.py` beside Mistral Vibe:
Claude Code (`claude`), Antigravity (`agy`) or Codex (`codex`), each the owner's own sign-in on this machine
(in a Claude Code cloud session, `claude` on that session's own: 2026-12-21), run headless and unmodified (no
credentials copied or handed to other software).

The same contract as the vault's vibe_run.py `Session`: Session(cli, model, thinking, out, read=, hide=).start(),
then .turn(text) per message ({status, text, minutes, tokens, calls, usd}), .alive(), .close(); NotStarted
when no turn could be sent.

The sandbox is vibe_run's: bwrap with the whole filesystem read-only, a throwaway /tmp capped at 1 GiB, its own
process namespace, nice -n 19. Writable only: the CLI's own state folder, which it needs to sign in and keep
the conversation. Hidden besides `hide`: every earlier chat transcript on this machine (T3 Code's data, each
CLI's saved conversations, the vault, where the owner's notes on these runs are), and the CLI's user
instructions, so an agent reads neither earlier runs of the seed nor the owner's own rules.

- claude: one `claude -p --input-format stream-json` process for the run; tools Read and Bash, Bash allowed
  for `balatro-advisor` only (`--permission-mode dontAsk` refuses the rest); hooks and MCP servers off.
- agy: one `agy -p "" --input-format stream-json` process, `--no-server` (its own language server inside the
  sandbox, not the shared one outside), tools auto-approved as Vibe's are (the sandbox holds them).
- codex: a `codex exec --json` per turn, resumed by thread id (`codex exec resume`); its sessions go to a
  folder of the run's own. Untested end to end (2026-12-19: no quota to try).
"""
import json, os, re, select, subprocess, time
from pathlib import Path

HOME = Path.home()
CLAUDE_DIR = Path(os.environ.get("CLAUDE_CONFIG_DIR") or HOME / ".claude")
VAULT = Path("/media/timo/Storage/Proton Drive/Obsidian/Obsidian hoidla")
# Every machine-wide record of earlier chats; a folder gets an empty tmpfs, a file /dev/null.
CLAUDE_DIRS = dict.fromkeys([CLAUDE_DIR, HOME / ".claude", HOME / ".claude-main"])  # every account's folder
HIDE_ALL = [VAULT, HOME / ".t3/userdata",
            *(d / n for d in CLAUDE_DIRS for n in ("projects", "file-history", "plans", "sessions", "session-env",
                                                   "tasks", "skills", "CLAUDE.md")),
            HOME / ".gemini/antigravity/brain", HOME / ".gemini/antigravity/conversations",
            HOME / ".gemini/antigravity/conversation_summaries.db", HOME / ".gemini/antigravity/knowledge",
            HOME / ".gemini/antigravity/implicit", HOME / ".gemini/antigravity-cli/brain",
            HOME / ".gemini/antigravity-cli/conversations", HOME / ".gemini/antigravity-cli/conversation_summaries.db",
            HOME / ".gemini/antigravity-cli/implicit", HOME / ".gemini/GEMINI.md",
            HOME / ".codex/sessions", HOME / ".codex/archived_sessions", HOME / ".codex/history.jsonl", HOME / ".codex/AGENTS.md"]
WRITABLE = {"claude": [CLAUDE_DIR, HOME / ".claude.json"], "agy": [HOME / ".gemini", HOME / ".config/antigravity"],
            "codex": [HOME / ".codex"]}


class NotStarted(RuntimeError):
    """The CLI, its sign-in or the sandbox refused: no turn was sent."""


class Session:
    def __init__(self, cli, model, thinking, out, read=(), hide=(), user_instructions=False):
        if cli not in WRITABLE:
            raise NotStarted(f"no CLI {cli}")
        self.cli, self.model, self.thinking, self.out = cli, model, thinking, Path(out)
        self.read, self.hide = list(read), list(hide)
        self.out.mkdir(parents=True, exist_ok=True)
        self.proc, self.thread, self.usd, self.closed = None, None, 0.0, False
        self.sent, self.inputs_seen = 0, 0  # agy: messages sent, and its user_input steps seen (which turn a line is)

    def _box(self):
        box = ["bwrap", "--unshare-pid", "--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc",
               "--size", str(1 << 30), "--tmpfs", "/tmp", "--die-with-parent", "--new-session"]
        for w in WRITABLE[self.cli]:
            if w.exists():
                box += ["--bind", str(w.resolve()), str(w.resolve())]
        if self.cli == "codex":  # its sessions in the run's folder, so `resume` finds this run's and no other
            (self.out / "codex-sessions").mkdir(exist_ok=True)
        for h in self.hide + HIDE_ALL:
            p = Path(h).expanduser()
            if p.is_symlink():  # the owner's instruction files link into the vault, hidden already
                p = p.resolve()
                if VAULT in p.parents or not p.exists():
                    continue
            if p.is_file():
                box += ["--ro-bind", "/dev/null", str(p.absolute())]
            elif p.is_dir():
                box += ["--tmpfs", str(p.resolve())]
        if self.cli == "codex":
            box += ["--bind", str(self.out / "codex-sessions"), str(HOME / ".codex/sessions")]
        for r in self.read:
            p = str(Path(r).expanduser().resolve())
            box += ["--ro-bind", p, p]
        return box + ["--dir", "/tmp/work", "--chdir", "/tmp/work", "nice", "-n", "19"]

    def _command(self, text=None):
        if self.cli == "claude":
            return ["claude", "-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose",
                    "--model", self.model, "--effort", self.thinking, "--strict-mcp-config",
                    "--settings", json.dumps({"disableAllHooks": True}), "--tools", "Bash,Read",
                    "--allowedTools", "Bash(balatro-advisor:*)", "Read", "--permission-mode", "dontAsk",
                    "--no-session-persistence"]
        if self.cli == "agy":
            return ["agy", "--input-format", "stream-json", "--output-format", "stream-json", "--model", self.model,
                    "--dangerously-skip-permissions", "--no-server", "--disable-slash-commands", "-p", ""]
        head = ["codex", "exec"] + (["resume", self.thread] if self.thread else [])
        return head + ["--json", "--skip-git-repo-check", "-m", self.model, "-c", f"model_reasoning_effort={self.thinking}",
                       "--dangerously-bypass-approvals-and-sandbox", text]

    def start(self):
        for tool in ("bwrap", self.cli):
            if subprocess.run(["which", tool], capture_output=True).returncode:
                raise NotStarted(f"{tool} isn't installed")
        self.log = (self.out / "session.log").open("a")
        if self.cli != "codex":
            self.proc = subprocess.Popen(self._box() + self._command(), stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                         stderr=self.log, text=True)
        return self

    def _lines(self, proc, deadline, quiet=None):
        """The CLI's JSON lines until `deadline`; "timeout" then. With `quiet` (a function of the time since the
        last line), "quiet" once it says the turn is over without its closing line."""
        last = time.time()
        while time.time() < deadline:
            ready, _, _ = select.select([proc.stdout], [], [], 1)
            if not ready:
                if proc.poll() is not None:
                    return
                if quiet and quiet(time.time() - last):
                    yield "quiet"
                    return
                continue
            last = time.time()
            line = proc.stdout.readline()
            if not line:
                return
            self.log.write(line); self.log.flush()
            try:
                yield json.loads(line)
            except json.JSONDecodeError:
                continue
        yield "timeout"

    def turn(self, text, timeout=20, idle=120):
        """One message: {status, text, minutes, tokens, calls, usd}; status complete, timeout or ended."""
        start, deadline = time.time(), time.time() + timeout * 60
        texts, calls, tokens, status, usd = [], {}, None, "ended", None
        if self.cli == "codex":
            proc = subprocess.Popen(self._box() + self._command(text), stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                                    stderr=self.log, text=True)
        else:
            proc = self.proc
            if proc is None or proc.poll() is not None:
                return {"status": "ended", "text": "", "minutes": 0, "tokens": None, "calls": {}, "usd": None}
            self.sent += 1
            msg = ({"type": "user", "message": {"role": "user", "content": text}} if self.cli == "claude"
                   else {"event": "user", "message": {"content": text}})
            proc.stdin.write(json.dumps(msg) + "\n"); proc.stdin.flush()
        # agy (seen 2026-12-19): a turn's answer done (its agent_response step DONE, no tool open) but no
        # `result` line after it; 20 s of quiet then closes the turn, as vibe_run's idle does
        ended = {"answer": False}
        quiet = (lambda q: ended["answer"] and q > 20) if self.cli == "agy" else None
        agy_tokens = 0
        for m in self._lines(proc, deadline, quiet):
            if m == "timeout":
                status = "timeout"
                break
            if m == "quiet":
                status, tokens = "closed by runner", {"totalTokens": agy_tokens}
                break
            if self.cli == "claude":
                if m.get("type") == "assistant":
                    for c in m["message"].get("content", []):
                        if c.get("type") == "tool_use":
                            calls[c["id"]] = {"kind": "execute" if c.get("name") == "Bash" else "read",
                                              "rawInput": c.get("input", {}), "status": "completed"}
                elif m.get("type") == "result":
                    texts = [m.get("result") or ""]
                    u = m.get("usage") or {}
                    tokens = {"totalTokens": sum(u.get(k, 0) for k in ("input_tokens", "output_tokens",
                              "cache_creation_input_tokens", "cache_read_input_tokens")), **{k: u.get(k) for k in
                              ("input_tokens", "output_tokens", "cache_read_input_tokens")}}
                    total = m.get("total_cost_usd") or 0.0  # the session's so far (notional on a subscription)
                    usd, self.usd = round(total - self.usd, 5), total
                    status = "complete" if not m.get("is_error") else "ended"
                    break
            elif self.cli == "agy":
                # A turn closed on quiet can still send its late lines (its result, seen 2026-12-19): read as the
                # next turn's they shifted every answer by one. Lines count only after this turn's own message
                # (its user_input step) and a result only for this turn (num_turns, the conversation's so far).
                s = m.get("step_update") or {}
                if s.get("step_type") == "user_input" and s.get("state") == "DONE":
                    self.inputs_seen += 1
                    continue
                if m.get("event") == "result" and (m["result"].get("num_turns") or 0) < self.sent:
                    continue
                if self.inputs_seen < self.sent:
                    continue
                if s.get("text_delta") and s.get("step_type") == "agent_response":
                    texts.append(s["text_delta"])
                if s.get("step_type") == "agent_response" and s.get("state") == "DONE":
                    agy_tokens += (s.get("usage") or {}).get("total_tokens", 0)
                    ended["answer"] = bool("".join(texts).strip())
                elif s:
                    ended["answer"] = False
                if s.get("step_type") == "tool" and s.get("state") == "DONE":
                    info = str(s.get("tool_info", ""))
                    cmd = re.search(r"'CommandLine':\s*(['\"])(.*?)\1[,}]", info)
                    calls[f"{s.get('step_index')}"] = {"kind": "execute" if s.get("tool_name") == "run_command" else s.get("tool_name"),
                                                       "rawInput": {"command": cmd.group(2)} if cmd else {}, "status": "completed"}
                if m.get("event") == "result":
                    r = m["result"]
                    texts = [r.get("response") or "".join(texts)]
                    tokens = {"totalTokens": agy_tokens}  # its steps' own (the result's usage is the conversation's)
                    status = "complete" if r.get("status") == "SUCCESS" else "ended"
                    break
            else:
                if m.get("type") == "thread.started":
                    self.thread = m.get("thread_id")
                item = m.get("item") or {}
                if m.get("type") == "item.completed" and item.get("type") == "agent_message":
                    texts.append(item.get("text", ""))
                if m.get("type") == "item.completed" and item.get("type") == "command_execution":
                    calls[item.get("id", str(len(calls)))] = {"kind": "execute", "rawInput": {"command": item.get("command")},
                                                              "status": "completed"}
                if m.get("type") == "turn.completed":
                    u = m.get("usage") or {}
                    tokens = {"totalTokens": u.get("input_tokens", 0) + u.get("output_tokens", 0), **u}
                    status = "complete"
                if m.get("type") in ("turn.failed", "error"):
                    status = "ended"
        if self.cli == "codex" and proc.poll() is None:
            proc.wait(timeout=30) if status == "complete" else proc.kill()
        if status == "timeout" and self.cli != "codex":
            self.close()
        return {"status": status, "text": "\n".join(t for t in texts if t) if self.cli == "codex" else "".join(texts),
                "minutes": round((time.time() - start) / 60, 2), "tokens": tokens, "calls": calls, "usd": usd}

    def alive(self):
        return not self.closed and (self.cli == "codex" or (self.proc is not None and self.proc.poll() is None))

    def close(self):
        self.closed = True
        if self.proc is not None and self.proc.poll() is None:
            self.proc.kill(); self.proc.wait()
        if getattr(self, "log", None) and not self.log.closed:
            self.log.close()
