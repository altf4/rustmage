use super::*;
use HandChoiceKind as H;
use Instruction::*;
use std::num::NonZeroU32;

// Exercise each public hand-choice form, including the decisions that pass
// control to the other player after a private subset has been revealed.
macro_rules! hand_cases {
    ($($kind:ident($($field:tt),*) => [$($instruction:expr),+ $(,)?]),+ $(,)?) => {
        fn label(form: H) -> &'static str {
            match form {
                $(H::$kind { $($field: _,)* } => stringify!($kind),)+
                H::ChooseForManaValueGuess { .. } => "ChooseForManaValueGuess",
                H::DeployFaceDownArtifacts => "DeployFaceDownArtifacts",
                H::DiscardRevealed => "DiscardRevealed",
                H::DiscardRevealedManaValuePartition { .. } => "DiscardRevealedManaValuePartition",
                H::ExileRevealedForControlledCast => "ExileRevealedForControlledCast",
                H::ExileRevealedNonlandCast => "ExileRevealedNonlandCast",
                H::ExileRevealedManaValueAtLeast(_) => "ExileRevealedManaValueAtLeast",
                H::ExileRevealedKindsOfColors { .. } => "ExileRevealedKindsOfColors",
                H::Behold => "Behold",
                H::DeployLands => "DeployLands",
            }
        }

        pub(super) fn exercise(audit: &mut Audit) {
            $({
                const SOURCE: CardRules = CardRules {
                    activated: &[ActivatedAbility {
                        targets: TargetPlan::Single(TargetSpec::one(
                            TargetRule::OPPONENT,
                        )),
                        ..ability(&[$($instruction,)+])
                    }],
                    triggers: &[TriggeredAbility {
                        condition: TriggerCondition::Reflexive,
                        targets: TargetPlan::NONE,
                        program: &[Instruction::gain_life(1)],
                    }],
                    ..opener(2, 2)
                };
                single(audit, &SOURCE, stringify!($kind));
            })+
            revealed_pair(audit);
            revealed_mana_value_partition(audit);
            revealed_minimum_mana_value(audit);
            gift(audit);
            behold(audit);
            exercise_land_deployment(audit);
        }
    }
}
hand_cases! {
    LookOnly() => [LookTargetHand],
    LookDiscardDraw() => [LookTargetHandMayDiscardThenDraw],
    LookDiscardNonland() => [LookTargetHandMayDiscardNonland],
    LookDiscard() => [LookTargetHandDiscard],
    DiscardRevealedNonlandOrMoveExile() => [RevealTargetHandDiscardOrMoveExileToGraveyard],
    LookMayExileUntilSourceLeaves() => [LookTargetHandMayExileUntilSourceLeaves],
    ExileOwnWithCountdown(kinds, counter, amount, generic_reduction) => [
        MayExileHandCardWithCountdown {
            kinds: 1,
            counter: CounterKind::PlusOne,
            amount: 2,
            generic_reduction: 1,
        },
    ],
    RevealOptional(subtype) => [MayRevealHandSubtype { subtype: "Bear", skip: 0 }],
    RevealSubtypeReflexive(subtype, ability) => [
        RevealHandSubtypeThenReflexive { subtype: "Bear", ability: 0 },
    ],
    DeployCreatures() => [DeployHandCreaturesEach],
    DeployPermanents() => [DeployHandPermanents],
    RevealSubset() => [RevealTargetHandSubsetDiscard(AmountValue::Fixed(2))],
    RevealSubsetForControlledCast() => [RevealHandForControlledCast(AmountValue::Fixed(2))],
    DiscardRevealedKinds(kinds) => [RevealTargetHandChoose { kinds: 1, exile: false }],
    DiscardRevealedNonlegendaryNonland() => [RevealTargetHandDiscardNonlegendaryNonland],
    MayDiscardRevealedNonland() => [RevealTargetHandMayDiscardNonland { skip_if_chosen: 0 }],
    MayDiscardRevealedKinds(kinds) => [RevealTargetHandMayDiscard { kinds: 1, skip_if_chosen: 0 }],
    ExileRevealedKinds(kinds) => [RevealTargetHandChoose { kinds: 1, exile: true }],
    ExileRevealedKindsUntilSourceLeaves(kinds) => [
        RevealOpponentHandExileUntilSourceLeaves { kinds: 1 },
    ],
    ExileRevealedExceptKindsUntilSourceLeaves(excluded) => [
        RevealTargetHandExileExceptKindsUntilSourceLeaves { excluded: 2 },
    ],
    ExileHandThenGraveyard(kinds, zone) => [
        Instruction::mill(PlayerSet::Opponent, 1),
        ExileFromRevealedHandAndGraveyard { kinds: 1 | 2 },
    ],
    ExileRevealedNonland() => [RevealTargetHandExileNonland],
    ExileNonlandFromHandOrGraveyard() => [ExileNonlandFromRevealedHandOrGraveyard],
    ExileRevealedNonlandOrAnyGraveyardCard() => [ExileRevealedNonlandOrAnyGraveyardCard],
    ExileRevealedNonlandRemember() => [RevealTargetHandExileNonlandRemember],
    MayExileNonlandThenExileOwnUnlessColor(0) => [
        RevealTargetHandMayExileNonlandThenExileOwnUnlessColor(ChoiceColor::Black),
    ],
    LookMayExileNonlandWithPlaySurcharge(0) => [
        LookTargetHandMayExileNonlandWithPlaySurcharge(NonZeroU32::MIN),
    ],
    LookMayExileNonlandThenVictimDraw() => [LookTargetHandMayExileNonlandThenVictimDraw],
    ExileRevealedNonlandReward(maximum, token) => [
        RevealTargetHandExileNonlandReward { maximum: 4, token: Card::DrakeToken },
    ],
    ExileRevealedOrCreature() => [RevealTargetHandExileUntilSourceLeaves],
    ExileRevealedLinked() => [RevealTargetHandExileLinked],
    ExileRevealedLinkedForReturn() => [RevealTargetHandExileLinkedForReturn],
    ExileRevealedLinkedOptional() => [RevealTargetHandMayExileLinked],
    DiscardNonlandReflexive(ability) => [MayDiscardNonlandReflexive(0)],
    DiscardAnyReflexive(ability) => [MayDiscardAnyReflexive(0)],
    BeholdOptional(subtype) => [MayBehold { subtype: "Bear", skip: 0 }],
}

