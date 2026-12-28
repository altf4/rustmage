use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    historic_library_choice(audit);
    historic_graveyard_cost(audit);
    countered_exile_replacement(audit);
    retained_split_choice(audit);
    shared_graveyard_lands_enter_after_both_seats_choose(audit);
}

fn historic_library_choice(audit: &mut Audit) {
    const LOOK: CardRules = spell(
        &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(3),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Historic,
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
        ))],
    );
    let mut t = Deal::new(&["Opt"])
        .rules("Opt", &LOOK)
        .top(&["The Irencrag", "Hill Giant", "Boseiju, Who Endures"])
        .start(audit);
    t.resolve("Opt");
    assert_eq!(t.kind(), K::EffectLibrarySelection);
    let choice = t.game().observe(P0).library_selection.unwrap();
    assert_eq!(choice.candidates.len(), 2);
    assert!(t.game().observe(P1).library_selection.is_none());
    let card = choice
        .remaining
        .iter()
        .find(|object| object.card == named("Boseiju, Who Endures"))
        .unwrap()
        .id;
    t.act(Action::SelectLibrary { card });
    if t.kind() == K::EffectLibrarySelection {
        t.act(Action::FinishLibrarySelection);
    }
    assert_eq!(t.game().object_view(card).zone, Zone::Hand);
}

fn historic_graveyard_cost(audit: &mut Audit) {
    const PAY: CardRules = spell(&[
        Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(2)),
        Instruction::ChooseObjects {
            kind: EffectChoiceKind::ExileGraveyardAsCostMatching(SearchFilter::Historic),
            players: PlayerSet::Controller,
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 0,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
            amount: 1,
            optional_skip: Some(0),
        },
    ]);
    for pay in [false, true] {
        let mut t = Deal::new(&["Opt"])
            .rules("Opt", &PAY)
            .top(&["Hill Giant", "The Irencrag"])
            .start(audit);
        t.resolve("Opt");
        assert_eq!(t.kind(), K::EffectChoice);
        let artifact = t.id("The Irencrag");
        let reference = t.game().object_ref(artifact);
        let choice = t.game().observe(P0).effect_choice.unwrap();
        assert_eq!(choice.candidates, vec![reference]);
        if pay {
            t.act(Action::Sacrifice { object: reference });
            assert_eq!(t.game().object_view(artifact).zone, Zone::Exile);
        } else {
            t.act(Action::DeclineEffectPayment);
            assert_eq!(t.game().object_view(artifact).zone, Zone::Graveyard);
        }
    }
}

fn countered_exile_replacement(audit: &mut Audit) {
    const EGG: CardRules = CardRules {
        extras: &CardExtras {
            opening_hand_battlefield: true,
            zone_replacement: Some(ZoneReplacementRule::ExileSelfDeathWithCounters {
                kind: CounterKind::Egg,
                amount: 3,
            }),
            ..CardExtras::EMPTY
        },
        ..opener(2, 2)
    };
    const GRAVEYARD_EXILE: CardRules = CardRules {
        effect: Effect::Permanent,
        extras: &CardExtras {
            opening_hand_battlefield: true,
            zone_replacement: Some(ZoneReplacementRule::ExileAllCardsAndTokens),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    for egg in [false, true] {
        let mut t = Deal::new(&["Grizzly Bears", "Rest in Peace", "Shock"])
            .rules("Grizzly Bears", &EGG)
            .rules("Rest in Peace", &GRAVEYARD_EXILE)
            .start(audit);
        let card = t.id("Grizzly Bears");
        t.cast("Shock", Some(Target::Card(card)));
        t.pass();
        assert_eq!(t.kind(), K::ZoneReplacement);
        let effect = if egg {
            ZoneReplacementKind::ExileWithCounter {
                source: t.game().object_ref(card),
                counter: CounterKind::Egg,
            }
        } else {
            ZoneReplacementKind::Exile
        };
        t.act(Action::ChooseZoneReplacement { effect });
        assert_eq!(t.game().object_view(card).zone, Zone::Exile);
        assert_eq!(
            t.game().counter_count(card, CounterKind::Egg),
            if egg { 3 } else { 0 }
        );
    }
}

fn retained_split_choice(audit: &mut Audit) {
    const SPLIT: CardRules = spell(&[Instruction::AddTurnRetainedManaSplitScaled {
        first: ChoiceColor::Red,
        second: ChoiceColor::Green,
        amount: AmountValue::Fixed(5),
    }]);
    let mut t = Deal::new(&["Opt"]).rules("Opt", &SPLIT).start(audit);
    t.resolve("Opt");
    assert_eq!(t.kind(), K::EffectMana);
    t.act(Action::ChooseMana {
        production: [0, 0, 0, 2, 3, 0],
    });
    assert!(
        t.game().observe(P0).mana_lots.iter().any(|lot| {
            lot.retention == ManaRetention::Turn && lot.amounts == [0, 0, 0, 2, 3, 0]
        })
    );
}

fn shared_graveyard_lands_enter_after_both_seats_choose(audit: &mut Audit) {
    const RETURN: CardRules = spell(&[
        Instruction::Mill(PlayerSet::Each, MillAmount::Fixed(3)),
        Instruction::ChooseObjects {
            kind: EffectChoiceKind::ReturnOwnGraveyardLands,
            players: PlayerSet::Each,
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 0,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
            amount: 2,
            optional_skip: None,
        },
    ]);
    let mut t = Deal::new(&["Opt"])
        .rules("Opt", &RETURN)
        .top(&["Boseiju, Who Endures", "Plains", "Mountain"])
        .other_top(&["Island", "Shock", "Hill Giant"])
        .start(audit);
    t.resolve("Opt");
    let first = t.game().observe(P0).effect_choice.unwrap();
    assert_eq!(first.required, [2, 1]);
    for object in first.candidates.into_iter().take(2) {
        t.act(Action::SelectLand { object });
        assert_eq!(t.game().object_view(object.card).zone, Zone::Graveyard);
    }
    assert_eq!(t.game().actor(), Some(P1));
    let second = t.game().observe(P1).effect_choice.unwrap();
    let [object] = second.candidates.as_slice() else {
        panic!("the other chooser must return their only eligible land");
    };
    t.act(Action::SelectLand { object: *object });
    for selected in second.selected.iter().flatten().chain([object]) {
        assert_eq!(t.game().object_view(selected.card).zone, Zone::Battlefield);
    }
}
