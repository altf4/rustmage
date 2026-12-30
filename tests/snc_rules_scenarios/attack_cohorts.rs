//! Attack observers take a snapshot of the exact creatures formally declared.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const BY_DEFENDER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttackPlayerOrPlaneswalkerWithPowerAtMost(1),
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],
    ..CardRules::EMPTY
};
const WITH_COUNTERS: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::attack_with(1, AttackerFilter::WithCounters),
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],
    ..CardRules::EMPTY
};
const SMALL_TOKEN: Card = Card::from_catalogue_id(5243);
const PUT_ATTACKING: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokensAttacking {
            token: SMALL_TOKEN,
            amount: AmountValue::Fixed(1),
            tapped: true,
        }],
    }],
    ..CardRules::EMPTY
};

fn walker(game: &mut Game, controller: Player, name: &str) -> ObjectRef {
    let walker = put(game, controller, name, Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 4);
    game.object_ref(walker)
}

fn battle(game: &mut Game, attacker: Player) -> ObjectRef {
    let definition = Card::from_name("@fixture/siege-front").unwrap();
    let id = spawn(game, attacker, definition, Zone::Battlefield);
    let battle = game.object_ref(id);
    game.add_counter(id, CounterKind::Defense, 8);
    game.set_battle_protector(battle, attacker.other());
    battle
}

fn declare(game: &mut Game, actions: &[Action]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for action in actions {
        act(game, action.clone());
    }
    act(game, Action::FinishAttackers);
}

fn own_triggers(game: &Game, source: CardId) -> Vec<&SpellView> {
    game.state
        .stack
        .iter()
        .chain(&game.state.ordering_triggers)
        .filter(|item| item.source().is_some_and(|s| s.id == source))
        .collect()
}

#[test]
fn each_player_or_planeswalker_gets_one_group_and_battles_are_excluded() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BY_DEFENDER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let first_walker = walker(&mut game, player.other(), "Ajani, Caller of the Pride");
        let second_walker = walker(&mut game, player.other(), "Kaito, Cunning Infiltrator");
        let siege = battle(&mut game, player);
        let [a, b, c, d, e] =
            [(); 5].map(|_| put(&mut game, player, "Healer's Hawk", Zone::Battlefield));
        let large = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        // Effective power at declaration, including temporary power changes.
        game.state.objects[a as usize].growth.power = -2;
        game.state.objects[large as usize].growth.power = -1;
        declare(
            &mut game,
            &[
                Action::Attack { card: a },
                Action::Attack { card: b },
                Action::AttackPlaneswalker {
                    card: c,
                    defender: first_walker,
                },
                Action::AttackPlaneswalker {
                    card: d,
                    defender: second_walker,
                },
                Action::AttackBattle {
                    card: e,
                    defender: siege,
                },
                Action::Attack { card: large },
            ],
        );
        let mut counts = own_triggers(&game, source)
            .iter()
            .map(|item| item.declared_attacker_count())
            .collect::<Vec<_>>();
        counts.sort_unstable();
        assert_eq!(counts, [1, 1, 2]);
        game.state.objects[b as usize].growth.power = 5;
        game.move_object(first_walker.card, Zone::Graveyard);
        while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut game, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
        }
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
    }
}

#[test]
fn putting_a_small_creature_onto_the_battlefield_attacking_does_not_count() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &BY_DEFENDER),
        (Card::HillGiant, &PUT_ATTACKING),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let large = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    declare(&mut game, &[Action::Attack { card: large }]);
    assert!(own_triggers(&game, source).is_empty());
    settle(&mut game);
    assert_eq!(game.state.attackers.len(), 2);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
}

#[test]
fn attack_groups_share_the_declared_objects_while_player_triggers_name_none() {
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let [sloop, teo, choco, angel] = [
            "Boosted Sloop",
            "Teo, Spirited Glider",
            "Choco, Seeker of Paradise",
            "Metropolis Angel",
        ]
        .map(|card| put(&mut game, p, card, Zone::Battlefield));
        let [a, b] = [(); 2].map(|_| put(&mut game, p, "Healer's Hawk", Zone::Battlefield));
        let bear = put(&mut game, p, "Bear Cub", Zone::Battlefield);
        game.add_counter(bear, CounterKind::PlusOne, 1);
        let defender = walker(&mut game, p.other(), "Ajani, Caller of the Pride");
        declare(
            &mut game,
            &[
                Action::Attack { card: a },
                Action::AttackPlaneswalker { card: b, defender },
                Action::Attack { card: bear },
            ],
        );
        for (source, count) in [(sloop, 0), (teo, 2), (choco, 2), (angel, 1)] {
            let triggers = own_triggers(&game, source);
            assert_eq!(triggers.len(), 1);
            let trigger = triggers[0];
            assert_eq!(
                trigger.declared_attacker_count(),
                count,
                "{}",
                game.object_view(source).card.name()
            );
            assert!(trigger.reflexive_subject.is_none());
            let attackers = trigger.event_object.as_deref();
            if source == sloop {
                assert!(attackers.is_none());
            } else if source == angel {
                assert_eq!(attackers.unwrap().object, game.object_ref(bear));
            } else {
                let event = attackers.unwrap();
                assert_eq!(event.object, game.object_ref(a));
                assert_eq!(
                    event.semantic_objects.as_deref().map(Vec::as_slice),
                    Some(&[DamageSourceRef::Object(game.object_ref(b))][..])
                );
            }
        }
    }
}

#[test]
fn an_attack_with_any_counter_uses_one_trigger_and_preserves_the_declared_cohort() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &WITH_COUNTERS)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let [first, second, vanilla] =
            [(); 3].map(|_| put(&mut game, player, "Bear Cub", Zone::Battlefield));
        let defender = walker(&mut game, player.other(), "Ajani, Caller of the Pride");
        let attacks = [
            Action::Attack { card: first },
            Action::AttackPlaneswalker {
                card: second,
                defender,
            },
            Action::Attack { card: vanilla },
        ];
        let mut without_counters = game.clone();
        declare(&mut without_counters, &attacks);
        without_counters.add_counter(first, CounterKind::Shield, 1);
        assert!(own_triggers(&without_counters, source).is_empty());

        game.add_counter(first, CounterKind::Shield, 1);
        game.add_counter(second, CounterKind::Soul, 1);
        declare(&mut game, &attacks);
        let packets = own_triggers(&game, source);
        assert_eq!(packets.len(), 1);
        assert_eq!(packets[0].declared_attacker_count(), 2);
        game.set_counters(first, Counters::default());
        game.move_object(second, Zone::Graveyard);
        game.add_counter(vanilla, CounterKind::PlusOne, 1);
        let checkpoint = game.snapshot();
        let mut indexed = game.clone();
        for _ in 0..2 {
            let actor = indexed.actor().unwrap();
            let index = indexed
                .legal_actions()
                .iter()
                .position(|action| *action == Action::Pass)
                .unwrap();
            indexed
                .apply_index(actor, indexed.revision(), index)
                .unwrap();
            act(&mut game, Action::Pass);
        }
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
        indexed.restore(&checkpoint).unwrap();
        assert_eq!(
            own_triggers(&indexed, source)[0].declared_attacker_count(),
            2
        );
    }
}
