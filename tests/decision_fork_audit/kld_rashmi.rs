//! Reconstruct a public top-card offer and the exact revealed hand fallback.
use super::*;

const OBSERVER: CardRules = CardRules {
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: Some(1),
        },
        &[Instruction::RevealLibraryTopSpellBelowManaValueElseHand(
            AmountValue::CastSpellManaValue,
        )],
    )],
    ..opener(2, 3)
};

pub(super) fn exercise(audit: &mut Audit) {
    for cast in [false, true] {
        let mut trial = Deal::new(&["Solemn Simulacrum", "Grizzly Bears"])
            .rules("Grizzly Bears", &OBSERVER)
            .top(&["Mind Stone", "Opt"])
            .start(audit);
        trial.cast("Solemn Simulacrum", None);
        trial.pass();
        assert_eq!(trial.kind(), K::ResolutionCasts);
        let reveal = trial.game().observe(P0).library_cast_look.unwrap();
        let object = reveal.cards[0].reference;
        let card = object.card;
        assert_eq!(reveal.cards[0].card, named("Mind Stone"));
        let next = trial.game().state.players[P0.index()]
            .library
            .iter()
            .rev()
            .nth(1)
            .copied()
            .unwrap();
        let remaining = trial.game().object_ref(next);
        for viewer in [P0, P1] {
            let view = trial.game().observe(viewer);
            let looked = view.library_cast_look.unwrap();
            assert!(looked.public);
            assert_eq!(looked.cards.len(), 1);
            assert_eq!(looked.cards[0].reference, object);
        }
        trial.reject(Action::CastRevealedDuringResolution {
            object: remaining,
            face: CastFace::Normal,
        });
        if cast {
            trial.act(Action::CastRevealedDuringResolution {
                object,
                face: CastFace::Normal,
            });
            trial.pay();
            assert_eq!(trial.game().object_view(card).zone, Zone::Stack);
            assert_eq!(trial.kind(), K::Priority);
        } else {
            trial.act(Action::FinishResolutionCasts);
            assert_eq!(trial.game().object_view(card).zone, Zone::Hand);
            assert!(
                trial
                    .game()
                    .observe(P1)
                    .known_hand
                    .contains(&trial.game().object_ref(card))
            );
        }
        assert_eq!(trial.game().object_view(remaining.card).zone, Zone::Library);
    }
}
