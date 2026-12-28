//! Mandatory opposing object selections and public discard restrictions.
use super::*;

const UNFILTERED: SacrificeFilter = SacrificeFilter {
    artifact_enchantment_or_token: false,
    keywords: Keywords::NONE,
    source_only: false,
    kinds: 0,
    nonland: false,
    other: false,
    tokens: None,
    subtype: None,
};

const WATCHER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            exile_self: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::KeepGraveyardCardsThenExileOthers,
            players: PlayerSet::Opponent,
            filter: UNFILTERED,
            amount: 2,
            optional_skip: None,
        }],
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

const RICHES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ChooseCreatureForOpponentToControl,
            players: PlayerSet::Opponent,
            filter: UNFILTERED,
            amount: 1,
            optional_skip: None,
        }],
    ),
    ..CardRules::EMPTY
};

const LAY_BARE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        &[Instruction::RevealTargetHandDiscardNonlegendaryNonland],
    ),
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn object_choice(game: &Game, card: CardId) -> Action {
    Action::ChooseEffectObject {
        object: game.object_ref(card),
    }
}

fn checked(game: &mut Game, action: Action) {
    let checkpoint = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|row| row == &action)
        .unwrap();
    let mut peer = game.clone();
    peer.apply_index(game.actor().unwrap(), game.revision(), index)
        .unwrap();
    act(game, action);
    assert_eq!(game.snapshot(), peer.snapshot());
    peer.restore(&checkpoint).unwrap();
    assert_eq!(peer.snapshot(), checkpoint);
}

fn activate_watcher(game: &mut Game, source: CardId) {
    choose(game, |action| match *action {
        Action::Activate {
            card, ability: 0, ..
        }
        | Action::AnnounceActivate {
            card, ability: 0, ..
        } => card == source,
        _ => false,
    });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    pass_pair(game);
}

#[test]
fn choose_two_cards_to_keep_before_exiling_the_rest() {
    let watcher = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(watcher, &WATCHER)]);
    let controller = Player::P0;
    let chooser = controller.other();
    let mut game = scenario(controller);
    let source = spawn(&mut game, controller, watcher, Zone::Battlefield);
    let own = put(&mut game, controller, "Forest", Zone::Graveyard);
    let first = put(&mut game, chooser, "Swamp", Zone::Graveyard);
    let second = put(&mut game, chooser, "Island", Zone::Graveyard);
    let mut only_two = game.clone();
    activate_watcher(&mut only_two, source);
    assert!(only_two.observe(chooser).effect_choice.is_none());
    assert_eq!(only_two.object_view(first).zone, Zone::Graveyard);
    assert_eq!(only_two.object_view(second).zone, Zone::Graveyard);

    let third = put(&mut game, chooser, "Mountain", Zone::Graveyard);
    let fourth = put(&mut game, chooser, "Plains", Zone::Graveyard);
    put(
        &mut game,
        controller,
        "Ketramose, the New Dawn",
        Zone::Battlefield,
    );
    activate_watcher(&mut game, source);
    // The first trigger observes exiling the Watcher as the activation cost.
    assert_eq!(
        game.state.players[controller.index()].cards_drawn_this_turn,
        1
    );
    pass_pair(&mut game);
    let public = game.observe(controller).effect_choice.unwrap();
    assert_eq!(public.required[chooser.index()], 2);
    assert_eq!(game.actor(), Some(chooser));
    assert!(public.candidates.contains(&game.object_ref(third)));
    let foreign = object_choice(&game, own);
    reject(&mut game, foreign);
    let first_choice = object_choice(&game, first);
    checked(&mut game, first_choice.clone());
    reject(&mut game, first_choice);
    for card in [first, second, third, fourth] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
    let last_choice = object_choice(&game, fourth);
    checked(&mut game, last_choice);
    for card in [first, fourth, own] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
    for card in [second, third] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
    }
    assert_eq!(game.state.stack.len(), 1);
    pass_pair(&mut game);
    assert_eq!(
        game.state.players[controller.index()].cards_drawn_this_turn,
        2
    );
}

#[test]
fn opponent_must_choose_their_own_creature_without_targeting() {
    let spell = search_spell();
    let _rules = fixture_rules::activate(&[(spell, &RICHES)]);
    let controller = Player::P1;
    let opponent = controller.other();
    let mut game = scenario(controller);
    let unrelated = put(&mut game, controller, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
    let mut empty = game.clone();
    begin(&mut empty, controller, spell);
    assert!(empty.observe(opponent).effect_choice.is_none());

    let hexproof = put(&mut game, opponent, "Slippery Bogle", Zone::Battlefield);
    let alternative = put(&mut game, controller, "Hill Giant", Zone::Battlefield);
    game.record_fixed_control_batch([(game.object_ref(alternative), opponent)]);
    begin(&mut game, controller, spell);
    assert_eq!(game.actor(), Some(opponent));
    let public = game.observe(controller).effect_choice.unwrap();
    assert_eq!(public.required[opponent.index()], 1);
    assert!(public.candidates.contains(&game.object_ref(hexproof)));
    assert!(public.candidates.contains(&game.object_ref(alternative)));
    for card in [unrelated, land] {
        let action = object_choice(&game, card);
        reject(&mut game, action);
    }
    reject(&mut game, Action::FinishEffectChoice);
    let action = object_choice(&game, hexproof);
    checked(&mut game, action);
    assert_eq!(game.object_view(hexproof).controller, controller);
    assert_eq!(game.object_view(alternative).controller, opponent);
}

#[test]
fn revealed_discard_excludes_both_land_and_legendary_cards() {
    let spell = search_spell();
    let _rules = fixture_rules::activate(&[(spell, &LAY_BARE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let legendary = put(&mut game, opponent, "Nicol Bolas, God-Pharaoh", Zone::Hand);
    let land = put(&mut game, opponent, "Forest", Zone::Hand);
    let mut no_match = game.clone();
    let test_source = spawn(&mut no_match, player, spell, Zone::Hand);
    cast(&mut no_match, test_source, Some(Target::Player(opponent)));
    pass_pair(&mut no_match);
    let revealed = no_match.observe(player);
    assert!(revealed.hand_choice.is_none());
    assert!(
        revealed
            .known_hand
            .contains(&no_match.object_ref(legendary))
    );
    assert!(revealed.known_hand.contains(&no_match.object_ref(land)));

    let valid = put(&mut game, opponent, "Grizzly Bears", Zone::Hand);
    let source = spawn(&mut game, player, spell, Zone::Hand);
    cast(&mut game, source, Some(Target::Player(opponent)));
    pass_pair(&mut game);
    let view = game.observe(player);
    assert!(view.known_hand.contains(&game.object_ref(legendary)));
    assert!(view.known_hand.contains(&game.object_ref(land)));
    assert!(view.known_hand.contains(&game.object_ref(valid)));
    for card in [legendary, land] {
        let object = Some(game.object_ref(card));
        reject(&mut game, Action::ChooseHandCard { object });
    }
    let object = Some(game.object_ref(valid));
    checked(&mut game, Action::ChooseHandCard { object });
    assert_eq!(game.object_view(valid).zone, Zone::Graveyard);
}
