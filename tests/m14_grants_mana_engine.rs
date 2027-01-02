//! Shared mana grants and mana-production events.
use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const MANA_GRANT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::tap_mana(
            ManaRecipients::ControlledKindAndSubtype {
                kinds: CREATURE_KIND,
                subtype: "Goblin",
            },
            ManaProduction::any_color(1),
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn subtype_mana_visits_only_matching_providers_after_one_index_pass() {
    // Non-Goblin providers separate the number of grants from the army size.
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &MANA_GRANT)]);
    let p = Player::P0;
    for width in [1, 40, 171] {
        for (providers, recipients) in [(1, width), (width, 1), (width, width)] {
            let mut g = scenario(p);
            let sources: Vec<_> = (0..providers)
                .map(|_| spawn(&mut g, p, Card::HillGiant, Zone::Battlefield))
                .collect();
            let army: Vec<_> = (0..width)
                .map(|i| {
                    put(
                        &mut g,
                        p,
                        if i < recipients {
                            "Goblin Assailant"
                        } else {
                            "Bear Cub"
                        },
                        Zone::Battlefield,
                    )
                })
                .collect();
            let rival = put(&mut g, p.other(), "Goblin Assailant", Zone::Battlefield);
            let emitted = providers * recipients;
            let budget = 200 * g.state.objects.len() + 20 * emitted;
            for attacking in [false, true] {
                if attacking {
                    g.state.attackers.extend(army.iter().map(|&card| Attacker {
                        card,
                        defender: Some(CombatDefender::Player(p.other())),
                        blocked: false,
                    }));
                }
                Game::limit_next_legality_check(budget);
                let layers = g
                    .check_work(|| ability_evaluation::evaluate_abilities(&g))
                    .expect("bounded layer-six evaluation");
                Game::take_mana_grant_provider_rows();
                Game::limit_next_legality_check(budget);
                g.check_work(|| {
                    let query = g.characteristic_query();
                    for (i, &id) in army.iter().chain(&sources).chain([&rival]).enumerate() {
                        let grants = query.mana_grants(id);
                        let expected = if i < recipients { &sources[..] } else { &[] };
                        assert_eq!(
                            layers.result.objects[id as usize].mana.len(),
                            expected.len()
                        );
                        assert!(
                            grants
                                .iter()
                                .map(|row| row.source.card)
                                .eq(expected.iter().copied())
                        );
                    }
                })
                .expect("bounded independent query");
                let visited = Game::take_mana_grant_provider_rows();
                assert!(
                    visited <= providers + emitted,
                    "{visited} provider visits for {providers} sources and {emitted} grants"
                );
                if !attacking && emitted <= width {
                    Game::take_mana_grant_provider_rows();
                    let actions = g.legal_actions();
                    assert_eq!(
                        actions
                            .iter()
                            .filter(|action| matches!(action, Action::TapGrantedMana { .. }))
                            .count(),
                        5 * emitted,
                    );
                    let visited = Game::take_mana_grant_provider_rows();
                    assert!(
                        visited <= providers + emitted,
                        "{visited} provider visits in the menu for {emitted} grants"
                    );
                }
            }
        }
    }
}
