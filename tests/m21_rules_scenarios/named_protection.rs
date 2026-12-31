//! A public entry name protects the current controller from matching sources.

use crate::support::*;
use rustmage::CardName;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const HALO: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayerProtectionFromChosenName],
    }],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CardName),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const HAND_NAME_BAN: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentCannotCastChosenName],
    }],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NonlandNameFromRevealedOpponentHand),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn an_entry_reveals_both_copies_and_its_name_ban_follows_control() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &HAND_NAME_BAN)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Hand);
    let own = put(&mut game, player, "Shock", Zone::Hand);
    let first = put(&mut game, opponent, "Shock", Zone::Hand);
    let second = put(&mut game, opponent, "Shock", Zone::Hand);
    let land = put(&mut game, opponent, "Island", Zone::Hand);
    let split = put(&mut game, opponent, "Fire // Ice", Zone::Hand);
    let unseen = put(&mut game, opponent, "Murder", Zone::Library);
    assert!(
        !game
            .observe(player)
            .known_hand
            .contains(&game.object_ref(first))
    );
    cast(&mut game, source, None);
    pass_pair(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Stack);
    assert_eq!(game.state.pending, Pending::EntryValue { player });

    for viewer in [player, opponent] {
        let view = game.observe(viewer);
        let known = [first, second, land, split].map(|id| game.object_ref(id));
        assert!(known.iter().all(|card| view.known_hand.contains(card)));
        assert!(!view.known_hand.contains(&game.object_ref(unseen)));
        assert!(
            view.entry_value
                .unwrap()
                .opponent_hand
                .unwrap()
                .iter()
                .all(|card| known.contains(&card.reference))
        );
    }
    let offered = game
        .legal_actions()
        .into_iter()
        .filter(|action| matches!(action, Action::ChooseEntryValue { .. }))
        .collect::<Vec<_>>();
    assert_eq!(
        offered,
        [
            name_choice("Shock"),
            name_choice("Fire"),
            name_choice("Ice")
        ]
    );
    reject(&mut game, name_choice("Island"));
    reject(&mut game, name_choice("Murder"));

    let mut split_name = game.clone();
    act(&mut split_name, name_choice("Fire"));
    act(&mut split_name, Action::Pass);
    reject(
        &mut split_name,
        Action::AnnounceSplit {
            card: split,
            half: SplitHalf::Left,
            method: CastMethod::Normal,
            flash_surcharge: false,
        },
    );
    assert!(split_name.legal_actions().contains(&Action::AnnounceSplit {
        card: split,
        half: SplitHalf::Right,
        method: CastMethod::Normal,
        flash_surcharge: false,
    }));

    act(&mut game, name_choice("Shock"));
    let source = game.object_ref(source);
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card: own })
    );
    act(&mut game, Action::Pass);
    reject(&mut game, Action::AnnounceCast { card: first });
    reject(&mut game, Action::AnnounceCast { card: second });
    game.record_control(source, opponent, None);
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card: first })
    );
    game.state.priority = player;
    reject(&mut game, Action::AnnounceCast { card: own });
    game.move_object(source.card, Zone::Graveyard);
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card: own })
    );
}

#[test]
fn the_opposing_hand_is_revealed_only_if_its_entry_replacement_applies() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &HAND_NAME_BAN)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let priest = put(&mut game, opponent, "Containment Priest", Zone::Battlefield);
    let entrant = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let hidden = put(&mut game, opponent, "Shock", Zone::Hand);
    let reanimate = put(&mut game, player, "Zombify", Zone::Hand);
    cast(&mut game, reanimate, Some(Target::Card(entrant)));
    pass_pair(&mut game);
    assert!(matches!(
        game.state.pending,
        Pending::EntryReplacement { .. }
    ));
    let object = game.object_ref(entrant);
    let priest = game.object_ref(priest);
    let hand_card = game.object_ref(hidden);
    assert!(!game.observe(player).known_hand.contains(&hand_card));

    let mut exile_first = game.clone();
    act(
        &mut exile_first,
        Action::ChooseEntryReplacement {
            source: priest,
            intrinsic: false,
        },
    );
    settle(&mut exile_first);
    assert_eq!(exile_first.object_view(entrant).zone, Zone::Exile);
    assert!(!exile_first.observe(player).known_hand.contains(&hand_card));

    act(
        &mut game,
        Action::ChooseEntryReplacement {
            source: object,
            intrinsic: true,
        },
    );
    assert_eq!(game.state.pending, Pending::EntryValue { player });
    assert!(game.observe(player).known_hand.contains(&hand_card));
    act(&mut game, name_choice("Shock"));
    settle(&mut game);
    assert_eq!(game.object_view(entrant).zone, Zone::Exile);
    assert!(game.observe(player).known_hand.contains(&hand_card));
    assert_eq!(game.entry_value(game.object_ref(entrant)), None);
}

