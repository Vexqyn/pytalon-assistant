//! The practice sandbox: run one learner submission with RustPython.
//!
//! Safety checks, canned `input()`, stdout capture and the step limit live in
//! one small embedded Python helper (a Rust string, not a file) so the rules
//! are exactly the ones the original engine used.
//!
//! RustPython's import bootstrap recurses deeply, so the interpreter lives on
//! its own thread with a large stack; the app talks to it over a channel.

use std::sync::mpsc::{self, Receiver, Sender};

use rustpython::vm::{self, builtins::PyStr, Interpreter};
use rustpython::InterpreterBuilderExt;
use serde_json::{json, Value};

const HELPER: &str = r####"
import ast
import io
import json
import sys


class _Unsafe(Exception):
    pass


class _SafetyChecker(ast.NodeVisitor):
    def visit_Import(self, node):
        raise _Unsafe('imports are not allowed in practice')

    def visit_ImportFrom(self, node):
        raise _Unsafe('imports are not allowed in practice')

    def visit_Call(self, node):
        if isinstance(node.func, ast.Name) and node.func.id in _BLOCKED_CALLS:
            raise _Unsafe('%s() is not allowed in practice' % node.func.id)
        self.generic_visit(node)

    def visit_Attribute(self, node):
        if node.attr in _BLOCKED_ATTRIBUTES or (
            node.attr.startswith('__') and node.attr.endswith('__')
        ):
            raise _Unsafe('special attributes are not allowed in practice')
        self.generic_visit(node)

    def visit_While(self, node):
        if isinstance(node.test, ast.Constant) and node.test.value in (True, 1):
            raise _Unsafe('infinite loops are not allowed in practice')
        self.generic_visit(node)


class _PracticeInput:
    def __init__(self, values):
        self.values = list(values)
        self.index = 0

    def __call__(self, prompt=''):
        print(prompt, end='')
        if self.index < len(self.values):
            value = self.values[self.index]
            self.index += 1
            return value
        return self.values[-1] if self.values else ''


def _pytalon_run(request_json):
    request = json.loads(request_json)
    code = request['code']
    inputs = request.get('inputs') or []
    probe_name = request.get('probe_name')
    probe_inputs = request.get('probe_inputs') or []
    step_limit = request.get('step_limit') or 200000

    global _BLOCKED_CALLS, _BLOCKED_ATTRIBUTES
    _BLOCKED_CALLS = set(request.get('blocked_calls') or [])
    _BLOCKED_ATTRIBUTES = set(request.get('blocked_attributes') or [])

    try:
        tree = ast.parse(code)
        _SafetyChecker().visit(tree)
    except SyntaxError as exc:
        return json.dumps({
            'status': 'syntax',
            'msg': str(getattr(exc, 'msg', exc)),
            'stdout': '',
            'probe': None,
        })
    except _Unsafe as exc:
        return json.dumps({
            'status': 'unsafe',
            'msg': str(exc),
            'stdout': '',
            'probe': None,
        })

    namespace = {'input': _PracticeInput(inputs)}
    old_stdout = sys.stdout
    buffer = io.StringIO()
    sys.stdout = buffer
    status = 'ok'
    message = ''
    steps = 0

    def _step_limit_trace(frame, event, arg):
        nonlocal steps
        if event == 'line':
            steps += 1
            if steps > step_limit:
                raise Exception(
                    'Your code ran too many steps and was stopped — this usually '
                    'means an infinite loop. Check your loop condition!'
                )
        return _step_limit_trace

    try:
        sys.settrace(_step_limit_trace)
        exec(compile(tree, '<practice>', 'exec'), namespace)
    except SystemExit:
        status = 'system_exit'
        message = 'the code tried to exit the practice session'
    except Exception as exc:
        status = 'error'
        message = '%s: %s' % (type(exc).__name__, exc)
    finally:
        sys.stdout = old_stdout
        sys.settrace(None)

    probe = None
    if status == 'ok' and probe_name:
        fn = namespace.get(probe_name)
        if callable(fn):
            try:
                value = fn(*probe_inputs)
                if value not in (None, ''):
                    probe = repr(value)
            except Exception:
                probe = None

    return json.dumps({
        'status': status,
        'msg': message,
        'stdout': buffer.getvalue(),
        'probe': probe,
    })
"####;

pub struct SandboxResult {
    pub status: String,
    pub msg: String,
    pub stdout: String,
    pub probe: Option<String>,
}

struct Job {
    code: String,
    inputs: Vec<String>,
    probe: Option<(String, Vec<String>)>,
    step_limit: u64,
    reply: Sender<SandboxResult>,
}

/// The learner-facing handle: one interpreter behind a channel.
pub struct PracticeEngine {
    jobs: Sender<Job>,
}

