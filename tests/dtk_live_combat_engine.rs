use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const HUNTER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ProtectionFromSubtype("Dragon")],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CanBlockSubtypeAsThoughReach(
                "Dragon",
            )],
        },
    ],
    ..CardRules::EMPTY
};

const ONSLAUGHT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                attacking: true,
                ..CreatureFilter::YOURS
            },
            Keywords::DOUBLE_STRIKE,
        ))],
    }],
    ..CardRules::EMPTY
};

const LONE_CREATURE: StatValue = StatValue::Exactly {
    value: &StatValue::CONTROLLER_CREATURES,
    expected: 1,
};
const WANDERINGS: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::matching(
                    CreatureFilter::YOURS,
                    Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
                )
                .when(LONE_CREATURE),
            ),
            StaticAbilityFragment::CreatureGroupScaling {
                filters: &[CreatureFilter::YOURS],
                value: LONE_CREATURE,
                stats: Stats {
                    power: 2,
                    toughness: 0,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};

fn begin_combat(game: &mut Game) {
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    passes(game);
}

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn finish_damage(game: &mut Game) {
    for _ in 0..12 {
        if game.state.step == Step::EndCombat {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::FinishBlockers)
        });
    }
    panic!("combat damage remained unresolved");
}

#[test]
fn conditional_reach_enables_only_dragon_blocks_and_requires_the_live_ability() {
    let hunter = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(hunter, &HUNTER)]);
    let attacker = Player::P0;
    let defender = attacker.other();
    let mut game = scenario(attacker);
    let dragon = put(&mut game, attacker, "Shivan Dragon", Zone::Battlefield);
    let hawk = put(&mut game, attacker, "Healer's Hawk", Zone::Battlefield);
    let blocker = spawn(&mut game, defender, hunter, Zone::Battlefield);
    let blank = put(&mut game, defender, "Turn to Frog", Zone::Hand);
    let islands = [(); 2].map(|_| put(&mut game, defender, "Island", Zone::Battlefield));
    begin_combat(&mut game);
    for card in [dragon, hawk] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);

    let mut suppressed = game.clone();
    act(&mut suppressed, Action::Pass);
    for card in islands {
        act(&mut suppressed, Action::TapMana { card });
    }
    cast(&mut suppressed, blank, Some(Target::Card(blocker)));
    settle(&mut suppressed);
    passes(&mut suppressed);
    let valid = Action::Block {
        blocker,
        attacker: dragon,
    };
    reject(&mut suppressed, valid.clone());

    passes(&mut game);
    assert!(!game.keywords(blocker).contains(Keywords::REACH));
    reject(
        &mut game,
        Action::Block {
            blocker,
            attacker: hawk,
        },
    );
    act(&mut game, valid);
    finish_damage(&mut game);
    assert_eq!(game.state.players[defender.index()].life, 19);
    assert!(game.on_battlefield(blocker));
    assert_eq!(game.object_view(blocker).damage, 0);
}

#[test]
fn controlled_attacking_creatures_keep_double_strike_against_every_defender_type() {
    let source = Card::from_name("Goblin Oriflamme").unwrap();
    let _rules = fixture_rules::activate(&[(source, &ONSLAUGHT)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let provider = spawn(&mut game, player, source, Zone::Battlefield);
    let attackers = [(); 3].map(|_| put(&mut game, player, "Bear Cub", Zone::Battlefield));
    let idle = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let walker = put(
        &mut game,
        opponent,
        "Mu Yanling, Sky Dancer",
        Zone::Battlefield,
    );
    game.set_counters(walker, Counters::of(CounterKind::Loyalty, 6));
    let battle = put(&mut game, player, "@fixture/siege-front", Zone::Battlefield);
    game.set_counters(battle, Counters::of(CounterKind::Defense, 6));
    let walker = game.object_ref(walker);
    let battle = game.object_ref(battle);
    game.set_battle_protector(battle, opponent);
    begin_combat(&mut game);
    act(&mut game, Action::Attack { card: attackers[0] });
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: attackers[1],
            defender: walker,
        },
    );
    act(
        &mut game,
        Action::AttackBattle {
            card: attackers[2],
            defender: battle,
        },
    );
    act(&mut game, Action::FinishAttackers);
    for card in attackers {
        assert!(game.keywords(card).contains(Keywords::DOUBLE_STRIKE));
    }
    for card in [idle, enemy] {
        assert!(!game.keywords(card).contains(Keywords::DOUBLE_STRIKE));
    }
    let mut departed = game.clone();
    departed.move_object(provider, Zone::Graveyard);
    for (branch, damage) in [(&mut game, 4), (&mut departed, 2)] {
        finish_damage(branch);
        assert_eq!(
            branch.state.players[opponent.index()].life,
            20 - i128::from(damage)
        );
        assert_eq!(
            branch.counter_count(walker.card, CounterKind::Loyalty),
            6 - damage
        );
        assert_eq!(
            branch.counter_count(battle.card, CounterKind::Defense),
            6 - damage
        );
    }
}

#[test]
fn exactly_one_creature_gets_both_the_damage_abilities_and_the_power_bonus() {
    let source = Card::from_name("Glorious Anthem").unwrap();
    let _rules = fixture_rules::activate(&[(source, &WANDERINGS)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let provider = spawn(&mut game, player, source, Zone::Battlefield);
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Colossal Dreadmaw", Zone::Battlefield);
    let bonus = Keywords::DEATHTOUCH.union(Keywords::LIFELINK);
    assert_eq!(stats(&game, creature), (4, 2));
    assert!(game.keywords(creature).contains(bonus));
    let second = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(stats(&game, creature), (2, 2));
    assert!(!game.keywords(creature).intersects(bonus));
    let mut stolen = game.clone();
    stolen.change_controller(stolen.object_ref(provider), opponent);
    assert_eq!(stats(&stolen, enemy), (8, 6));
    assert!(stolen.keywords(enemy).contains(bonus));

    game.move_object(second, Zone::Graveyard);
    begin_combat(&mut game);
    act(&mut game, Action::Attack { card: creature });
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    act(
        &mut game,
        Action::Block {
            blocker: enemy,
            attacker: creature,
        },
    );
    finish_damage(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, 24);
}
