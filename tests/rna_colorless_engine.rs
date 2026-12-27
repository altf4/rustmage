use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const ALL_CONTROLLED_MULTICOLORED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ControlledMulticoloredCreatureBonus {
            other: false,
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn all_controlled_multicolored_creatures_include_a_qualifying_source() {
    let multicolored = Card::from_name("Rienne, Angel of Rebirth").unwrap();
    let _scope = fixture_rules::activate(&[(multicolored, &ALL_CONTROLLED_MULTICOLORED)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, multicolored, Zone::Battlefield);
    let other = put(&mut game, player, "Dreadhorde Butcher", Zone::Battlefield);
    let opposing = put(
        &mut game,
        player.other(),
        "Dreadhorde Butcher",
        Zone::Battlefield,
    );
    let monocolored = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert_eq!(
        game.stats(source),
        Stats {
            power: 3,
            toughness: 3
        }
    );
    assert_eq!(
        game.stats(other),
        Stats {
            power: 2,
            toughness: 2
        }
    );
    assert_eq!(
        game.stats(opposing),
        Stats {
            power: 1,
            toughness: 1
        }
    );
    assert_eq!(
        game.stats(monocolored),
        Stats {
            power: 2,
            toughness: 2
        }
    );
    game.move_object(source, Zone::Graveyard);
    assert_eq!(
        game.stats(other),
        Stats {
            power: 1,
            toughness: 1
        }
    );
}

const WRATH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DestroyCreaturesRememberControllers,
            Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::RememberedControllerCount,
            ),
        ],
    ),
    ..CardRules::EMPTY
};
const RAMPAGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DestroyKindsRememberControllers(16 | 32),
            Instruction::CreateTokensForRememberedControllers(Card::from_catalogue_id(5254)),
        ],
    ),
    ..CardRules::EMPTY
};
const INDESTRUCTIBLE_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::INDESTRUCTIBLE,
    ..CardRules::EMPTY
};
const INDESTRUCTIBLE_ARTIFACT: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::INDESTRUCTIBLE,
    ..CardRules::EMPTY
};

