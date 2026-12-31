use super::*;

#[test]
fn shuffle_after_private_library_exile_reconstructs_for_both_seats() {
    const INVERT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::ExileLibrariesFaceDown(PlayerSet::Controller),
                Instruction::ShuffleGraveyardIntoLibrary(PlayerSet::Controller),
            ],
        ),
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Shock", "Lightning Strike", "Divination"])
        .rules("Divination", &INVERT)
        .start(&mut audit);
    for spell in ["Shock", "Lightning Strike"] {
        t.cast(spell, Some(Target::Player(P1)));
        t.pass();
    }
    let hidden = t.game().state.players[P0.index()].library.clone();
    t.resolve("Divination");
    assert_eq!(t.game().state.players[P0.index()].library.len(), 2);
    for p in [P0, P1] {
        let view = t.game().observe(p);
        assert!(view.objects.iter().all(|o| !hidden.contains(&o.id)));
    }
    t.pass();
}
