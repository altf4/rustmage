use super::*;

#[test]
fn the_next_hand_spell_return_and_its_competing_rebound_reconstruct_on_resolution() {
    const GRANT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::ReturnNextHandInstantSorceryOnResolution],
        ),
        ..CardRules::EMPTY
    };
    const SPELL: CardRules = CardRules {
        effect: Effect::Spell(TargetPlan::NONE, &[Instruction::gain_life(1)]),
        keywords: Keywords::REBOUND,
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    for (effect, destination) in [
        (ZoneReplacementKind::ReturnToHandOnResolution, Zone::Hand),
        (ZoneReplacementKind::Rebound, Zone::Exile),
    ] {
        let mut trial = Deal::new(&["Opt", "Giant Growth"])
            .rules("Opt", &GRANT)
            .rules("Giant Growth", &SPELL)
            .start(&mut audit);
        let spell = trial.id("Giant Growth");
        trial.resolve("Opt");
        trial.cast("Giant Growth", None);
        assert_eq!(trial.game().state.stack.len(), 1);
        assert!(
            trial.game().state.stack[0]
                .cast
                .unwrap()
                .return_to_hand_on_resolution
        );
        trial.pass();
        assert_eq!(trial.kind(), K::ZoneReplacement);
        assert!(trial.game().observe(P1).zone_replacement_choice.is_none());
        trial.act(Action::ChooseZoneReplacement { effect });
        assert_eq!(trial.game().object_view(spell).zone, destination);
        assert_eq!(trial.game().state.players[P0.index()].life, 21);
    }
    audit.check(&[K::ZoneReplacement]);
}
