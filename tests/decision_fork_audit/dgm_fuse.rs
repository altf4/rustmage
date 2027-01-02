use super::*;

// Keep the physical and half records of an existing two-color split card.
// The parent program exercises two independent target occurrences.
const FUSED: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::PLAYER),
            TargetSpec::one(TargetRule::PLAYER),
        ]),
        &[
            Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(1)),
            Instruction::SelectGroup(1),
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
        ],
    ),
    extras: &CardExtras {
        split_faces: Some([
            Card::from_catalogue_id(16540),
            Card::from_catalogue_id(16541),
        ]),
        fuse: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

pub(super) fn exercise(audit: &mut Audit) {
    const OFFER: CardRules = spell(&[Instruction::CastHandFreeUpTo(AmountValue::Fixed(4))]);
    for method in [CastMethod::Normal, CastMethod::Free] {
        let mut t = Deal::new(&["Divination", "Fire // Ice"])
            .rules("Divination", &OFFER)
            .rules("Fire // Ice", &FUSED)
            .start(audit);
        let card = t.id("Fire // Ice");
        let object = t.game().object_ref(card);
        t.reject(Action::AnnounceCast { card });
        if method == CastMethod::Free {
            t.resolve("Divination");
            assert_eq!(t.kind(), K::ResolutionCasts);
            assert!(t.game().observe(P1).resolution_free_casts.is_none());
            t.reject(Action::CastFreeDuringResolution {
                object,
                face: CastFace::Normal,
            });
            t.act(Action::CastFreeDuringResolution {
                object,
                face: CastFace::Fused,
            });
        } else {
            t.act(Action::AnnounceSplit {
                card,
                half: SplitHalf::Both,
                method,
                flash_surcharge: false,
            });
        }
        for _ in 0..2 {
            assert_eq!(t.kind(), K::Targets);
            t.act(Action::ChooseTarget {
                target: Target::Player(P1),
            });
        }
        t.finish_payment();
        if method == CastMethod::Free {
            t.act(Action::FinishResolutionCasts);
        }
        let cast = t.game().state.stack[0].cast.unwrap();
        assert_eq!(
            (cast.origin, cast.face, cast.method),
            (Zone::Hand, CastFace::Fused, method)
        );
        assert_eq!(cast.payment == [0; 6], method == CastMethod::Free);
        assert_eq!(
            t.game().observe(P1).spell_characteristics[0].face,
            CastFace::Fused
        );
        t.pass();
        assert_eq!(t.game().state.players[P1.index()].life, 18);
        assert_eq!(t.game().state.players[P1.index()].cards_drawn_this_turn, 1);
        assert_eq!(t.game().object_view(card).zone, Zone::Graveyard);
    }
}
