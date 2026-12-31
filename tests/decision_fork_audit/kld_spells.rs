//! Reconstruct the exact spell and damage-source choices introduced by Kaladesh.
use super::*;

#[test]
fn kld_spell_and_damage_source_continuations_are_owned() {
    const RETARGET: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::SPELL)),
            &[Instruction::ChangeTargetSpellTargets],
        ),
        ..CardRules::EMPTY
    };
    const PREVENT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::PreventChosenSourceDamageToControllerThisTurn],
        ),
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    {
        let mut trial = Deal::new(&["Shock", "Opt", "Consider"])
            .rules("Opt", &RETARGET)
            .rules("Consider", &PREVENT)
            .start(&mut audit);
        trial.cast("Shock", Some(Target::Player(P0)));
        let spell = trial.id("Shock");
        trial.cast("Opt", Some(Target::Spell(spell)));
        trial.pass();
        assert_eq!(trial.kind(), K::Retarget);
        trial.act(Action::SetStackTarget {
            index: 0,
            target: Target::Player(P1),
        });
        trial.act(Action::RestoreStackTarget { index: 0 });
        trial.act(Action::SetStackTarget {
            index: 0,
            target: Target::Player(P1),
        });
        trial.act(Action::FinishStackTargets);
        assert_eq!(
            trial.game().observe(P0).stack[0].targets[0].target,
            Target::Player(P1)
        );

        trial.cast("Consider", None);
        trial.pass();
        assert_eq!(trial.kind(), K::DamageSource);
        let choice = trial.game().observe(P0).damage_source_choice.unwrap();
        assert!(choice.through_end_of_turn);
        assert!(trial.game().observe(P1).damage_source_choice.is_none());
        let source = trial.game().object_ref(spell);
        assert!(choice.candidates.contains(&source));
        trial.act(Action::ChooseDamageSource { source });
        let shields = trial.game().observe(P1).chosen_source_shields.unwrap();
        assert!(shields[0].through_end_of_turn);
        assert_eq!(shields[0].chosen, DamageSourceRef::Object(source));
        trial.pass();
        assert_eq!(trial.game().state.players[P1.index()].life, 18);
    }
    audit.check(&[K::Retarget, K::DamageSource]);
}

#[test]
fn a_forced_single_retarget_has_a_public_exact_recipient_and_replays_once() {
    const RETARGET: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        keywords: Keywords::FLASH,
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Union(&[
                TargetRule::SPELL,
                TargetRule::ABILITY,
            ]))),
            program: &[Instruction::ChangeOneStackTargetToSource],
        }],
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    for accept in [false, true] {
        let mut trial = Deal::new(&["Shock", "Grizzly Bears", "Merfolk Trickster"])
            .rules("Merfolk Trickster", &RETARGET)
            .start(&mut audit);
        trial.resolve("Grizzly Bears");
        trial.cast("Shock", Some(trial.target("Grizzly Bears")));
        let spell = trial.id("Shock");
        trial.resolve("Merfolk Trickster");
        trial.act(Action::ChooseTarget {
            target: Target::Spell(spell),
        });
        trial.pass();
        assert_eq!(trial.kind(), K::Retarget);
        let source = trial.id("Merfolk Trickster");
        let recipient = trial.game().object_ref(source);
        for viewer in [P0, P1] {
            let retarget = trial.game().observe(viewer).retarget.unwrap();
            assert_eq!(retarget.required_target, Some(recipient));
        }
        trial.act(if accept {
            Action::SetStackTarget {
                index: 0,
                target: Target::Card(source),
            }
        } else {
            Action::FinishStackTargets
        });
        assert_eq!(trial.kind(), K::Priority);
        trial.pass();
        assert_eq!(
            trial.game().object_view(source).damage,
            if accept { 2 } else { 0 }
        );
        assert_eq!(
            trial.game().object_view(trial.id("Grizzly Bears")).zone,
            if accept {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
    }
    audit.check(&[K::Retarget]);
}

#[test]
fn a_countered_spells_public_template_survives_the_optional_copy_fork() {
    const COUNTER: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::SpellOfKindsTargetsPlayer {
                kinds: INSTANT_OR_SORCERY,
                relation: CastRelation::You,
            })),
            &[
                Instruction::CounterSpellAndCaptureForCopy,
                Instruction::MayCopyCastSpellWithKeywords(Keywords::NONE),
            ],
        ),
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    for accept in [false, true] {
        let mut trial = Deal::new(&["Shock", "Negate"])
            .rules("Negate", &COUNTER)
            .start(&mut audit);
        trial.cast("Shock", Some(Target::Player(P0)));
        let victim = trial.id("Shock");
        trial.cast("Negate", Some(Target::Spell(victim)));
        trial.pass();
        assert_eq!(trial.kind(), K::EffectOptional);
        assert_eq!(trial.game().object_view(victim).zone, Zone::Graveyard);
        trial.act(Action::ChooseOptional { accept });
        if accept {
            assert_eq!(trial.kind(), K::Retarget);
            trial.act(Action::SetStackTarget {
                index: 0,
                target: Target::Player(P1),
            });
            trial.act(Action::FinishStackTargets);
            assert!(trial.game().observe(P1).stack[0].is_copy);
            trial.pass();
        }
        assert_eq!(trial.game().state.players[P0.index()].life, 20);
        assert_eq!(
            trial.game().state.players[P1.index()].life,
            if accept { 18 } else { 20 }
        );
    }
    audit.check(&[K::EffectOptional, K::Retarget]);
}
