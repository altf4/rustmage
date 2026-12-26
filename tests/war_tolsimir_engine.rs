//! The entering Wolf owns the fight. The life award follows target legality.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const ON_WOLF: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SubtypeEntersYou("Wolf"),
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: 1,
        }),
        program: &[
            Instruction::GainLife(PlayerSet::Controller, 3),
            Instruction::FightEventCreatureWithTarget(0),
        ],
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn trigger(game: &mut Game, player: Player) -> CardId {
    let wolf = put(game, player, "Nightpack Ambusher", Zone::Hand);
    cast(game, wolf, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert!(matches!(game.state.pending, Pending::Targets { .. }));
    wolf
}

fn choose_enemy(game: &mut Game, enemy: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

#[test]
fn the_entrant_deals_and_receives_fight_damage_and_only_a_legal_target_allows_life() {
    let provider = named("Bear Cub");
    let _rules = fixture_rules::activate(&[(provider, &ON_WOLF)]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut game = scenario(player);
        let observer = spawn(&mut game, player, provider, Zone::Battlefield);
        let enemy = put(&mut game, other, "Hill Giant", Zone::Battlefield);
        let wolf = trigger(&mut game, player);
        let wolf_ref = game.object_ref(wolf);
        let enemy_ref = game.object_ref(enemy);
        let mut skip = game.clone();
        act(&mut skip, Action::FinishTargets);
        settle(&mut skip);
        assert_eq!(skip.state.players[player.index()].life, 23);
        assert_eq!(skip.object_view(enemy).damage, 0);

        choose_enemy(&mut game, enemy);
        let mut vanished_target = game.clone();
        vanished_target.move_object(enemy, Zone::Hand);
        settle(&mut vanished_target);
        assert_eq!(vanished_target.state.players[player.index()].life, 20);

        let mut vanished_wolf = game.clone();
        vanished_wolf.move_object(observer, Zone::Graveyard);
        vanished_wolf.move_object(wolf, Zone::Graveyard);
        vanished_wolf.move_object(wolf, Zone::Battlefield);
        settle(&mut vanished_wolf);
        assert_eq!(vanished_wolf.state.players[player.index()].life, 23);
        assert_eq!(vanished_wolf.object_view(enemy).damage, 0);

        game.grant_keyword_effects(&[wolf], wolf_ref, Keywords::LIFELINK);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 27);
        assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
        assert_eq!(game.object_view(wolf).zone, Zone::Battlefield);
        assert_eq!(game.object_view(observer).damage, 0);
        let hits = game.observe(player).permanent_damage_history;
        assert!(
            hits.iter()
                .any(|hit| hit.source == wolf_ref && hit.recipient == enemy_ref)
        );
        assert!(
            hits.iter()
                .any(|hit| hit.source == enemy_ref && hit.recipient == wolf_ref)
        );
    }
}

#[test]
fn simultaneous_wolf_entrants_each_queue_their_own_life_award() {
    let provider = named("Bear Cub");
    let _rules = fixture_rules::activate(&[(provider, &ON_WOLF)]);
    let player = Player::P1;
    let mut game = scenario(player);
    spawn(&mut game, player, provider, Zone::Battlefield);
    let giant = put(&mut game, player, "Howling Giant", Zone::Hand);
    cast(&mut game, giant, None);
    for _ in 0..24 {
        if game.state.stack.is_empty()
            && game.state.resolving.is_none()
            && game.state.pending == Pending::Priority
        {
            assert_eq!(game.state.players[player.index()].life, 26);
            return;
        }
        choose(&mut game, |action| {
            matches!(
                action,
                Action::Pass | Action::PutTrigger { .. } | Action::FinishTargets
            )
        });
    }
    panic!("Wolf entry triggers did not finish");
}