fn respond(t: &mut Trial, expected: &str) {
    let actor = t.game().actor().unwrap();
    assert_eq!(t.kind(), K::HandCardChoice, "{expected}");
    let view = t.game().observe(actor).hand_choice.unwrap();
    assert_eq!(label(view.kind), expected);
    t.first(K::HandCardChoice);
}

fn single(audit: &mut Audit, rules: &'static CardRules, expected: &str) {
    let mut t = Deal::new(&["Hill Giant", "Grizzly Bears", "Shock"])
        .other(&["Bear Cub", "Divination", "Shock"])
        .rules("Hill Giant", rules)
        .start(audit);
    t.activate("Hill Giant", 0);
    t.pass();
    if expected == "MayExileNonlandThenExileOwnUnlessColor" {
        assert_eq!(
            label(t.game().observe(P0).hand_choice.unwrap().kind),
            expected
        );
        t.pick(|action| matches!(action, Action::ChooseHandCard { object: Some(_) }));
        assert!(t.game().observe(P1).effect_choice.is_none());
        assert_eq!(t.kind(), K::EffectChoice);
        t.pick(|action| matches!(action, Action::SelectResolutionExile { .. }));
        return;
    }
    respond(&mut t, expected);
    match expected {
        "RevealSubset" | "RevealSubsetForControlledCast" => {
            respond(&mut t, expected);
            respond(
                &mut t,
                if expected == "RevealSubset" {
                    "DiscardRevealed"
                } else {
                    "ExileRevealedForControlledCast"
                },
            );
        }
        "ExileHandThenGraveyard" | "DeployCreatures" => respond(&mut t, expected),
        _ => {}
    }
}

fn revealed_pair(audit: &mut Audit) {
    const SOURCE: CardRules = CardRules {
        activated: &[ActivatedAbility {
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
            ..ability(&[RevealTargetHandDiscardMatching {
                count: 2,
                subtypes: &[],
            }])
        }],
        ..opener(2, 2)
    };
    let mut t = Deal::new(&["Hill Giant"])
        .other(&["Bear Cub", "Shock", "Divination"])
        .rules("Hill Giant", &SOURCE)
        .start(audit);
    t.activate("Hill Giant", 0);
    t.pass();
    respond(&mut t, "DiscardRevealed");
    let view = t.game().observe(P0).hand_choice.unwrap();
    assert_eq!(view.required, 2);
    assert_eq!(view.selected.len(), 1);
    respond(&mut t, "DiscardRevealed");
    assert!(t.game().observe(P0).hand_choice.is_none());
}

