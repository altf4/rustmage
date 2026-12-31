//! Public naming and exact recoveries with ordinary played continuations.
use super::*;
use rustmage_core::cards::authored::CardExtras;

const DISPOSSESS_ROUTE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::PLAYER)),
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
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::discard(1)]),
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

#[test]
fn private_loyalty_peek_uses_the_sources_last_known_counters() {
    let walker = Card::from_name("Nicol Bolas, God-Pharaoh").unwrap();
    let _rules = fixture_rules::activate(&[(walker, &LOYALTY_LOOK)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, walker, Zone::Hand);
    let top = put(&mut game, player, "Hill Giant", Zone::Library);
    let removal = put(&mut game, player.other(), "Hero's Downfall", Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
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
    game.add_counter(source, CounterKind::Loyalty, 2);
    act(&mut game, Action::Pass);
    cast(&mut game, removal, Some(Target::Card(source)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    pass_pair(&mut game);
    assert_eq!(
        game.observe(player).library_selection.unwrap().candidates,
        [game.object_ref(top)]
    );
    assert!(game.observe(player.other()).library_selection.is_none());
    let mut declined = game.clone();
    checked(&mut declined, Action::FinishLibrarySelection);
    assert_eq!(declined.object_view(top).zone, Zone::Library);
    assert!(declined.observe(player).known_library_top[player.index()].is_some());
    checked(&mut game, Action::SelectLibrary { card: top });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    assert_eq!(game.object_view(top).zone, Zone::Battlefield);
}

#[test]
fn the_name_ban_uses_the_selected_face_and_the_exact_live_provider() {
    let lock = Card::from_name("Runed Halo").unwrap();
    let _rules = fixture_rules::activate(&[(lock, &CAST_NAME_LOCK)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = spawn(&mut game, player.other(), lock, Zone::Battlefield);
    let front = put(&mut game, player, "Consign // Oblivion", Zone::Hand);
    let back = put(&mut game, player, "Consign // Oblivion", Zone::Graveyard);
    let split = |card, half| Action::AnnounceSplit {
        card,
        half,
        method: CastMethod::Normal,
        flash_surcharge: false,
    };
    let left = split(front, SplitHalf::Left);
    let right = split(back, SplitHalf::Right);
    let choose_name = |game: &mut Game, card_name| {
        game.set_entry_value(
            game.object_ref(source),
            EntryChoiceValue::CardName(CardName::from_name(card_name).unwrap()),
        );
    };
    choose_name(&mut game, "Consign");
    reject(&mut game, left.clone());
    assert!(game.legal_actions().contains(&right));
    choose_name(&mut game, "Oblivion");
    assert!(game.legal_actions().contains(&left));
    reject(&mut game, right.clone());
    game.move_object(source, Zone::Graveyard);
    assert!(game.legal_actions().contains(&right));
}

#[test]
fn discarded_and_cycled_cards_use_exact_graveyard_incarnations() {
    let discard = Card::from_name("Divination").unwrap();
    let recover = search_spell();
    let _rules = fixture_rules::activate(&[(discard, &DISCARD), (recover, &RECOVER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let first = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    let stale = put(&mut game, player, "Hill Giant", Zone::Hand);
    let cycled = put(&mut game, player, "Djeru's Renunciation", Zone::Hand);
    let opposing = put(&mut game, player.other(), "Hill Giant", Zone::Hand);
    game.discard_batch(&[opposing], None);
    for card in [first, stale] {
        begin(&mut game, player, discard);
        act(&mut game, Action::Discard { card });
    }
    game.move_object(stale, Zone::Exile);
    game.move_object(stale, Zone::Graveyard);
    choose(
        &mut game,
        |action| matches!(action, Action::AnnounceActivate { card, .. } if *card == cycled),
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(cycled).zone, Zone::Graveyard);
    begin(&mut game, player, recover);
    assert_eq!(game.object_view(first).zone, Zone::Hand);
    assert_eq!(game.object_view(cycled).zone, Zone::Hand);
    assert_eq!(game.object_view(stale).zone, Zone::Graveyard);
    assert_eq!(game.object_view(opposing).zone, Zone::Graveyard);
}

#[test]
fn creature_card_names_use_oracle_faces_and_pick_any_number_without_a_hand_refund() {
    const CREATURE_NAME: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
            &[
                Instruction::ChooseCreatureCardName,
                Instruction::ExileAnyNumberTargetNamedCards,
            ],
        ),
        ..CardRules::EMPTY
    };
    let spell = search_spell();
    let _rules = fixture_rules::activate(&[(spell, &CREATURE_NAME)]);
    let caster = Player::P0;
    let victim = caster.other();
    let mut game = scenario(caster);
    let [hand, graveyard, library] = [Zone::Hand, Zone::Graveyard, Zone::Library]
        .map(|zone| put(&mut game, victim, "Bear Cub", zone));
    let noncreature = put(&mut game, victim, "Opt", Zone::Hand);
    let source = spawn(&mut game, caster, spell, Zone::Hand);
    cast(&mut game, source, Some(Target::Player(victim)));
    pass_pair(&mut game);
    for forbidden in ["Westvale Abbey", "Forest", "Opt"] {
        reject(&mut game, name(forbidden));
    }
    let choices = game.legal_actions();
    assert!(choices.contains(&name("Ormendahl, Profane Prince")));
    assert!(choices.contains(&name("Barktooth Warbeard")));
    let mut absent = game.clone();
    checked(&mut absent, name("Barktooth Warbeard"));
    if absent.legal_actions().contains(&Action::FinishSearch) {
        act(&mut absent, Action::FinishSearch);
    }
    settle(&mut absent);
    assert_eq!(absent.hand_count(victim), 2);
    checked(&mut game, name("Bear Cub"));
    assert!(game.observe(victim).effect_choice.is_none());
    let noncreature = game.object_ref(noncreature);
    reject(
        &mut game,
        Action::SelectResolutionExile {
            object: noncreature,
        },
    );
    for card in [hand, graveyard] {
        let object = game.object_ref(card);
        act(&mut game, Action::SelectResolutionExile { object });
    }
    checked(&mut game, Action::FinishSearch);
    for id in [hand, graveyard] {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(game.object_view(library).zone, Zone::Library);
    assert_eq!(game.hand_count(victim), 1);
}
