//! Codex and Copilot fed from the canonical model through their existing
//! linkers: same output as before step 2 (differences listed in the commit), and a
//! report that says what these targets do not compile yet (step 4).

use std::path::{Path, PathBuf};

use armadai_core::model_resolution::{ModelTier, fallback_model_for_tier};
use armadai_model::{Agent, Project, Tier};

use super::{Artifact, ArtifactKind, Compiler, Plan, Status, read_tree};
use crate::linker::manifest::ProducedBy;
use crate::linker::{LinkAgent, create_linker};

const STEP4: &str = "not supported by this target yet (step 4)";

fn tier(t: Tier) -> ModelTier {
    match t {
        Tier::Fast => ModelTier::Fast,
        Tier::Pro => ModelTier::Pro,
        Tier::Max => ModelTier::Max,
    }
}

/// `native.<target>.model`, else the tier through the static table (never the local
/// models cache: the output must not depend on the machine).
fn model_for(agent: &Agent, target: &str) -> Option<String> {
    let native = agent
        .front
        .native
        .get(target)
        .and_then(|n| n.get("model"))
        .and_then(|m| m.as_str());
    if let Some(m) = native {
        return Some(m.to_string());
    }
    match target {
        // codex always had a model: Pro unless the agent says otherwise
        "codex" => Some(
            fallback_model_for_tier("openai", tier(agent.front.tier.unwrap_or(Tier::Pro))).into(),
        ),
        _ => None,
    }
}

/// Every agent of `project` (coordinator included), as the legacy linkers take them.
pub fn link_agents(project: &Project, target: &str) -> Vec<LinkAgent> {
    project
        .agents
        .iter()
        .map(|(id, a)| LinkAgent {
            name: id.clone(),
            // the legacy parser trimmed sections; the linkers add their own newline
            system_prompt: a.body.trim_end().to_string(),
            instructions: None,
            output_format: None,
            context: None,
            description: Some(a.front.description.clone()),
            model: model_for(a, target),
        })
        .collect()
}

pub struct LegacyCompiler {
    pub target: &'static str,
}

