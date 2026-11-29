//! `sh` fences: load files and books, read line by line (`notes/30Y` § 2.1, § 2.4). Words come
//! from the product's own parser, so a map line and its command split the same way.

use dorc_syntax::{Ast, Node, NodeKind, UnsupportedReason};

use super::alloy::is_plain_identifier;
use super::{Finding, Lint};

/// One command line of a book and everything written under it.
#[derive(Debug, Clone)]
pub(super) struct Command {
    /// 1-based among the book's command lines; loop structure takes no number.
    pub(super) number: usize,
    pub(super) line: usize,
    pub(super) text: String,
    /// Whether a `#}` line followed it.
    pub(super) mapped: bool,
    /// `(literal, component)` pairs, one per word.
    pub(super) words: Vec<(String, Component)>,
    pub(super) stmts: Vec<(usize, String)>,
}

/// What a map component says about the literal beneath it (`notes/30Y` § 2.1): a bare component
/// names it, a braced one classes it and leaves it named after itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Component {
    Name(String),
    Class(String),
}

#[derive(Debug, Clone)]
pub(super) enum Fence {
    Load {
        name: String,
        line: usize,
        stems: Vec<(String, usize)>,
    },
    Book {
        name: String,
        line: usize,
        loads: Vec<(String, usize)>,
        commands: Vec<Command>,
    },
}

/// Read one `sh` fence whose body lines start at file line `first_line`.
pub(super) fn read(
    file: &str,
    first_line: usize,
    lines: &[&str],
    findings: &mut Vec<Finding>,
) -> Option<Fence> {
    let mut rows = lines
        .iter()
        .enumerate()
        .map(|(i, l)| (first_line.saturating_add(i), *l));
    let (header_line, header) = rows.next()?;
    let Some(name) = header
        .strip_prefix("# ")
        .and_then(|h| h.strip_suffix(".sh"))
        .filter(|n| is_plain_identifier(n))
    else {
        findings.push(Finding::new(Lint::FenceHeader, file, header_line).with("header", header));
        return None;
    };

    let mut loads = Vec::new();
    let mut reader = Reader::default();
    let mut pending: Option<(usize, String)> = None;
    for (line, raw) in rows {
        let trimmed = raw.trim();
        if let Some((start, mut joined)) = pending.take() {
            joined.push(' ');
            joined.push_str(trimmed.strip_suffix('\\').unwrap_or(trimmed).trim());
            if trimmed.ends_with('\\') {
                pending = Some((start, joined));
            } else {
                reader.logical(file, start, joined, findings);
            }
            continue;
        }
        if trimmed.is_empty() {
            continue;
        }
        if let Some(stem) = trimmed
            .strip_prefix(". ./")
            .and_then(|s| s.strip_suffix(".sh"))
        {
            loads.push((stem.to_owned(), line));
        } else if trimmed.starts_with("#}") || trimmed.starts_with("#=") {
            reader.written_under(file, line, trimmed, findings);
        } else if trimmed.starts_with('#') {
            findings.push(Finding::new(Lint::NoStrayComments, file, line).with("text", trimmed));
        } else if let Some(open) = trimmed.strip_suffix('\\') {
            pending = Some((line, open.trim().to_owned()));
        } else {
            reader.logical(file, line, trimmed.to_owned(), findings);
        }
    }
    if let Some((start, joined)) = pending {
        reader.logical(file, start, joined, findings);
    }
    let commands = reader.finish(file, findings);
    for cmd in commands.iter().filter(|c| !c.mapped) {
        findings.push(
            Finding::new(Lint::MapLineFollowsCommand, file, cmd.line).with("text", &cmd.text),
        );
    }

    Some(if commands.is_empty() {
        Fence::Load {
            name: name.to_owned(),
            line: header_line,
            stems: loads,
        }
    } else {
        Fence::Book {
            name: name.to_owned(),
            line: header_line,
            loads,
            commands,
        }
    })
}

fn command(number: usize, line: usize, text: String) -> Command {
    Command {
        number,
        line,
        text,
        mapped: false,
        words: Vec::new(),
        stmts: Vec::new(),
    }
}

