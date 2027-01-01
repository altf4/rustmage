use crate::support::*;
use rustmage_core::{cards::*, engine::*};

// The two Chiefs use the same other-controlled-subtype bonus as Mistbinder.
// A single borrowed query must not visit each provider for each recipient.
#[test]
fn other_creatures_of_a_subtype_share_bonuses_without_counting_the_source() {
    let p = Player::P0;
    let q = p.other();
    for n in [40, 171] {
        let mut g = scenario(p);
        let providers: Vec<_> = (0..n)
            .map(|_| put(&mut g, p, "Merfolk Mistbinder", Zone::Battlefield))
            .collect();
        let ally = put(&mut g, p, "River Sneak", Zone::Battlefield);
        let wrong_type = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut g, q, "River Sneak", Zone::Battlefield);
        for attacking in [false, true] {
            if attacking {
                g.change_controller(g.object_ref(providers[0]), q);
                g.state.step = Step::Blockers;
                for &card in &providers[1..] {
                    g.state.attackers.push(Attacker {
                        card,
                        defender: Some(CombatDefender::Player(q)),
                        blocked: false,
                    });
                }
            }
            let size = 1 + n as i128 - i128::from(attacking);
            Game::take_layered_stat_work();
            Game::limit_next_legality_check(200 * g.state.objects.len());
            g.check_work(|| {
                let query = g.characteristic_query();
                for &id in &providers[usize::from(attacking)..] {
                    assert_eq!(
                        query.stats(id),
                        Stats {
                            power: size,
                            toughness: size
                        }
                    );
                }
                assert_eq!(
                    query.stats(ally),
                    Stats {
                        power: size,
                        toughness: size
                    }
                );
                assert_eq!(
                    query.stats(wrong_type),
                    Stats {
                        power: 2,
                        toughness: 2
                    }
                );
                assert_eq!(query.stats(enemy).power, 1 + i128::from(attacking));
                if attacking {
                    assert_eq!(query.stats(providers[0]).power, 2);
                }
            })
            .expect("one indexed visit must cover the army");
            let (visits, _) = Game::take_layered_stat_work();
            assert!(
                visits <= 3 * n,
                "{visits} provider visits for {n} creatures"
            );
        }
    }
}

#[test]
fn different_subtypes_stack_on_a_changeling_and_follow_a_projected_sacrifice() {
    use rustmage_core::engine::{
        characteristic_query::CharacteristicQuery,
        funding::{FundingGoal, FundingState},
    };
    let p = Player::P0;
    let mut g = scenario(p);
    let [power, toughness, merfolk, recipient] = [
        "Veteran Swordsmith",
        "Veteran Armorsmith",
        "Merfolk Mistbinder",
        "Universal Automaton",
    ]
    .map(|name| put(&mut g, p, name, Zone::Battlefield));
    let before = g.snapshot();
    let world = FundingState::from_game(
        &g,
        &FundingGoal {
            actor: p,
            required: [0; 6],
            generic: 0,
            reserve: None,
            source: None,
        },
    );
    let query = CharacteristicQuery::in_world(&world).with_stat_provider_index();
    assert_eq!(query.stats(power), Stats::from(3));
    assert_eq!(query.stats(toughness), Stats::from(3));
    assert_eq!(query.stats(merfolk), Stats::from(2));
    assert_eq!(query.stats(recipient), Stats::from(3));
    assert!(
        world.cost_departures(&[g.object_ref(power)], Zone::Graveyard, &mut |next| {
            let projected = CharacteristicQuery::in_world(next).with_stat_provider_index();
            assert_eq!(
                projected.stats(toughness),
                Stats {
                    power: 2,
                    toughness: 3
                }
            );
            assert_eq!(
                projected.stats(recipient),
                Stats {
                    power: 2,
                    toughness: 3
                }
            );
            true
        })
    );
    assert_eq!(g.snapshot(), before);
    let aura = put(&mut g, p, "Frogify", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(power)));
    settle(&mut g);
    let query = g.characteristic_query().with_stat_provider_index();
    assert_eq!(query.stats(power), Stats::from(1));
    assert_eq!(
        query.stats(toughness),
        Stats {
            power: 2,
            toughness: 3
        }
    );
    assert_eq!(
        query.stats(recipient),
        Stats {
            power: 2,
            toughness: 3
        }
    );
}

