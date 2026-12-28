//! Public naming and exact recoveries with ordinary played continuations.
use super::*;
use rustmage_core::cards::authored::CardExtras;

const DISPOSSESS_ROUTE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: false,
        })),
        &[
            Instruction::ChooseArtifactCardName,
            Instruction::ExileAnyNumberTargetNamedCards,
        ],
    ),
    ..CardRules::EMPTY
};

const LOYALTY_LOOK: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 2,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(0),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::SelectTopLandOrCreatureAtMost(
            AmountValue::SourceCounterQuantity(CounterKind::Loyalty),
        )],
        cycling: false,
        exhaust: false,
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

const CAST_NAME_LOCK: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CardName),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentCannotCastChosenName],
    }],
    ..CardRules::EMPTY
};

const DISCARD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Discard(PlayerSet::Controller, 1)],
    ),
    ..CardRules::EMPTY
};

const RECOVER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ReturnDiscardedThisTurnToHand],
    ),
    ..CardRules::EMPTY
};

fn name(name: &str) -> Action {
    Action::ChooseEntryValue {
        value: EntryChoiceValue::CardName(CardName::from_name(name).unwrap()),
    }
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn checked(game: &mut Game, action: Action) {
    let checkpoint = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|row| *row == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(game.actor().unwrap(), game.revision(), index)
        .unwrap();
    act(game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(indexed.snapshot(), checkpoint);
}

#[test]
fn artifact_name_domain_is_public_and_search_supports_any_number() {
    let spell = search_spell();
    let _rules = fixture_rules::activate(&[(spell, &DISPOSSESS_ROUTE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let named = [
        Zone::Hand,
        Zone::Graveyard,
        Zone::Library,
        Zone::Hand,
        Zone::Library,
        Zone::Graveyard,
    ]
    .map(|zone| put(&mut game, opponent, "Gingerbrute", zone));
    let decoy = put(&mut game, opponent, "Hill Giant", Zone::Hand);
    let source = spawn(&mut game, player, spell, Zone::Hand);
    cast(&mut game, source, Some(Target::Player(opponent)));
    pass_pair(&mut game);
    reject(&mut game, name("Forest"));
    reject(&mut game, name("Treasure Cove"));
    let possible = game.legal_actions();
    assert!(possible.contains(&name("Darksteel Citadel")));
    assert!(possible.contains(&name("Treasure Map")));
    assert!(possible.contains(&name("Mishra's Bauble")));
    assert_eq!(
        possible
            .iter()
            .filter(|a| matches!(a, Action::ChooseEntryValue { .. }))
            .count(),
        3871
    );
    assert!(game.observe(opponent).effect_choice.is_none());
    checked(&mut game, name("Gingerbrute"));
    let rng = game.state.rng;
    for card in named {
        let action = Action::SelectResolutionExile {
            object: game.object_ref(card),
        };
        act(&mut game, action);
    }
    let bad = Action::SelectResolutionExile {
        object: game.object_ref(decoy),
    };
    reject(&mut game, bad);
    checked(&mut game, Action::FinishSearch);
    assert!(
        named
            .iter()
            .all(|&card| game.object_view(card).zone == Zone::Exile)
    );
    assert_eq!(game.object_view(decoy).zone, Zone::Hand);
    assert_ne!(game.state.rng, rng);
}

#[test]
fn ineligible_top_card_is_still_seen_privately() {
    let walker = Card::from_name("Nicol Bolas, God-Pharaoh").unwrap();
    let _rules = fixture_rules::activate(&[(walker, &LOYALTY_LOOK)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, walker, Zone::Hand);
    let top = put(&mut game, player, "Hill Giant", Zone::Library);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 2);
    choose(&mut game, |action| match *action {
        Action::Activate {
            card, ability: 0, ..
        }
        | Action::AnnounceActivate {
            card, ability: 0, ..
        } => card == source,
        _ => false,
    });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    pass_pair(&mut game);
    let view = game.observe(player).library_selection.unwrap();
    assert_eq!(
        view.remaining
            .iter()
            .map(|object| object.reference.card)
            .collect::<Vec<_>>(),
        [top]
    );
    assert!(view.candidates.is_empty());
    assert!(game.observe(player.other()).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: top });
    checked(&mut game, Action::FinishLibrarySelection);
    assert_eq!(game.object_view(top).zone, Zone::Library);
    assert!(game.observe(player).known_library_top[player.index()].is_some());
    assert!(game.observe(player.other()).known_library_top[player.index()].is_none());
}

#[test]
fn opponent_spells_with_the_selected_entry_name_are_illegal() {
    let lock = Card::from_name("Runed Halo").unwrap();
    let _rules = fixture_rules::activate(&[(lock, &CAST_NAME_LOCK)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, lock, Zone::Hand);
    let denied = put(&mut game, opponent, "Opt", Zone::Hand);
    let allowed = put(&mut game, opponent, "Consider", Zone::Hand);
    let own = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    assert!(game.legal_actions().contains(&name("Forest")));
    checked(&mut game, name("Opt"));
    let mut self_cast = game.clone();
    cast(&mut self_cast, own, None);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(opponent));
    reject(&mut game, Action::AnnounceCast { card: denied });
    cast(&mut game, allowed, None);
}

#[test]
fn discard_recovery_includes_declined_madness_and_excludes_an_earlier_graveyard_card() {
    let discard = Card::from_name("Divination").unwrap();
    let recover = search_spell();
    let _rules = fixture_rules::activate(&[(discard, &DISCARD), (recover, &RECOVER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let eligible = put(&mut game, player, "Fiery Temper", Zone::Hand);
    let unrelated = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    begin(&mut game, player, discard);
    act(&mut game, Action::Discard { card: eligible });
    assert_eq!(game.object_view(eligible).zone, Zone::Exile);
    pass_pair(&mut game);
    checked(&mut game, Action::FinishResolutionCasts);
    assert_eq!(game.object_view(eligible).zone, Zone::Graveyard);
    begin(&mut game, player, recover);
    assert_eq!(game.object_view(eligible).zone, Zone::Hand);
    assert_eq!(game.object_view(unrelated).zone, Zone::Graveyard);
}
