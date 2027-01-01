use super::*;
use Instruction::*;

pub(super) fn exercise(audit: &mut Audit) {
    dom_black_red::exercise_search(audit);
    controlled_search(audit);
    {
        const EXILE_OR_OUTSIDE: CardRules = spell(&[
            ExileControllerLibraryTopLinked(1),
            ChooseOwnedExiledOrOutsideCardToHand(SearchFilter::Artifact),
        ]);
        let mut t = Deal::new(&["Opt"])
            .rules("Opt", &EXILE_OR_OUTSIDE)
            .top(&["Candy Trail"])
            .pool(&["Short Bow"])
            .start(audit);
        t.resolve("Opt");
        let card = t.id("Candy Trail");
        t.act(Action::ChooseSearch { card });
        t.act(Action::FinishSearch);
        assert_eq!(t.game().object_view(card).zone, Zone::Hand);
    }
    paired_private_top(audit, false);
    paired_private_top(audit, true);
    const NAMES: CardRules = spell(&[SearchGraveyardHandLibraryForNames([
        "Short Bow",
        "Swiftfoot Boots",
    ])]);
    const HAND: CardRules = spell(&[SearchHandAndOrLibrary(SearchFilter::Creature)]);
    for (rule, zones) in [
        (
            &NAMES,
            Action::ChooseGraveyardHandLibrarySearchZones {
                graveyard: true,
                hand: true,
                library: true,
            },
        ),
        (
            &HAND,
            Action::ChooseHandLibrarySearchZones {
                hand: true,
                library: true,
            },
        ),
    ] {
        let mut t = Deal::new(&["Opt", "Bear Cub", "Short Bow"])
            .top(&["Swiftfoot Boots", "Grizzly Bears"])
            .rules("Opt", rule)
            .start(audit);
        t.resolve("Opt");
        t.act(zones);
        t.first(K::HandLibrarySearch);
    }
    {
        const ZONES: CardRules = spell(&[
            Instruction::mill(PlayerSet::Controller, 1),
            SearchLibraryAndOrGraveyardToHand(SearchFilter::Creature),
        ]);
        let mut t = Deal::new(&["Opt"])
            .rules("Opt", &ZONES)
            .top(&["Bear Cub", "Grizzly Bears"])
            .start(audit);
        t.resolve("Opt");
        t.act(Action::ChooseSearchZones {
            library: true,
            graveyard: true,
        });
        t.first(K::LibraryGraveyardSearch);
    }
    {
        const SEARCH: CardRules = spell(&[Instruction::search(SearchSpec {
            filter: SearchFilter::Creature,
            maximum: 1,
            destination: SearchDestination::HandOrGraveyard,
            tapped: false,
            reveal: true,
        })]);
        let mut t = Deal::new(&["Opt"])
            .rules("Opt", &SEARCH)
            .top(&["Bear Cub", "Grizzly Bears"])
            .start(audit);
        t.resolve("Opt");
        t.pick(|a| matches!(a, Action::ChooseSearch { .. }));
        if t.game().legal_actions().contains(&Action::FinishSearch) {
            t.act(Action::FinishSearch);
        }
        t.pick(|a| matches!(a, Action::ChooseSearchDestination { .. }));
    }
    {
        // A distributed search changes actor and exposes just the chosen cards.
        const SPLIT: CardRules = spell(&[Instruction::search(SearchSpec {
            filter: SearchFilter::Creature,
            maximum: 2,
            destination: SearchDestination::OpponentChosenHandRestGraveyard,
            tapped: false,
            reveal: true,
        })]);
        let mut t = Deal::new(&["Opt"])
            .rules("Opt", &SPLIT)
            .top(&["Bear Cub", "Grizzly Bears", "Hill Giant"])
            .start(audit);
        t.resolve("Opt");
        for _ in 0..2 {
            t.pick(|a| matches!(a, Action::ChooseSearch { .. }));
        }
        t.act(Action::FinishSearch);
        assert_eq!(t.game().observe(P1).decision, "library_search_destination");
        t.pick(|a| matches!(a, Action::ChooseSearchHand { .. }));
    }
}