/// A book's logical lines as they arrive: its commands, and the loops open around them.
#[derive(Debug, Default)]
struct Reader {
    commands: Vec<Command>,
    under: Under,
    /// Each open loop head's line, and how many commands came before it.
    heads: Vec<(usize, usize)>,
    /// Set by a refused structure line, after which no loop's shape can be judged.
    structure_unknown: bool,
}

/// What a `#}` or `#=` line would belong to.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Under {
    #[default]
    Nothing,
    LastCommand,
    /// A line already refused, whose map and statements add nothing to its finding.
    Refusal,
}

impl Reader {
    fn logical(&mut self, file: &str, line: usize, text: String, findings: &mut Vec<Finding>) {
        let shape = shape(&text);
        self.under = match shape {
            Shape::Command => Under::LastCommand,
            Shape::LoopHead | Shape::Done => Under::Nothing,
            Shape::Mixed => Under::Refusal,
        };
        match shape {
            Shape::Command => {
                let number = self.commands.len().saturating_add(1);
                self.commands.push(command(number, line, text));
            }
            Shape::LoopHead => self.heads.push((line, self.commands.len())),
            Shape::Done => match self.heads.pop() {
                Some((head, before)) if before == self.commands.len() => {
                    self.malformed(file, head, "command", findings);
                }
                Some(_) => {}
                None => self.malformed(file, line, "head", findings),
            },
            Shape::Mixed => {
                self.structure_unknown = true;
                findings
                    .push(Finding::new(Lint::StructureLineIsBare, file, line).with("text", text));
            }
        }
    }

    fn written_under(&mut self, file: &str, line: usize, text: &str, findings: &mut Vec<Finding>) {
        let cmd = match self.under {
            Under::Refusal => return,
            Under::LastCommand => self.commands.last_mut(),
            Under::Nothing => None,
        };
        if let Some(map) = text.strip_prefix("#}") {
            attach_map(file, line, map, cmd, findings);
        } else if let Some(stmt) = text.strip_prefix("#=") {
            match cmd {
                Some(cmd) if cmd.mapped => cmd.stmts.push((line, stmt.trim().to_owned())),
                _ => findings
                    .push(Finding::new(Lint::MapLineFollowsCommand, file, line).with("text", text)),
            }
        }
    }

    fn malformed(&self, file: &str, line: usize, missing: &str, findings: &mut Vec<Finding>) {
        if !self.structure_unknown {
            findings
                .push(Finding::new(Lint::LoopIsWellFormed, file, line).with("missing", missing));
        }
    }

    fn finish(self, file: &str, findings: &mut Vec<Finding>) -> Vec<Command> {
        for &(head, _) in &self.heads {
            self.malformed(file, head, "done", findings);
        }
        self.commands
    }
}

/// What one logical line of a book is (`notes/30Y` § 2.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shape {
    Command,
    /// `for NAME in WORDS; do`, carrying no command of its own.
    LoopHead,
    Done,
    /// Control structure beside a command, or in a shape assay does not admit.
    Mixed,
}

/// The words the product's parser reads as reserved in command position.
const RESERVED: [&str; 13] = [
    "if", "then", "elif", "else", "fi", "case", "esac", "in", "for", "while", "until", "do", "done",
];

fn shape(text: &str) -> Shape {
    if text == "done" {
        Shape::Done
    } else if is_loop_head(text) {
        Shape::LoopHead
    } else if carries_structure(text) {
        Shape::Mixed
    } else {
        Shape::Command
    }
}

/// A head alone is an unterminated loop to any parser, so it is closed with a `done` of its own
/// and must then parse cleanly as one loop with nothing in its body.
fn is_loop_head(text: &str) -> bool {
    let ends_in_do = text
        .strip_suffix("do")
        .is_some_and(|head| head.ends_with([';', ' ', '\t']));
    if !ends_in_do {
        return false;
    }
    let closed = dorc_syntax::parse(&format!("{text}\ndone"));
    let ast = &closed.value;
    let NodeKind::Script { items } = &ast.node(ast.root()).kind else {
        return false;
    };
    let [only] = items.as_slice() else {
        return false;
    };
    let NodeKind::ForLoop { body, .. } = &ast.node(*only).kind else {
        return false;
    };
    closed.diags.is_empty()
        && matches!(&ast.node(*body).kind, NodeKind::List { items } if items.is_empty())
}