#[test]
fn subtype_totals_keep_signed_capacity_checks_in_provider_order() {
    let p = Player::P0;
    for first in [true, false] {
        let mut g = scenario(p);
        let mut providers = ["Merfolk Mistbinder", "Geth, Thane of Contracts"];
        if !first {
            providers.reverse();
        }
        for name in providers {
            put(&mut g, p, name, Zone::Battlefield);
        }
        let sneak = put(&mut g, p, "River Sneak", Zone::Battlefield);
        g.state.objects[sneak as usize].growth.power = i128::MAX - 1;
        // The first +1 must fail even though the later -1 would cancel it.
        let view = g.try_observe(p.other());
        if first {
            assert!(matches!(view, Err(Error::CapacityExceeded(_))));
        } else {
            assert_eq!(stats(&g, sneak).0, i128::MAX);
            assert_eq!(
                view.unwrap()
                    .objects
                    .iter()
                    .find(|o| o.id == sneak)
                    .unwrap()
                    .power,
                i128::MAX
            );
        }
    }
}

#[test]
fn subtype_bonus_precedes_two_negative_modifiers_at_minimum_power() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Merfolk Mistbinder", Zone::Battlefield);
    for owner in [p, p.other()] {
        put(&mut g, owner, "Kaervek, the Spiteful", Zone::Battlefield);
    }
    let sneak = put(&mut g, p, "River Sneak", Zone::Battlefield);
    g.state.objects[sneak as usize].growth = Stats {
        power: i128::MIN,
        toughness: 2,
    };
    let direct = g.characteristic_query().stats(sneak);
    assert_eq!(
        direct,
        Stats {
            power: i128::MIN,
            toughness: 2
        }
    );
    let indexed = g.characteristic_query().with_stat_provider_index();
    assert_eq!(indexed.stats(sneak), direct);
}

#[test]
fn mixed_and_union_filters_share_the_layer_four_census_with_subtype_bonuses() {
    for name in ["Depala, Pilot Exemplar", "Kaheera, the Orphanguard"] {
        mixed_grants(name, false);
    }
}

#[test]
fn skeleton_or_other_zombie_checks_share_the_subtype_census() {
    mixed_grants("Death Baron", false);
}

#[test]
fn attacking_nonhuman_checks_share_the_subtype_census() {
    mixed_grants("Ferocity of the Wilds", true);
}

fn mixed_grants(name: &str, attacking: bool) {
    let p = Player::P0;
    for n in [40usize, 171] {
        let mut g = scenario(p);
        let group: Vec<_> = (0..n)
            .map(|_| put(&mut g, p, "Merfolk Mistbinder", Zone::Battlefield))
            .collect();
        put(&mut g, p, name, Zone::Battlefield);
        let changeling = put(&mut g, p, "Universal Automaton", Zone::Battlefield);
        if attacking {
            g.state.step = Step::Blockers;
            for &card in group.iter().chain([&changeling]) {
                g.state.attackers.push(Attacker {
                    card,
                    defender: Some(CombatDefender::Player(p.other())),
                    blocked: false,
                });
            }
        }
        Game::take_layered_stat_work();
        Game::limit_next_legality_check(200 * g.state.objects.len());
        g.check_work(|| {
            let query = g.characteristic_query();
            for &id in &group {
                let size = n as i128 + 1;
                assert_eq!(
                    query.stats(id),
                    Stats {
                        power: size + i128::from(attacking),
                        toughness: size
                    }
                );
            }
            // The changeling matches all tribes once, and is also Human.
            assert_eq!(
                query.stats(changeling),
                Stats::from(n as i128 + 2 - i128::from(attacking))
            );
        })
        .unwrap_or_else(|| panic!("repeated work at {n} with {name}"));
        let (visits, _) = Game::take_layered_stat_work();
        assert!(
            visits <= 4 * n,
            "{visits} provider visits for {n} with {name}"
        );
    }
}