fn controlled_search(audit: &mut Audit) {
    const CONTROL: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
            &[ControlTargetPlayerNextTurn],
        ),
        ..CardRules::EMPTY
    };
    const TUTOR: CardRules = CardRules {
        activated: &[ability(&[Instruction::search(SearchSpec {
            filter: SearchFilter::Any,
            maximum: 1,
            destination: SearchDestination::Hand,
            tapped: false,
            reveal: false,
        })])],
        ..opener(2, 2)
    };
    let mut t = Deal::new(&["Opt"])
        .other(&["Hill Giant"])
        .rules("Opt", &CONTROL)
        .rules("Hill Giant", &TUTOR)
        .start(audit);
    t.cast("Opt", Some(Target::Player(P1)));
    t.pass();
    t.main_phase(2);
    t.activate("Hill Giant", 0);
    t.pass();
    assert_eq!(t.kind(), K::EffectSearch);
    assert_eq!(t.game().semantic_actor(), Some(P1));
    assert_eq!(t.game().actor(), Some(P0));
    let view = t.game().observe(P0);
    assert!(view.owned_outside.unwrap()[1].is_none());
    let search = view.search_choice.unwrap();
    assert!(!search.cards.is_empty());
    assert!(
        search
            .cards
            .iter()
            .all(|c| c.owner == P1 && c.zone == Zone::Library)
    );
    let card = search.cards[0].id;
    t.act(Action::ChooseSearch { card });
    if t.game().legal_actions().contains(&Action::FinishSearch) {
        t.act(Action::FinishSearch);
    }
    let can_see = |t: &Trial<'_>| {
        t.game()
            .observe(P0)
            .objects
            .iter()
            .any(|o| o.id == card && o.zone == Zone::Hand)
    };
    assert!(can_see(&t));
    t.main_phase(3);
    assert!(!can_see(&t));
    // The current view has lost access. Replay still has to explain the
    // private search and the card previously seen in the controlled hand.
    t.act(Action::Pass);
}

fn paired_private_top(audit: &mut Audit, blocked: bool) {
    const PAIRED: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::PLAYER,
                min: 2,
                max: 2,
            }),
            &[EachTargetedPlayerSearchesToTop],
        ),
        ..CardRules::EMPTY
    };
    const PROHIBITION: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OpponentOwnLibrarySearchProhibited],
        }],
        extras: &CardExtras {
            opening_hand_battlefield: true,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let mut deal = Deal::new(&["Opt"])
        .top(&["Bear Cub", "Grizzly Bears"])
        .rules("Opt", &PAIRED);
    if blocked {
        deal = deal
            .other(&["Leyline of Resonance"])
            .rules("Leyline of Resonance", &PROHIBITION);
    }
    let mut t = deal.start(audit);
    t.announce("Opt");
    for player in [P1, P0] {
        t.act(Action::ChooseTarget {
            target: Target::Player(player),
        });
    }
    if t.game().legal_actions().contains(&Action::FinishTargets) {
        t.act(Action::FinishTargets);
    }
    t.pay();
    t.pass();
    for player in [P0, P1].into_iter().skip(usize::from(blocked)) {
        assert_eq!(t.kind(), K::EffectSearch);
        assert_eq!(t.game().semantic_actor(), Some(player));
        t.pick(|action| matches!(action, Action::ChooseSearch { .. }));
        t.act(Action::FinishSearch);
    }
    assert_eq!(
        t.game().observe(P0).known_library_top[P0.index()].is_none(),
        blocked
    );
    assert!(t.game().observe(P1).known_library_top[P1.index()].is_some());
    assert!(t.game().observe(P0).known_library_top[P1.index()].is_none());
    assert!(t.game().observe(P1).known_library_top[P0.index()].is_none());
}

#[test]
fn paid_private_discard_leads_to_an_exact_mana_value_search() {
    const SEARCH: CardRules = spell(&[
        Instruction::may_pay(
            &[ResolutionCost {
                objects: Some(ResolutionObjectCost {
                    cost: AdditionalCost {
                        filter: SacrificeFilter {
                            nonland: true,
                            ..SacrificeFilter::ANY
                        },
                        ..AdditionalCost::DISCARD
                    },
                    count: 1,
                }),
                ..ResolutionCost::FREE
            }],
            1,
        ),
        SearchExactManaValueToHand(AmountValue::PaidDiscardManaValue),
    ]);
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Opt", "Bear Cub"])
        .rules("Opt", &SEARCH)
        .top(&["Grizzly Bears", "Shock"])
        .start(&mut audit);
    t.resolve("Opt");
    let object = t.game().object_ref(t.id("Bear Cub"));
    t.act(Action::ChooseAdditionalCost { object });
    t.act(Action::PayResolutionMana { payment: [0; 6] });
    assert!(t.game().observe(P1).search_choice.is_none());
    t.pick(|a| matches!(a, Action::ChooseSearch { .. }));
    t.act(Action::FinishSearch);
}

#[test]
fn conditional_exile_search_reconstructs_the_inspected_library() {
    const SEARCH: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::ENCHANTMENT)),
            &[ExileTargetAndSearchControllerIfExiledSubtype("God")],
        ),
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    let god = "Heliod, Sun-Crowned";
    let mut t = Deal::new(&["Opt", god])
        .rules("Opt", &SEARCH)
        .top(&[god, "Mountain"])
        .start(&mut audit);
    t.resolve(god);
    t.cast("Opt", Some(t.target(god)));
    t.pass();
    assert!(t.game().observe(P1).effect_choice.is_none());
    t.pick(|a| matches!(a, Action::SelectResolutionExile { .. }));
    t.act(Action::FinishSearch);
}