impl Compiler for LegacyCompiler {
    fn compile_with_origins(
        &self,
        project: &Project,
        _root: &Path,
        sources: &Path,
        _skill_packs: &std::collections::BTreeMap<String, String>,
    ) -> anyhow::Result<Plan> {
        let t = self.target;
        let linker = create_linker(t)?;
        let mut agents = link_agents(project, t);
        let coordinator = project.manifest.coordinator.as_deref().and_then(|c| {
            let i = agents.iter().position(|a| a.name == c)?;
            Some(agents.remove(i))
        });
        let mut plan = Plan::default();
        let files = linker.generate(&agents, coordinator.as_ref());
        let default_dir = Path::new(linker.default_output_dir());
        for (i, f) in files.into_iter().enumerate() {
            // linkers emit one file per agent, in order, then the coordinator's file
            let (kind, produced_by) = match agents.get(i) {
                Some(a) => (ArtifactKind::Agent, ProducedBy::agent(&a.name)),
                None => (
                    ArtifactKind::Instructions,
                    ProducedBy::coordinator(coordinator.as_ref().map_or(t, |c| c.name.as_str())),
                ),
            };
            plan.artifacts.push(Artifact {
                path: f
                    .path
                    .strip_prefix(default_dir)
                    .unwrap_or(&f.path)
                    .to_path_buf(),
                content: f.content.into_bytes(),
                kind,
                produced_by,
            });
        }
        for id in project.skills.keys() {
            for (rel, content) in read_tree(
                &sources.join(".armadai/skills").join(id),
                &sources.join(".armadai"),
            )? {
                plan.artifacts.push(Artifact {
                    path: PathBuf::from("skills").join(id).join(rel),
                    content,
                    kind: ArtifactKind::Skill,
                    produced_by: ProducedBy::skill(id),
                });
            }
            plan.report
                .push(t, format!("skill {id}"), Status::Compiled, None);
        }
        plan.artifacts.sort_by(|a, b| a.path.cmp(&b.path));

        let r = &mut plan.report;
        for (id, a) in &project.agents {
            let f = &a.front;
            if Some(id.as_str()) == project.manifest.coordinator.as_deref() {
                r.push(
                    t,
                    format!("agent {id}"),
                    Status::Compiled,
                    Some("coordinator, rendered into the instructions file"),
                );
            } else {
                r.push(t, format!("agent {id}"), Status::Compiled, None);
            }
            if f.capabilities != Default::default() {
                r.push(
                    t,
                    format!("agent {id} capabilities"),
                    Status::NotCompiled,
                    Some(STEP4),
                );
            }
            if !armadai_model::agent_skills(project, id).is_empty() {
                r.push(
                    t,
                    format!("agent {id} skills"),
                    Status::NotCompiled,
                    Some(STEP4),
                );
            }
            for s in &f.slots {
                let filled = !armadai_model::slot_fills(project, s).is_empty();
                r.push(
                    t,
                    format!("agent {id} slot {s}"),
                    Status::NotCompiled,
                    Some(if filled { STEP4 } else { "no skill fills it" }),
                );
            }
            if f.tier.is_some() && t == "copilot" {
                r.push(
                    t,
                    format!("agent {id} tier"),
                    Status::NotCompiled,
                    Some("Copilot agent files carry no model"),
                );
            }
            let native = f.native.get(t).and_then(|n| n.as_object());
            if native.is_some_and(|n| n.keys().any(|k| k != "model")) {
                r.push(
                    t,
                    format!("agent {id} native"),
                    Status::NotCompiled,
                    Some("only native model is compiled for this target (step 4)"),
                );
            }
        }
        for id in project.commands.keys() {
            r.push(
                t,
                format!("command {id}"),
                Status::NotCompiled,
                Some("no command support yet"),
            );
        }
        for id in project.flows.keys() {
            r.push(t, format!("flow {id}"), Status::NotCompiled, Some(STEP4));
        }
        if !project.flows.is_empty() {
            r.push(
                t,
                "flow recording",
                Status::NotCompiled,
                Some(super::report::RECORDING_CLAUDE_ONLY),
            );
            r.push(
                t,
                "delegation marker",
                Status::NotCompiled,
                Some(super::report::UI_CLAUDE_ONLY),
            );
        }
        if !project.manifest.policy.grants.is_empty() {
            r.push(
                t,
                "policy grants",
                Status::NotCompiled,
                Some(super::report::UI_CLAUDE_ONLY),
            );
        }
        super::journal_not_compiled(r, t, project);
        super::session_link_not_compiled(r, t, project);
        super::docs::docs_instruction_not_compiled(r, t, project);
        for id in project.automations.keys() {
            r.push(
                t,
                format!("automation {id}"),
                Status::NotCompiled,
                Some(STEP4),
            );
        }
        if project.manifest.policy.delegation == armadai_model::Delegation::Strict {
            r.push(
                t,
                "policy delegation=strict",
                Status::NotCompiled,
                Some("no delegation gate for this target (step 4)"),
            );
        }
        Ok(plan)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TARGETS: [&str; 2] = ["codex", "copilot"];

    fn copy_tree(from: &Path, to: &Path) {
        for e in std::fs::read_dir(from).unwrap() {
            let p = e.unwrap().path();
            let dest = to.join(p.file_name().unwrap());
            if p.is_dir() {
                std::fs::create_dir_all(&dest).unwrap();
                copy_tree(&p, &dest);
            } else {
                std::fs::copy(&p, &dest).unwrap();
            }
        }
    }

    /// The legacy fixture, migrated: the project its old-path goldens describe.
    fn migrated() -> (tempfile::TempDir, Project) {
        let dir = tempfile::tempdir().unwrap();
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/link-targets");
        copy_tree(&fixture, dir.path());
        crate::migrate::run(dir.path(), false, false).unwrap();
        let (p, _) = armadai_model::load_checked(dir.path()).unwrap();
        (dir, p)
    }

    fn render(plan: &Plan) -> String {
        plan.artifacts
            .iter()
            .map(|a| {
                format!(
                    "=== {} ===\n{}\n",
                    a.path.display(),
                    String::from_utf8_lossy(&a.content)
                )
            })
            .collect()
    }

    /// Same files, byte for byte, as the old `link` on the legacy fixture
    /// (`tests/golden/legacy_targets/`, generated by the pre-step-2 binary with an
    /// empty models cache) — here with a models cache that would change the answer
    /// if it were read.
    #[test]
    fn the_legacy_targets_match_the_old_link_output_and_ignore_the_models_cache() {
        let iso = armadai_core::test_support::IsolatedConfigDir::enter();
        let doc = serde_json::json!({
            "fetched_at": "2026-10-12T00:00:00Z",
            "providers": {
                "openai": [{"id": "gpt-5", "name": "gpt-5",
                            "cost": {"input": 1.25, "output": 10.0},
                            "limit": {"context": 128000, "output": 4096}}],
                "anthropic": [{"id": "claude-sonnet-9", "name": "claude-sonnet-9",
                            "cost": {"input": 3.0, "output": 15.0},
                            "limit": {"context": 128000, "output": 4096}}]
            }
        });
        std::fs::write(
            iso.config_dir()
                .join(armadai_core::config::MODELS_CACHE_FILE),
            doc.to_string(),
        )
        .unwrap();
        assert_ne!(
            armadai_core::model_resolution::resolve_model_for_tier("openai", ModelTier::Pro),
            "gpt-6.1-sol",
            "the seeded cache must change what a cache reader answers"
        );
        let (dir, p) = migrated();
        for t in TARGETS {
            let plan = LegacyCompiler { target: t }
                .compile(&p, dir.path(), dir.path())
                .unwrap();
            let golden = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("tests/golden/legacy_targets/{t}.txt"));
            // the one listed difference: `migrate` recomposed the coordinator's
            // sections, so its prompt carries the `## Instructions` heading the old
            // root file dropped
            let expected = std::fs::read_to_string(golden).unwrap().replace(
                "team.\n\nLEAD_INSTRUCTIONS_MARKER",
                "team.\n\n## Instructions\n\nLEAD_INSTRUCTIONS_MARKER",
            );
            assert_eq!(render(&plan), expected, "{t}");
        }
    }