#[test]
fn destruction_counts_a_token_and_a_stolen_creature_for_their_prior_controller() {
    let wrath = Card::from_name("Depopulate").unwrap();
    let indestructible = Card::from_name("Bear Cub").unwrap();
    let _scope =
        fixture_rules::activate(&[(wrath, &WRATH), (indestructible, &INDESTRUCTIBLE_CREATURE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let token = spawn(
        &mut game,
        player,
        Card::from_catalogue_id(5254),
        Zone::Battlefield,
    );
    let stolen = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let lost = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let survivor = spawn(&mut game, player, indestructible, Zone::Battlefield);
    game.change_controller(game.object_ref(stolen), player);
    game.change_controller(game.object_ref(lost), player.other());
    put(&mut game, player, "Rest in Peace", Zone::Battlefield);
    let life = game.state.players[player.index()].life;
    let spell = spawn(&mut game, player, wrath, Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, life + 2);
    assert_eq!(game.object_view(survivor).zone, Zone::Battlefield);
    assert_eq!(game.object_view(stolen).zone, Zone::Exile);
    assert_eq!(game.object_view(lost).zone, Zone::Exile);
    assert!(!game.on_battlefield(token));
}

#[test]
fn kind_destruction_counts_redirected_moves_before_creating_by_controller() {
    let rampage = Card::from_name("Depopulate").unwrap();
    let indestructible = Card::from_name("Candy Trail").unwrap();
    let _scope = fixture_rules::activate(&[
        (rampage, &RAMPAGE),
        (indestructible, &INDESTRUCTIBLE_ARTIFACT),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let doubler = put(&mut game, player, "Doubling Season", Zone::Battlefield);
    let bow = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let replacement = put(
        &mut game,
        player.other(),
        "Rest in Peace",
        Zone::Battlefield,
    );
    let survivor = spawn(&mut game, player.other(), indestructible, Zone::Battlefield);
    let unrelated = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let spell = spawn(&mut game, player, rampage, Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    for card in [doubler, bow, replacement] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
    }
    for card in [survivor, unrelated] {
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    }
    assert_eq!(game.controlled_token_ids(player).count(), 2);
    assert_eq!(game.controlled_token_ids(player.other()).count(), 1);
}

const LIFE_FLOOR: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::DamageLifeFloorThisTurn],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_damage_life_floor_keeps_full_damage_and_lifelink_and_expires_at_cleanup() {
    let angel = Card::from_name("Angel of Vitality").unwrap();
    let _scope = fixture_rules::activate(&[(angel, &LIFE_FLOOR)]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut game = scenario(player);
        let source = spawn(&mut game, player, angel, Zone::Hand);
        cast(&mut game, source, None);
        settle(&mut game);
        let floor = game.observe(other).damage_life_floors[0];
        assert_eq!(floor.player, player);
        assert_eq!(floor.source, game.object_ref(source));
        game.move_object(source, Zone::Graveyard);
        game.state.players[player.index()].life = 2;
        let attacker = put(&mut game, other, "Healer's Hawk", Zone::Battlefield);
        let blocker = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
        let events = [
            DamageEvent {
                source: game.damage_source(attacker),
                target: Target::Player(player),
                amount: 7,
                combat: true,
                preventable: false,
            },
            DamageEvent {
                source: game.damage_source(blocker),
                target: Target::Player(other),
                amount: 3,
                combat: true,
                preventable: false,
            },
        ];
        let mut expired = game.clone();
        let mut direct_loss = game.clone();
        game.apply_damage_batch(&events);
        assert_eq!(game.state.players[player.index()].life, 1);
        assert_eq!(game.state.players[player.index()].life_lost_this_turn, 4);
        assert_eq!(game.state.players[player.index()].life_gained_this_turn, 3);
        assert_eq!(game.state.players[other.index()].life, 24);
        assert!(
            game.observe(player)
                .player_damage_history
                .iter()
                .any(|row| {
                    row.source == game.object_ref(attacker)
                        && row.recipient == player
                        && row.amount == 7
                })
        );
        direct_loss.lose_life(player, 3);
        assert_eq!(direct_loss.state.players[player.index()].life, -1);
        expired.finish_cleanup();
        assert!(expired.observe(other).damage_life_floors.is_empty());
        expired.apply_damage_batch(&events);
        assert_eq!(expired.state.players[player.index()].life, -2);
    }
}

#[test]
fn a_damage_life_floor_can_be_ordered_with_an_opposing_life_loss_doubler() {
    const DAMAGE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::DamagePlayers(PlayerSet::Controller, 8)],
        ),
        ..CardRules::EMPTY
    };
    let angel = Card::from_name("Angel of Vitality").unwrap();
    let spell = Card::from_name("Opt").unwrap();
    let _scope = fixture_rules::activate(&[(angel, &LIFE_FLOOR), (spell, &DAMAGE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, angel, Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    let doubler = put(
        &mut game,
        opponent,
        "Bloodletter of Aclazotz",
        Zone::Battlefield,
    );
    game.state.active = opponent;
    game.state.players[player.index()].life = 6;
    let spell = spawn(&mut game, player, spell, Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(
        game.observe(opponent)
            .life_loss_replacement_choice
            .is_none()
    );
    let choice = game.observe(player).life_loss_replacement_choice.unwrap();
    let floor = choice
        .effects
        .iter()
        .find(|effect| effect.replacement == LifeLossReplacement::DamageLifeFloor)
        .unwrap();
    assert_eq!(floor.source, game.object_ref(source));
    let doubles_first = Action::ChooseReplacement {
        source: game.object_ref(doubler),
        ability: 0,
    };
    let floor_first = Action::ChooseReplacement {
        source: floor.source,
        ability: floor.ability,
    };
    let snapshot = game.snapshot();
    let mut branch = game.clone();
    act(&mut game, doubles_first.clone());
    let index = branch
        .legal_actions()
        .iter()
        .position(|action| *action == doubles_first)
        .unwrap();
    branch
        .apply_index(player, branch.revision(), index)
        .unwrap();
    assert!(game.snapshot() == branch.snapshot());
    assert_eq!(game.state.players[player.index()].life, 1);
    game.restore(&snapshot).unwrap();
    act(&mut game, floor_first);
    assert_eq!(game.state.players[player.index()].life, -4);
}