/// Whether the line, read alone, holds control structure anywhere a command could stand.
fn carries_structure(text: &str) -> bool {
    let ast = dorc_syntax::parse(text).value;
    structural(&ast, ast.node(ast.root()), text)
}

fn structural(ast: &Ast, node: &Node, text: &str) -> bool {
    let at = |id| structural(ast, ast.node(id), text);
    match &node.kind {
        NodeKind::Script { items }
        | NodeKind::List { items }
        | NodeKind::Pipeline { stages: items, .. } => items.iter().any(|&c| at(c)),
        NodeKind::AndOr { left, right, .. } => at(*left) || at(*right),
        NodeKind::Subshell { body, .. } | NodeKind::Group { body, .. } => at(*body),
        NodeKind::If { .. }
        | NodeKind::Case { .. }
        | NodeKind::ForLoop { .. }
        | NodeKind::WhileLoop { .. } => true,
        NodeKind::Unsupported { reason, salvaged } => {
            let (lo, hi) = span(node);
            *reason == UnsupportedReason::Loop
                || text.get(lo..hi).is_some_and(|s| RESERVED.contains(&s))
                || salvaged.iter().any(|&c| at(c))
        }
        _ => false,
    }
}

fn span(node: &Node) -> (usize, usize) {
    let at = |pos: u32| usize::try_from(pos).unwrap_or(usize::MAX);
    (at(node.span.lo.0), at(node.span.hi.0))
}

/// Pair a `#}` line with the command above it, word for word.
fn attach_map(
    file: &str,
    line: usize,
    map: &str,
    cmd: Option<&mut Command>,
    findings: &mut Vec<Finding>,
) {
    let Some(cmd) = cmd.filter(|c| !c.mapped) else {
        findings.push(
            Finding::new(Lint::MapLineFollowsCommand, file, line).with("text", format!("#}}{map}")),
        );
        return;
    };
    cmd.mapped = true;
    let literals = words(&cmd.text);
    let components = words(map);
    if literals.len() != components.len() {
        findings.push(
            Finding::new(Lint::MapWordCount, file, line)
                .with("command_words", literals.len().to_string())
                .with("map_components", components.len().to_string()),
        );
        return;
    }
    cmd.words = literals
        .into_iter()
        .zip(components)
        .map(|(literal, raw)| {
            let component = match raw.strip_prefix('{').and_then(|c| c.strip_suffix('}')) {
                Some(class) => Component::Class(class.to_owned()),
                None => Component::Name(raw),
            };
            (literal, component)
        })
        .collect();
}

/// A line's words as the syntax crate splits it: every simple command's assignments, words, and
/// redirections in source order, a redirection being one word with its target.
pub(super) fn words(line: &str) -> Vec<String> {
    let ast = dorc_syntax::parse(line).value;
    let mut spans = Vec::new();
    collect(&ast, &ast.node(ast.root()).kind, &mut spans);
    spans.sort_unstable();
    spans
        .into_iter()
        .filter_map(|(lo, hi)| line.get(lo..hi))
        .map(str::to_owned)
        .collect()
}

