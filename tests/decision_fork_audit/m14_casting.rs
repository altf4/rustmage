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

#[test]
fn private_imprint_fixed_payment_and_public_copy_reconstruct_in_sequence() {
    const IMPRINT: CardRules = CardRules {
        effect: Effect::Creature(1, 1),
        keywords: Keywords::HASTE,
        triggers: &[TriggeredAbility::enters(&[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ExileFromHandLinked,
            players: PlayerSet::Controller,
            filter: SacrificeFilter {
                kinds: INSTANT_KIND,
                tokens: Some(false),
                ..SacrificeFilter::ANY
            },
            amount: AmountValue::Fixed(1),
            optional_skip: Some(0),
        }])],
        activated: &[ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::ZERO),
            &[
                Instruction::ActivationXFromLinkedExileManaValue,
                Instruction::CopyLinkedExileCardsCastFree,
            ],
        )],
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    {
        let mut forced = Deal::new(&["Hill Giant", "Divination"])
            .rules("Hill Giant", &IMPRINT)
            .start(&mut audit);
        forced.resolve("Hill Giant");
        forced.pass();
        assert_eq!(forced.kind(), K::EffectChoice);
        assert!(
            forced
                .game()
                .observe(P0)
                .effect_choice
                .unwrap()
                .candidates
                .is_empty()
        );
        forced.act(Action::DeclineEffectPayment);
        forced.announce_ability("Hill Giant", 0);
        forced.finish_payment();
        assert_eq!(forced.game().state.stack.last().unwrap().x, Some(0));
        forced.pass();
        assert_eq!(forced.kind(), K::Priority);
        assert!(forced.game().observe(P1).linked_exile.is_empty());
    }
    let mut t = Deal::new(&["Hill Giant", "Shock", "Think Twice"])
        .rules("Hill Giant", &IMPRINT)
        .start(&mut audit);
    t.resolve("Hill Giant");
    t.until(K::EffectChoice);
    assert!(t.game().observe(P1).effect_choice.is_none());
    let object = t.game().object_ref(t.id("Shock"));
    t.act(Action::SelectResolutionExile { object });
    let original = t.game().object_ref(object.card);
    assert_eq!(t.game().observe(P1).linked_exile[0].exiled, original);
    t.announce_ability("Hill Giant", 0);
    assert_eq!(t.game().observe(P0).announcing.unwrap().x, Some(1));
    t.reject(Action::ChooseX { value: 0 });
    t.finish_payment();
    t.pass();
    let copy = t
        .game()
        .observe(P1)
        .resolution_free_casts
        .unwrap()
        .remaining[0];
    assert_ne!(copy.card, original.card);
    let cast = |object| Action::CastExiledDuringResolution {
        object,
        face: CastFace::Normal,
    };
    t.reject(cast(original));
    t.act(cast(copy));
    t.act(Action::ChooseTarget {
        target: Target::Player(P1),
    });
    t.finish_payment();
    if t.kind() == K::ResolutionCasts {
        t.act(Action::FinishResolutionCasts);
    }
    t.pass();
    assert_eq!(t.game().state.players[1].life, 18);
    assert_eq!(t.game().object_ref(original.card), original);
    audit.check(&[K::EffectChoice, K::PayCosts, K::ResolutionCasts, K::Targets]);
}