#[test]
fn an_all_land_reveal_is_public_and_skips_the_name_decision() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &HAND_NAME_BAN)]);
    let player = Player::P0;
    for hand_has_land in [false, true] {
        let mut game = scenario(player);
        let land = hand_has_land.then(|| put(&mut game, player.other(), "Island", Zone::Hand));
        let source = put(&mut game, player, "Hill Giant", Zone::Hand);
        cast(&mut game, source, None);
        settle(&mut game);
        assert_eq!(game.object_view(source).zone, Zone::Battlefield);
        assert_eq!(game.entry_value(game.object_ref(source)), None);
        if let Some(land) = land {
            assert!(
                game.observe(player)
                    .known_hand
                    .contains(&game.object_ref(land))
            );
        }
    }
}
const PLAYER_AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::PLAYER)),
    extras: &CardExtras {
        enchant_player: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const TARGETED_HIT: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    targets: one(TargetRule::PLAYER),
    program: &[Instruction::damage(2)],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};
const UNTARGETED_HIT: ActivatedAbility = ActivatedAbility {
    targets: TargetPlan::NONE,
    program: &[Instruction::damage_players(PlayerSet::Opponent, 2)],
    ..TARGETED_HIT
};
const DEALER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[TARGETED_HIT, UNTARGETED_HIT],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn name_choice(name: &str) -> Action {
    Action::ChooseEntryValue {
        value: EntryChoiceValue::CardName(CardName::from_name(name).unwrap()),
    }
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn enter_halo(game: &mut Game, controller: Player, name: &str) -> CardId {
    let card = put(game, controller, "Pithing Needle", Zone::Hand);
    cast(game, card, None);
    pass_pair(game);
    act(game, name_choice(name));
    settle(game);
    card
}

#[test]
fn choosing_a_name_changes_pending_and_future_targets_and_is_public_owned_state() {
    let _rules = fixture_rules::activate(&[(named("Pithing Needle"), &HALO)]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut game = scenario(player);
        let shock = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, shock, Some(Target::Player(player)));
        let provider = put(&mut game, player, "Pithing Needle", Zone::Hand);
        cast(&mut game, provider, None);
        pass_pair(&mut game);

        let checkpoint = game.snapshot();
        let selection = name_choice("Shock");
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == selection)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, selection);
        settle(&mut game);
        settle(&mut indexed);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.state.players[player.index()].life, 20);
        assert_eq!(
            game.object_view(provider).entry_choice,
            Some(EntryChoiceValue::CardName(
                CardName::from_name("Shock").unwrap()
            ))
        );
        for viewer in [player, other] {
            assert_eq!(
                game.observe(viewer).players[player.index()].protection_from_card_names,
                [CardName::from_name("Shock").unwrap()]
            );
        }

        indexed.restore(&checkpoint).unwrap();
        act(&mut indexed, name_choice("Opt"));
        settle(&mut indexed);
        assert_eq!(indexed.state.players[player.index()].life, 18);

        for controller in [player, other] {
            let mut attempt = game.clone();
            if controller != player {
                act(&mut attempt, Action::Pass);
            }
            let spell = put(&mut attempt, controller, "Shock", Zone::Hand);
            act(&mut attempt, Action::AnnounceCast { card: spell });
            reject(
                &mut attempt,
                Action::ChooseTarget {
                    target: Target::Player(player),
                },
            );
            act(
                &mut attempt,
                Action::ChooseTarget {
                    target: Target::Player(other),
                },
            );
            pay(&mut attempt);
            settle(&mut attempt);
            assert_eq!(attempt.state.players[other.index()].life, 18);
        }

        game.change_controller(game.object_ref(provider), other);
        let view = game.observe(player);
        assert!(
            view.players[player.index()]
                .protection_from_card_names
                .is_empty()
        );
        assert_eq!(
            view.players[other.index()].protection_from_card_names,
            [CardName::from_name("Shock").unwrap()]
        );
        game.phase_out_batch(&[provider]);
        assert!(
            game.observe(player).players[other.index()]
                .protection_from_card_names
                .is_empty()
        );
    }
}

