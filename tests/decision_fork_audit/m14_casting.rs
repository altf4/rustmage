use super::*;

#[test]
fn one_foreign_milled_adventure_reconstructs_during_resolution() {
    const MILL: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
            &[
                Instruction::mill(PlayerSet::Targeted, 5),
                Instruction::CastOneMilledSpellFree {
                    spell_kinds: INSTANT_OR_SORCERY,
                },
            ],
        ),
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Opt"])
        .rules("Opt", &MILL)
        .other_top(&["Divination", "Bonecrusher Giant", "Island"])
        .start(&mut audit);
    t.cast("Opt", Some(Target::Player(P1)));
    t.pass();
    assert_eq!(t.kind(), K::ResolutionCasts);
    let object = t.game().object_ref(t.id("Bonecrusher Giant"));
    let other = t.game().object_ref(t.id("Divination"));
    t.reject(Action::CastExiledDuringResolution {
        object,
        face: CastFace::Normal,
    });
    t.act(Action::CastExiledDuringResolution {
        object,
        face: CastFace::Adventure,
    });
    t.act(Action::ChooseTarget {
        target: Target::Player(P1),
    });
    t.finish_payment();
    t.reject(Action::CastExiledDuringResolution {
        object: other,
        face: CastFace::Normal,
    });
    t.act(Action::FinishResolutionCasts);
    let cast = t.game().state.stack.last().unwrap().cast.unwrap();
    assert_eq!(cast.origin, Zone::Graveyard);
    assert_eq!(cast.method, CastMethod::Free);
    t.pass();
    assert_eq!(t.game().state.players[1].life, 18);
    audit.check(&[K::ResolutionCasts, K::Targets]);
}