/// Walks command structure only, never into a word: a substitution's inner commands carry spans
/// relative to their own body (`syntax/AGENTS.md` `tn-coarse-subst-provenance`).
fn collect(ast: &Ast, kind: &NodeKind, out: &mut Vec<(usize, usize)>) {
    match kind {
        NodeKind::Script { items: children }
        | NodeKind::List { items: children }
        | NodeKind::Pipeline {
            stages: children, ..
        } => {
            for &child in children {
                collect(ast, &ast.node(child).kind, out);
            }
        }
        NodeKind::AndOr { left, right, .. } => {
            collect(ast, &ast.node(*left).kind, out);
            collect(ast, &ast.node(*right).kind, out);
        }
        NodeKind::Subshell { body, redirs } | NodeKind::Group { body, redirs } => {
            collect(ast, &ast.node(*body).kind, out);
            out.extend(redirs.iter().map(|&r| span(ast.node(r))));
        }
        NodeKind::Simple {
            assigns,
            words,
            redirs,
        } => {
            out.extend(
                assigns
                    .iter()
                    .chain(words)
                    .chain(redirs)
                    .map(|&w| span(ast.node(w))),
            );
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::{Lint, Shape, read, shape, words};

    #[test]
    fn only_a_bare_for_head_and_a_bare_done_are_structure_lines() {
        // The certainty boundary: structure beside a command, or in a shape assay does not admit,
        // is refused rather than guessed at.
        assert_eq!(shape("for release in r2 r3; do"), Shape::LoopHead);
        assert_eq!(shape("for x in;do"), Shape::LoopHead);
        assert_eq!(shape("done"), Shape::Done);
        for mixed in [
            "if test -s x; then",
            "while test -s x; do",
            "for x in a b; do frob x; done",
            "for x in a b; do frob x",
            "for x in a b; do ;",
            "for f in $(ls); do",
            "for x in a b",
            "do",
            "frob x; done",
            "done >/tmp/log",
            "case x in",
        ] {
            assert_eq!(shape(mixed), Shape::Mixed, "{mixed}");
        }
        for command in ["echo done", "ln -sfn \"/srv/$release\" /srv/current"] {
            assert_eq!(shape(command), Shape::Command, "{command}");
        }
    }

    /// Each finding's lint, line, and what it says is missing, if anything.
    fn findings(body: &str) -> Vec<(Lint, usize, Option<String>)> {
        let lines: Vec<&str> = body.lines().collect();
        let mut findings = Vec::new();
        read("t.assay.md", 1, &lines, &mut findings);
        findings
            .into_iter()
            .map(|f| {
                let missing = f.fields.into_iter().find(|(k, _)| *k == "missing");
                (f.lint, f.line, missing.map(|(_, v)| v))
            })
            .collect()
    }

    #[test]
    fn a_loop_closes_around_a_command_and_nothing_is_written_under_its_lines() {
        let nested = "# b.sh\nfor a in x; do\n   for b in y; do\n   frob\n#} frob\n   done\ndone";
        assert_eq!(findings(nested), vec![]);
        let missing = |what: &str| Some(what.to_owned());
        assert_eq!(
            findings("# b.sh\n   frob\n#} frob\ndone"),
            vec![(Lint::LoopIsWellFormed, 4, missing("head"))]
        );
        assert_eq!(
            findings("# b.sh\nfor a in x; do\ndone\n   frob\n#} frob"),
            vec![(Lint::LoopIsWellFormed, 2, missing("command"))]
        );
        assert_eq!(
            findings("# b.sh\nfor a in x; do\n   frob\n#} frob"),
            vec![(Lint::LoopIsWellFormed, 2, missing("done"))]
        );
        assert_eq!(
            findings("# b.sh\nfor a in x; do\n#} for a in x do\n   frob\n#} frob\ndone"),
            vec![(Lint::MapLineFollowsCommand, 3, None)]
        );
        assert_eq!(
            findings("# b.sh\nfor a in x; do\n   frob\n#} frob\ndone\n#= this in MSite"),
            vec![(Lint::MapLineFollowsCommand, 6, None)]
        );
    }

    #[test]
    fn a_redirection_is_one_word_so_the_strawman_map_pairs_one_to_one() {
        // `30Ya-strawman-3`'s hork line: six map components over six command words.
        assert_eq!(
            words("hork tune --profile web >>/var/log/hork.log 2>&1"),
            vec![
                "hork",
                "tune",
                "--profile",
                "web",
                ">>/var/log/hork.log",
                "2>&1"
            ]
        );
        assert_eq!(
            words("hork tune dash_dash_profile web append_hork_log stderr_to_stdout").len(),
            6
        );
    }

    #[test]
    fn a_quoted_string_is_one_word_and_a_braced_component_survives() {
        assert_eq!(
            words("stat -c '%i %d' \"a b\""),
            vec!["stat", "-c", "'%i %d'", "\"a b\""]
        );
        assert_eq!(words("frob {gizmo}"), vec!["frob", "{gizmo}"]);
    }
}