#[test]
fn named_player_aura_falls_off_and_cannot_enter_attached_without_targeting() {
    let _rules = fixture_rules::activate(&[
        (named("Pithing Needle"), &HALO),
        (named("Pacifism"), &PLAYER_AURA),
        (named("Ethereal Armor"), &PLAYER_AURA),
    ]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let named_aura = put(&mut game, player, "Pacifism", Zone::Hand);
    let unrelated = put(&mut game, player, "Ethereal Armor", Zone::Hand);
    for aura in [named_aura, unrelated] {
        cast(&mut game, aura, Some(Target::Player(player)));
        settle(&mut game);
        assert_eq!(game.object_view(aura).attached_to_player, Some(player));
    }
    enter_halo(&mut game, player, "Pacifism");
    assert_eq!(game.object_view(named_aura).zone, Zone::Graveyard);
    assert_eq!(game.object_view(unrelated).attached_to_player, Some(player));

    let movement = game.entry_move(named_aura, Zone::Battlefield, false);
    game.stage_entries(vec![movement], None);
    assert!(game.advance_entries());
    reject(&mut game, Action::ChooseAuraPlayerAttachment { player });
    act(
        &mut game,
        Action::ChooseAuraPlayerAttachment { player: other },
    );
    assert_eq!(game.object_view(named_aura).attached_to_player, Some(other));
}

fn activate_dealer(game: &mut Game, source: CardId, ability: u16, target: Option<Player>) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(player) = target {
        act(
            game,
            Action::ChooseTarget {
                target: Target::Player(player),
            },
        );
    }
    pay(game);
}

#[test]
fn ability_targets_and_damage_use_the_source_name_when_it_last_existed() {
    let _rules = fixture_rules::activate(&[
        (named("Pithing Needle"), &HALO),
        (named("Grizzly Bears"), &DEALER),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut root = scenario(player);
    enter_halo(&mut root, player, "Bear Cub");
    act(&mut root, Action::Pass);
    let source = put(&mut root, opponent, "Grizzly Bears", Zone::Battlefield);
    let exact = root.object_ref(source);
    let renamed = CopyRecipe::new(named("Bear Cub"));
    for ability in [0, 1] {
        let mut changed = root.clone();
        activate_dealer(
            &mut changed,
            source,
            ability,
            (ability == 0).then_some(player),
        );
        changed.apply_temporary_copy(exact, renamed, CopyDeadline::EndOfTurn);
        assert_eq!(changed.object_view(source).name(), "Bear Cub");
        changed.move_object(source, Zone::Graveyard);
        assert_ne!(changed.object_ref(source), exact);
        let departed = changed.snapshot();
        settle(&mut changed);
        assert_eq!(changed.state.players[player.index()].life, 20);
        let resolved = changed.snapshot();
        changed.restore(&departed).unwrap();
        settle(&mut changed);
        assert_eq!(changed.snapshot(), resolved);

        let mut unchanged = root.clone();
        activate_dealer(
            &mut unchanged,
            source,
            ability,
            (ability == 0).then_some(player),
        );
        unchanged.move_object(source, Zone::Graveyard);
        settle(&mut unchanged);
        assert_eq!(unchanged.state.players[player.index()].life, 18);
    }
}

#[test]
fn named_creatures_can_attack_and_only_the_matching_combat_damage_is_prevented() {
    let _rules = fixture_rules::activate(&[(named("Pithing Needle"), &HALO)]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    enter_halo(&mut game, player, "Bear Cub");
    let matching = put(&mut game, other, "Bear Cub", Zone::Battlefield);
    let distinct = put(&mut game, other, "Grizzly Bears", Zone::Battlefield);
    game.state.active = other;
    game.state.priority = other;
    game.begin_step(Step::BeginCombat);
    pass_pair(&mut game);
    for card in [matching, distinct] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    assert_eq!(game.state.players[player.index()].life, 18);

    let source = game.damage_source(matching);
    game.apply_damage_batch(&[DamageEvent {
        source,
        target: Target::Player(player),
        amount: 3,
        combat: false,
        preventable: false,
    }]);
    game.advance_replacements(true);
    assert_eq!(game.state.players[player.index()].life, 15);
}
