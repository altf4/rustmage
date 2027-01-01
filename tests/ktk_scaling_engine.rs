use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const PLUS: CounterKind = CounterKind::PlusOne;
const SCALE: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::source(StatValue::OtherControlledCreaturesWithCounter(PLUS), 1, 1),
        )],
    }],
    ..CardRules::EMPTY
};

const GRANT: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::CounterKeywords(
            CounterGrant::plus_one(Keywords::REACH),
        )],
    }],
    ..CardRules::EMPTY
};

fn army(p: Player, n: usize) -> (Game, Vec<CardId>, CardId) {
    let mut g = scenario(p);
    let mut ids = Vec::new();
    for i in 0..n {
        let id = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
        if i % 2 == 0 {
            g.add_counter(id, PLUS, 2);
        }
        ids.push(id);
    }
    let them = spawn(&mut g, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    g.add_counter(them, PLUS, 1);
    (g, ids, them)
}

fn attack_with(g: &mut Game, p: Player, ids: &[CardId]) {
    for &card in ids {
        g.state.attackers.push(Attacker {
            card,
            defender: Some(CombatDefender::Player(p.other())),
            blocked: false,
        });
    }
}

#[test]
fn controlled_counter_stats_share_one_count_per_seat_in_a_borrowed_world() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SCALE)]);
    let p = Player::P0;
    for n in [40, 171] {
        let (mut g, ids, them) = army(p, n);
        let expected = (n as i128 + 1) / 2;
        for attacking in [false, true] {
            if attacking {
                attack_with(&mut g, p, &ids);
            }
            Game::take_layered_stat_work();
            Game::limit_next_legality_check(200 * g.state.objects.len());
            g.check_work(|| {
                let q = g.characteristic_query();
                for (i, &id) in ids.iter().enumerate() {
                    let bonus = expected + i128::from(i % 2 == 0);
                    assert_eq!(
                        q.stats(id),
                        Stats {
                            power: 3 + bonus,
                            toughness: 4 + bonus
                        }
                    );
                }
                assert_eq!(q.stats(them).power, 4);
            })
            .expect("evaluating all providers must not rescan for each recipient");
            let (providers, scans) = Game::take_layered_stat_work();
            assert!(
                providers <= 3 * n,
                "visited {providers} providers for {n} creatures"
            );
            assert!(scans <= 2, "walked the board {scans} times for two seats");
        }
        g.change_controller(g.object_ref(ids[0]), p.other());
        assert_eq!(g.stats(ids[1]).power, 3 + expected - 1);
        assert_eq!(g.stats(them).power, 5);
        g.move_object(ids[0], Zone::Graveyard);
        assert_eq!(g.stats(them).power, 4);
    }
}

#[test]
fn matching_counter_keywords_share_the_recipient_set_across_providers() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GRANT)]);
    let p = Player::P0;
    for n in [40, 171] {
        let (mut g, ids, _) = army(p, n);
        for attacking in [false, true] {
            if attacking {
                attack_with(&mut g, p, &ids);
            }
            Game::limit_next_legality_check(200 * g.state.objects.len());
            let abilities = g
                .check_work(|| ability_evaluation::evaluate_abilities(&g))
                .expect("counter keyword grants must scale with army size");
            for (i, &id) in ids.iter().enumerate() {
                assert_eq!(
                    abilities.result.objects[id as usize]
                        .keywords
                        .contains(Keywords::REACH),
                    i % 2 == 0
                );
            }
        }
    }
}

#[test]
fn direct_counter_keyword_checks_reuse_the_live_grants() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GRANT)]);
    for n in [40, 171] {
        let (mut g, ids, _) = army(Player::P0, n);
        for attacking in [false, true] {
            if attacking {
                attack_with(&mut g, Player::P0, &ids);
            }
            Game::limit_next_legality_check(200 * g.state.objects.len());
            g.check_work(|| {
                let query = g.characteristic_query();
                for (i, &id) in ids.iter().enumerate() {
                    assert_eq!(query.keywords(id).contains(Keywords::REACH), i % 2 == 0);
                }
            })
            .expect("asking about each recipient must share the grants");
        }
    }
}

#[test]
fn counter_keyword_grants_follow_the_live_source_and_recipient_timestamps() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GRANT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let recipient = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let reach = |game: &Game| game.keywords(recipient).contains(Keywords::REACH);
    assert!(!reach(&g));
    g.add_counter(recipient, PLUS, 1);
    assert!(reach(&g));
    for target in [source, recipient] {
        let mut branch = g.clone();
        let frog = put(&mut branch, p, "Turn to Frog", Zone::Hand);
        cast(&mut branch, frog, Some(Target::Card(target)));
        settle(&mut branch);
        assert!(!reach(&branch));
        let newer = spawn(&mut branch, p, Card::GrizzlyBears, Zone::Battlefield);
        assert!(reach(&branch));
        branch.change_controller(branch.object_ref(newer), p.other());
        assert!(!reach(&branch));
        branch.finish_cleanup();
        assert!(reach(&branch));
    }
}

#[test]
fn two_counter_lords_exclude_themselves_and_grant_only_on_their_controllers_turn() {
    const OTHER: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::CounterKeywords(CounterGrant {
                other: true,
                own_turn: true,
                ..CounterGrant::plus_one(Keywords::REACH)
            })],
        }],
        ..GRANT
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &OTHER)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let first = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
        let cub = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        g.add_counter(first, PLUS, 1);
        g.add_counter(cub, PLUS, 1);
        let check = |game: &Game, id: CardId, expected: bool| {
            assert_eq!(game.keywords(id).contains(Keywords::REACH), expected);
            let layers = ability_evaluation::evaluate_abilities(game);
            assert_eq!(
                layers.result.objects[id as usize]
                    .keywords
                    .contains(Keywords::REACH),
                expected
            );
        };
        check(&g, first, false);
        check(&g, cub, true);
        let protection = put(&mut g, p, "Witness Protection", Zone::Hand);
        cast(&mut g, protection, Some(Target::Card(cub)));
        settle(&mut g);
        check(&g, cub, false);
        let second = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
        g.add_counter(second, PLUS, 1);
        for id in [first, second, cub] {
            check(&g, id, true);
        }
        let mut other_turn = g.clone();
        other_turn.state.active = p.other();
        for id in [first, second, cub] {
            check(&other_turn, id, false);
        }
        g.move_object(second, Zone::Graveyard);
        check(&g, first, false);
        check(&g, cub, false);
        g.move_object(protection, Zone::Graveyard);
        check(&g, cub, true);
        g.set_counters(cub, Counters::default());
        check(&g, cub, false);
    }
}
