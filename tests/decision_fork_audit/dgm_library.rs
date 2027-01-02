use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    const SOURCE: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::CastFromHand(&TriggerCondition::SpellCast {
                relation: CastRelation::Any,
                filter: CastFilter::Any,
                ordinal: None,
            }),
            &[Instruction::ExileCastSpellThenCastSharedType],
        )],
        ..CardRules::EMPTY
    };
    for accept in [false, true] {
        let mut t = Deal::new(&["Hill Giant", "Think Twice"])
            .rules("Hill Giant", &SOURCE)
            .top(&["Island", "Grizzly Bears", "Shock"])
            .start(audit);
        t.resolve("Hill Giant");
        let original = t.id("Think Twice");
        t.cast("Think Twice", None);
        t.pass();
        assert_eq!(t.kind(), K::ResolutionCasts);
        let batch = t.game().observe(P1).cascade.unwrap().exiled;
        let hit = t.game().object_ref(t.id("Shock"));
        assert_eq!(batch.len(), 4);
        assert_eq!(batch[0], t.game().object_ref(original));
        assert_eq!(batch[3], hit);
        t.reject(Action::CastExiledDuringResolution {
            object: batch[0],
            face: CastFace::Normal,
        });
        if accept {
            t.act(Action::CastExiledDuringResolution {
                object: hit,
                face: CastFace::Normal,
            });
            t.act(Action::ChooseTarget {
                target: Target::Player(P1),
            });
            t.finish_payment();
            assert_eq!(t.game().state.stack.len(), 1);
            assert_eq!(t.game().state.stack[0].cast.unwrap().origin, Zone::Exile);
            t.pass();
        } else {
            t.act(Action::FinishResolutionCasts);
        }
        assert_eq!(t.game().state.players[1].life, if accept { 18 } else { 20 });
        assert_eq!(t.game().object_view(original).zone, Zone::Library);
        assert!(t.game().observe(P1).cascade.is_none());
    }

    const DRAW_DISCARD: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
            &[
                Instruction::draw(3),
                Instruction::Discard {
                    players: PlayerSet::Controller,
                    amount: DiscardAmount::Cards(AmountValue::Fixed(1)),
                    remember: Some(DiscardResult::ManaValue),
                },
                Instruction::damage_amount(AmountValue::PaidDiscardManaValue),
            ],
        ),
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Divination"])
        .rules("Divination", &DRAW_DISCARD)
        .top(&["Fire // Ice", "Island", "Shock"])
        .start(audit);
    t.cast("Divination", Some(Target::Player(P1)));
    t.pass();
    assert_eq!(t.kind(), K::EffectDiscard);
    let card = t.id("Fire // Ice");
    assert!(!t.game().observe(P1).objects.iter().any(|o| o.id == card));
    t.act(Action::Discard { card });
    assert_eq!(t.game().state.players[1].life, 16);
    assert!(t.game().state.stack.is_empty());
}