impl PracticeEngine {
    pub fn start() -> Option<Self> {
        let (jobs, queue) = mpsc::channel::<Job>();
        let (ready, started) = mpsc::channel::<bool>();

        std::thread::Builder::new()
            .name("pytalon-python".to_string())
            .stack_size(64 * 1024 * 1024)
            .spawn(move || {
                let sandbox = Sandbox::new();
                let alive = sandbox.is_some();
                if ready.send(alive).is_err() {
                    return;
                }
                let Some(sandbox) = sandbox else { return };
                serve(&sandbox, queue);
            })
            .ok()?;

        match started.recv() {
            Ok(true) => Some(PracticeEngine { jobs }),
            _ => None,
        }
    }

    pub fn run(
        &self,
        code: &str,
        inputs: &[String],
        probe: Option<(&str, &[&str])>,
        step_limit: u64,
    ) -> SandboxResult {
        let (reply, answer) = mpsc::channel();
        let job = Job {
            code: code.to_string(),
            inputs: inputs.to_vec(),
            probe: probe.map(|(name, args)| {
                (
                    name.to_string(),
                    args.iter().map(|arg| (*arg).to_string()).collect(),
                )
            }),
            step_limit,
            reply,
        };
        if self.jobs.send(job).is_err() {
            return failure("the sandbox could not run that code");
        }
        answer
            .recv()
            .unwrap_or_else(|_| failure("the sandbox could not run that code"))
    }
}

fn failure(message: &str) -> SandboxResult {
    SandboxResult {
        status: "error".to_string(),
        msg: message.to_string(),
        stdout: String::new(),
        probe: None,
    }
}

fn serve(sandbox: &Sandbox, queue: Receiver<Job>) {
    while let Ok(job) = queue.recv() {
        let probe = job.probe.as_ref().map(|(name, args)| {
            let borrowed: Vec<&str> = args.iter().map(|arg| arg.as_str()).collect();
            (name.as_str(), borrowed)
        });
        let probe_ref = probe.as_ref().map(|(name, args)| (*name, args.as_slice()));
        let result = sandbox.run(&job.code, &job.inputs, probe_ref, job.step_limit);
        if job.reply.send(result).is_err() {
            return;
        }
    }
}

struct Sandbox {
    interpreter: Interpreter,
    runner: vm::PyObjectRef,
}

impl Sandbox {
    fn new() -> Option<Self> {
        let builder = vm::InterpreterBuilder::new().init_stdlib();
        let interpreter = builder.build();
        let runner = interpreter.enter(|vm| {
            let scope = vm.new_scope_with_builtins();
            let code = vm
                .compile(HELPER, vm::compiler::Mode::Exec, "<pytalon-sandbox>")
                .map_err(|_| ())?;
            vm.run_code_obj(code, scope.clone()).map_err(|_| ())?;
            scope.globals.get_item("_pytalon_run", vm).map_err(|_| ())
        });

        match runner {
            Ok(runner) => Some(Sandbox {
                interpreter,
                runner,
            }),
            Err(_) => None,
        }
    }

    fn run(
        &self,
        code: &str,
        inputs: &[String],
        probe: Option<(&str, &[&str])>,
        step_limit: u64,
    ) -> SandboxResult {
        let (probe_name, probe_inputs) = match probe {
            Some((name, args)) => (Value::from(name), json!(args)),
            None => (Value::Null, json!([])),
        };

        let request = json!({
            "code": code,
            "inputs": inputs,
            "probe_name": probe_name,
            "probe_inputs": probe_inputs,
            "step_limit": step_limit,
            "blocked_calls": crate::static_database::practice_runtime::BLOCKED_CALLS,
            "blocked_attributes": crate::static_database::practice_runtime::BLOCKED_ATTRIBUTES,
        })
        .to_string();

        let answer = self.interpreter.enter(|vm| {
            let result = self.runner.call((request.as_str(),), vm).map_err(|_| ())?;
            let text = result
                .downcast_ref::<PyStr>()
                .map(|text| text.to_string())
                .ok_or(())?;
            Ok::<String, ()>(text)
        });

        let Ok(answer) = answer else {
            return failure("the sandbox could not run that code");
        };

        let parsed: Value = serde_json::from_str(&answer).unwrap_or_else(|_| json!({}));
        SandboxResult {
            status: parsed
                .get("status")
                .and_then(|value| value.as_str())
                .unwrap_or("error")
                .to_string(),
            msg: parsed
                .get("msg")
                .and_then(|value| value.as_str())
                .unwrap_or("")
                .to_string(),
            stdout: parsed
                .get("stdout")
                .and_then(|value| value.as_str())
                .unwrap_or("")
                .to_string(),
            probe: parsed
                .get("probe")
                .and_then(|value| value.as_str())
                .map(|value| value.to_string()),
        }
    }
}