fn revealed_minimum_mana_value(audit: &mut Audit) {
    const SOURCE: CardRules = CardRules {
        activated: &[ActivatedAbility {
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
            ..ability(&[RevealTargetHandExileManaValueAtLeast(3)])
        }],
        ..opener(2, 2)
    };
    single(audit, &SOURCE, "ExileRevealedManaValueAtLeast");
}
fn revealed_mana_value_partition(audit: &mut Audit) {
    const SOURCE: CardRules = CardRules {
        activated: &[ActivatedAbility {
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
            ..ability(&[RevealTargetHandDiscardManaValuePartition(3)])
        }],
        ..opener(2, 2)
    };
    let mut t = Deal::new(&["Hill Giant"])
        .other(&["Bear Cub", "Solemn Simulacrum", "Forest"])
        .rules("Hill Giant", &SOURCE)
        .start(audit);
    t.activate("Hill Giant", 0);
    t.pass();
    respond(&mut t, "DiscardRevealedManaValuePartition");
    let middle = t.game().observe(P0).hand_choice.unwrap();
    assert!(matches!(
        middle.kind,
        H::DiscardRevealedManaValuePartition {
            choosing_high: true,
            ..
        }
    ));
    assert_eq!(middle.selected.len(), 1);
    respond(&mut t, "DiscardRevealedManaValuePartition");
    assert!(t.game().observe(P0).hand_choice.is_none());
}

fn gift(audit: &mut Audit) {
    let mut t = Deal::new(&["Cruelclaw's Heist"])
        .other(&["Bear Cub", "Shock"])
        .start(audit);
    t.announce("Cruelclaw's Heist");
    t.act(Action::ChooseGift {
        beneficiary: Some(P1),
    });
    t.act(Action::ChooseTarget {
        target: Target::Player(P1),
    });
    t.finish_payment();
    t.pass();
    respond(&mut t, "ExileRevealedNonlandCast");
}

fn behold(audit: &mut Audit) {
    let mut t = Deal::new(&["Elven Passage", "Llanowar Elves"]).start(audit);
    t.land("Elven Passage");
    t.activate("Elven Passage", 0);
    t.pass();
    t.pick(|a| matches!(a, Action::ChooseSearch { .. }));
    if t.game().legal_actions().contains(&Action::FinishSearch) {
        t.act(Action::FinishSearch);
    }
    respond(&mut t, "Behold");
}

pub(super) fn exercise_land_deployment(audit: &mut Audit) {
    const SOURCE: CardRules = CardRules {
        activated: &[ability(&[DeployHandLandsEach])],
        ..opener(2, 2)
    };
    let mut t = Deal::new(&["Hill Giant", "Mountain", "Shock"])
        .other(&["Plains", "Bear Cub"])
        .rules("Hill Giant", &SOURCE)
        .start(audit);
    t.activate("Hill Giant", 0);
    t.pass();

    let mountain = t.id("Mountain");
    let plains = t.id("Plains");
    let shock = t.id("Shock");
    let choose = |game: &Game, card| Action::ChooseHandCard {
        object: Some(game.object_ref(card)),
    };
    let active = t.game().observe(P0);
    assert_eq!(active.hand_choice.unwrap().kind, H::DeployLands);
    assert!(t.game().observe(P1).hand_choice.is_none());
    assert!(!t.game().legal_actions().contains(&choose(t.game(), plains)));
    assert!(!t.game().legal_actions().contains(&choose(t.game(), shock)));

    t.act(choose(t.game(), mountain));
    assert!(
        !t.game()
            .legal_actions()
            .contains(&choose(t.game(), mountain))
    );
    assert_eq!(
        t.game()
            .observe(P1)
            .hand_deployment
            .unwrap()
            .selected_counts,
        [None; 2]
    );
    t.act(Action::ChooseHandCard { object: None });
    assert_eq!(t.game().actor(), Some(P1));
    assert!(t.game().observe(P0).hand_choice.is_none());
    assert_eq!(
        t.game()
            .observe(P1)
            .hand_deployment
            .unwrap()
            .selected_counts,
        [Some(1), None]
    );
    assert_eq!(t.game().object_view(mountain).zone, Zone::Hand);
    assert!(
        !t.game()
            .observe(P1)
            .known_hand
            .contains(&t.game().object_ref(mountain))
    );

    t.act(choose(t.game(), plains));
    assert_eq!(t.game().object_view(plains).zone, Zone::Hand);
    t.act(Action::ChooseHandCard { object: None });
    assert_eq!(t.game().object_view(mountain).zone, Zone::Battlefield);
    assert_eq!(t.game().object_view(plains).zone, Zone::Battlefield);
    assert_eq!(t.game().object_view(mountain).controller, P0);
    assert_eq!(t.game().object_view(plains).controller, P1);
}