    fn line<'a>(plan: &'a Plan, element: &str) -> Option<&'a crate::compile::report::ReportLine> {
        plan.report.lines.iter().find(|l| l.element == element)
    }

    #[test]
    fn what_the_legacy_targets_do_not_compile_is_reported() {
        let (dir, p) = migrated();
        std::fs::create_dir_all(dir.path().join(".armadai/automations")).unwrap();
        std::fs::write(
            dir.path().join(".armadai/automations/fmt.yaml"),
            "event: after-tool\nrun: cargo fmt\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join(".armadai/agents/qa.md"),
            "---\ndescription: d\ncapabilities:\n  shell: deny\n---\nB\n",
        )
        .unwrap();
        let (p2, _) = armadai_model::load_checked(dir.path()).unwrap();
        drop(p);
        for t in TARGETS {
            let plan = LegacyCompiler { target: t }
                .compile(&p2, dir.path(), dir.path())
                .unwrap();
            for e in [
                "flow orchestration",
                "automation fmt",
                "agent qa capabilities",
            ] {
                let l = line(&plan, e).unwrap_or_else(|| panic!("{t}: no `{e}`"));
                assert_eq!(l.status, Status::NotCompiled, "{t}: {e}");
            }
            let rec = line(&plan, "flow recording").unwrap_or_else(|| panic!("{t}: no recording"));
            assert_eq!(
                (rec.status, rec.reason.as_deref()),
                (Status::NotCompiled, Some("Claude Code only for now")),
                "{t}"
            );
            let marker =
                line(&plan, "delegation marker").unwrap_or_else(|| panic!("{t}: no marker"));
            assert_eq!(
                (marker.status, marker.reason.as_deref()),
                (Status::NotCompiled, Some("Claude Code only")),
                "{t}"
            );
            assert_eq!(line(&plan, "agent dev").unwrap().status, Status::Compiled);
            assert_eq!(
                line(&plan, "skill review-checklist").unwrap().status,
                Status::Compiled
            );
        }
    }

    #[test]
    fn levels_are_not_compiled_for_codex_and_copilot() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join(".armadai/agents")).unwrap();
        std::fs::write(
            dir.path().join(".armadai/agents/dev.md"),
            "---\ndescription: d\n---\nB\n",
        )
        .unwrap();
        std::fs::create_dir_all(dir.path().join(".armadai/flows")).unwrap();
        std::fs::write(
            dir.path().join(".armadai/flows/f.yaml"),
            "steps:\n  step: { agent: dev }\n",
        )
        .unwrap();
        let manifest = dir.path().join(".armadai/project.yaml");
        std::fs::write(&manifest, "schema_version: 1\n").unwrap();
        let (none, _) = armadai_model::load_checked(dir.path()).unwrap();
        std::fs::write(&manifest, String::from_utf8(b"schema_version: 1\npolicy:\n  grants:\n    lvl:\n      allow: [\"Bash(echo *)\"]\n      until: step\n".to_vec()).unwrap()).unwrap();
        let (some, _) = armadai_model::load_checked(dir.path()).unwrap();
        for t in TARGETS {
            let plan = LegacyCompiler { target: t }
                .compile(&some, dir.path(), dir.path())
                .unwrap();
            let l = line(&plan, "policy grants").unwrap_or_else(|| panic!("{t}: no line"));
            assert_eq!(
                (l.status, l.reason.as_deref()),
                (Status::NotCompiled, Some("Claude Code only")),
                "{t}"
            );
            let plan = LegacyCompiler { target: t }
                .compile(&none, dir.path(), dir.path())
                .unwrap();
            assert!(line(&plan, "policy grants").is_none(), "{t}");
        }
    }

    #[test]
    fn no_flow_no_delegation_marker_line() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join(".armadai/agents")).unwrap();
        std::fs::write(
            dir.path().join(".armadai/project.yaml"),
            "schema_version: 1\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join(".armadai/agents/dev.md"),
            "---\ndescription: d\n---\nB\n",
        )
        .unwrap();
        let (p, _) = armadai_model::load_checked(dir.path()).unwrap();
        for t in TARGETS {
            let plan = LegacyCompiler { target: t }
                .compile(&p, dir.path(), dir.path())
                .unwrap();
            assert!(line(&plan, "delegation marker").is_none(), "{t}");
        }
    }

    /// Commands and slots: reported, and not a byte of the generated files changes.
    #[test]
    fn commands_and_slots_are_reported_and_leave_the_files_unchanged() {
        let (dir, p) = migrated();
        let before: Vec<Plan> = TARGETS
            .iter()
            .map(|t| {
                LegacyCompiler { target: t }
                    .compile(&p, dir.path(), dir.path())
                    .unwrap()
            })
            .collect();
        for (rel, content) in [
            (
                "commands/brief.md",
                "---\ndescription: Refine an idea\n---\nRefine: $ARGUMENTS\n",
            ),
            (
                "skills/a-std/SKILL.md",
                "---\nname: a-std\ndescription: A\nmetadata:\n  armadai-slot: code-standards\n---\nA\n",
            ),
        ] {
            let path = dir.path().join(".armadai").join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, content).unwrap();
        }
        // slots on an existing agent: its file must not change
        let dev = dir.path().join(".armadai/agents/dev.md");
        let text = std::fs::read_to_string(&dev).unwrap();
        let text = text.replacen("---\n", "---\nslots: [code-standards, security]\n", 1);
        std::fs::write(&dev, text).unwrap();
        let (p2, _) = armadai_model::load_checked(dir.path()).unwrap();
        for (t, before) in TARGETS.iter().zip(before) {
            let plan = LegacyCompiler { target: t }
                .compile(&p2, dir.path(), dir.path())
                .unwrap();
            let lines = |e: &str| {
                let l = line(&plan, e).unwrap_or_else(|| panic!("{t}: no `{e}`"));
                (l.status, l.reason.clone())
            };
            assert_eq!(
                lines("command brief"),
                (Status::NotCompiled, Some("no command support yet".into()))
            );
            for e in ["agent dev skills", "agent dev slot code-standards"] {
                assert_eq!(lines(e), (Status::NotCompiled, Some(STEP4.into())), "{t}");
            }
            assert_eq!(
                lines("agent dev slot security"),
                (Status::NotCompiled, Some("no skill fills it".into()))
            );
            // the new skill aside, the files are those of the project without the additions
            let kept: Vec<&Artifact> = (plan.artifacts.iter())
                .filter(|a| a.produced_by != ProducedBy::skill("a-std"))
                .collect();
            assert_eq!(kept, before.artifacts.iter().collect::<Vec<_>>(), "{t}");
        }
    }

    #[test]
    fn native_model_wins_and_codex_defaults_to_pro() {
        let (_dir, mut p) = migrated();
        let model = |p: &Project, t: &str| {
            link_agents(p, t)
                .into_iter()
                .find(|a| a.name == "dev")
                .unwrap()
                .model
        };
        let dev = p.agents.get_mut("dev").unwrap();
        dev.front.tier = None;
        assert_eq!(model(&p, "codex").as_deref(), Some("gpt-6.1-sol"));
        p.agents.get_mut("dev").unwrap().front.native.insert(
            "codex".into(),
            armadai_model::yaml::from_str("model: gpt-5-codex").unwrap(),
        );
        assert_eq!(model(&p, "codex").as_deref(), Some("gpt-5-codex"));
        assert_eq!(model(&p, "copilot"), None);
    }

    #[test]
    fn the_journal_is_not_compiled_for_codex_and_copilot() {
        let (dir, _) = migrated();
        std::fs::write(
            dir.path().join(".armadai/agents/qa.md"),
            "---\ndescription: d\njournal: write\n---\nB\n",
        )
        .unwrap();
        let manifest = std::fs::read_to_string(dir.path().join(".armadai/project.yaml")).unwrap();
        std::fs::write(
            dir.path().join(".armadai/project.yaml"),
            format!("{manifest}sessions:\n  journal: true\n"),
        )
        .unwrap();
        let (p, _) = armadai_model::load_checked(dir.path()).unwrap();
        for t in TARGETS {
            let plan = LegacyCompiler { target: t }
                .compile(&p, dir.path(), dir.path())
                .unwrap();
            for e in ["journal", "agent qa journal"] {
                let l = line(&plan, e).unwrap_or_else(|| panic!("{t}: no `{e}`"));
                assert_eq!(
                    (l.status, l.reason.as_deref()),
                    (Status::NotCompiled, Some("Claude Code only")),
                    "{t} {e}"
                );
            }
            assert_eq!(
                plan.report
                    .lines
                    .iter()
                    .filter(|l| l.element.contains("journal"))
                    .count(),
                2,
                "{t}"
            );
        }
    }

    #[test]
    fn the_docs_instruction_is_not_compiled_for_codex_and_copilot_and_only_with_docs() {
        let (dir, _) = migrated();
        let (p, _) = armadai_model::load_checked(dir.path()).unwrap();
        for t in TARGETS {
            let plan = LegacyCompiler { target: t }
                .compile(&p, dir.path(), dir.path())
                .unwrap();
            assert!(line(&plan, "docs instruction").is_none(), "{t}");
        }
        let manifest = std::fs::read_to_string(dir.path().join(".armadai/project.yaml")).unwrap();
        std::fs::write(
            dir.path().join(".armadai/project.yaml"),
            format!("{manifest}docs: {{}}\n"),
        )
        .unwrap();
        let (p, _) = armadai_model::load_checked(dir.path()).unwrap();
        for t in TARGETS {
            let plan = LegacyCompiler { target: t }
                .compile(&p, dir.path(), dir.path())
                .unwrap();
            let l = line(&plan, "docs instruction").unwrap_or_else(|| panic!("{t}"));
            assert_eq!(
                (l.status, l.reason.as_deref()),
                (Status::NotCompiled, Some("Claude Code and OpenCode only")),
                "{t}"
            );
        }
    }

    #[test]
    fn the_session_link_is_not_compiled_for_codex_and_copilot() {
        let (dir, _) = migrated();
        std::fs::write(
            dir.path().join(".armadai/flows/evolution.yaml"),
            "steps:\n  s: { agent: qa }\nsession_link:\n  to: chantier\n  when: w\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join(".armadai/agents/qa.md"),
            "---\ndescription: d\n---\nB\n",
        )
        .unwrap();
        let (p, _) = armadai_model::load_checked(dir.path()).unwrap();
        for t in TARGETS {
            let plan = LegacyCompiler { target: t }
                .compile(&p, dir.path(), dir.path())
                .unwrap();
            let l = line(&plan, "flow evolution session link").unwrap_or_else(|| panic!("{t}"));
            assert_eq!(
                (l.status, l.reason.as_deref()),
                (Status::NotCompiled, Some("Claude Code only")),
                "{t}"
            );
            assert_eq!(
                plan.report
                    .lines
                    .iter()
                    .filter(|l| l.element.contains("session link"))
                    .count(),
                1,
                "{t}"
            );
        }
    }
}
