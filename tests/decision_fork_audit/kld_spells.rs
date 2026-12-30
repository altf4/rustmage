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
