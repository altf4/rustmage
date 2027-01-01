//! The chosen exile is public and each distinct card copy has its own announcement.
use super::*;

#[test]
fn exile_choice_and_successive_free_copies_reconstruct_after_source_departure() {
    const WALKER: CardRules = CardRules {
        effect: Effect::Permanent,
        extras: &CardExtras {
            starting_loyalty: 7,
            ..CardExtras::EMPTY
        },
        activated: &[ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[
                Instruction::ExileTopLibrary {
                    players: PlayerSet::Controller,
                    amount: AmountValue::Fixed(10),
                    result: LibraryExile::Remember,
                },
                Instruction::CopyRememberedExileCastFreeRepeated {
                    kinds: INSTANT_OR_SORCERY,
                    copies: 3,
                },
            ],
        )],
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    let walker = "Chandra, Dressed to Kill";
    let mut t = Deal::new(&[walker])
        .rules(walker, &WALKER)
        .top(&["Shock", "Divination", "Grizzly Bears", "Island", "Forest"])
        .start(&mut audit);
    t.resolve(walker);
    t.announce_ability(walker, 0);
    t.finish_payment();
    assert_eq!(t.game().object_view(t.id(walker)).zone, Zone::Graveyard);
    t.pass();
    let original = t.game().object_ref(t.id("Shock"));
    let other = t.game().object_ref(t.id("Divination"));
    for viewer in [P0, P1] {
        let choice = t.game().observe(viewer).effect_choice.unwrap();
        assert!(!choice.optional);
        assert_eq!(choice.candidates.len(), 2);
        assert!(choice.candidates.contains(&original));
        assert!(choice.candidates.contains(&other));
    }
    t.reject(Action::ChooseEffectObject {
        object: t.game().object_ref(t.id("Grizzly Bears")),
    });
    t.act(Action::ChooseEffectObject { object: original });
    let offer = t.game().observe(P0).resolution_free_casts.unwrap();
    assert_eq!(offer.origin, Zone::Exile);
    assert_eq!(offer.casts_remaining, Some(3));
    assert_eq!(offer.remaining.len(), 3);
    let cast = |object| Action::CastExiledDuringResolution {
        object,
        face: CastFace::Normal,
    };
    t.reject(cast(original));
    t.reject(cast(other));
    for (index, player) in [(2, P1), (0, P0)] {
        let copy = offer.remaining[index];
        t.act(cast(copy));
        t.act(Action::ChooseTarget {
            target: Target::Player(player),
        });
        t.finish_payment();
        t.reject(cast(copy));
    }
    t.act(Action::FinishResolutionCasts);
    assert_eq!(t.game().state.stack.len(), 2);
    for _ in 0..2 {
        t.pass();
    }
    for player in [P0, P1] {
        assert_eq!(t.game().state.players[player.index()].life, 18);
    }
    assert_eq!(t.game().object_view(original.card).zone, Zone::Exile);
    assert_eq!(t.game().object_view(other.card).zone, Zone::Exile);
    audit.check(&[K::EffectChoice, K::ResolutionCasts, K::Targets]);
}
