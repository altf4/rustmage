//! Creature keyword and fixed-stat providers with overlapping recipients.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const EMBLEM: CardRules = CardRules {
    effect: Effect::Emblem,
    deck_limit: None,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter::YOURS],
                stats: Stats {
                    power: 2,
                    toughness: 2,
                },
            },
            StaticAbilityFragment::KeywordGrant(KeywordGrant::controlled(
                CREATURE_KIND,
                false,
                Keywords::FLYING,
            )),
        ],
    }],
    ..CardRules::EMPTY
};

const OTHERS: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::controlled(CREATURE_KIND, true, Keywords::VIGILANCE),
        )],
    }],
    ..CardRules::EMPTY
};

const ELEMENTALS: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter::YOURS.with_subtype("Elemental")],
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    ..CardRules::EMPTY
};

const FACTORY: Card = Card::from_catalogue_id(10649);

fn check_army(rules: &'static CardRules, key: Keywords, bonus: i128) {
    let p = Player::P0;
    let provider = if rules.effect == Effect::Emblem {
        FACTORY
    } else {
        Card::HillGiant
    };
    let _rules = fixture_rules::activate(&[(provider, rules)]);
    for (sources, recipients) in [(40, 40), (171, 40), (40, 171), (171, 171)] {
        let mut g = scenario(p);
        for _ in 0..sources {
            if provider == FACTORY {
                g.create_emblem(p, provider);
            } else {
                spawn(&mut g, p, provider, Zone::Battlefield);
            }
        }
        let enemy = put(&mut g, p.other(), "Air Elemental", Zone::Battlefield);
        let army: Vec<_> = (0..recipients)
            .map(|_| put(&mut g, p, "Firefiend Elemental", Zone::Battlefield))
            .collect();
        for attacking in [false, true] {
            if attacking {
                for &card in &army {
                    g.state.attackers.push(Attacker {
                        card,
                        defender: Some(CombatDefender::Player(p.other())),
                        blocked: false,
                    });
                }
            }
            let n = g.state.objects.len();
            let extra = bonus * sources as i128;
            Game::limit_next_legality_check(180 * n);
            let layers = g
                .check_work(|| ability_evaluation::evaluate_abilities(&g))
                .unwrap_or_else(|| {
                    panic!("layer six rescanned {sources} providers for {recipients} bodies")
                });
            for &card in &army {
                assert!(layers.result.objects[card as usize].keywords.contains(key));
            }
            Game::take_layered_stat_work();
            Game::limit_next_legality_check(200 * n);
            g.check_work(|| {
                let query = g.characteristic_query();
                for &card in &army {
                    assert!(query.keywords(card).contains(key));
                    assert_eq!(
                        query.stats(card),
                        Stats {
                            power: 3 + extra,
                            toughness: 2 + extra
                        }
                    );
                }
                assert_eq!(query.stats(enemy).power, 4);
                assert!(!query.keywords(enemy).contains(Keywords::VIGILANCE));
            })
            .unwrap_or_else(|| {
                panic!("characteristics rescanned {sources} providers for {recipients} bodies")
            });
            let (visits, _) = Game::take_layered_stat_work();
            assert!(visits <= 3 * n, "{visits} provider visits for {n} objects");
        }
        g.change_controller(g.object_ref(army[0]), p.other());
        assert_eq!(stats(&g, army[0]), (3, 2));
        assert!(
            !g.keywords(army[0])
                .intersects(Keywords::FLYING.union(Keywords::VIGILANCE))
        );
    }
}

#[test]
fn emblem_keywords_and_stats_share_one_printed_group() {
    check_army(&EMBLEM, Keywords::FLYING, 2);
}

#[test]
fn other_creature_keywords_exclude_only_the_source() {
    check_army(&OTHERS, Keywords::VIGILANCE, 0);
}

#[test]
fn inclusive_subtype_bonuses_group_by_side_and_type() {
    check_army(&ELEMENTALS, Keywords::NONE, 1);
}
