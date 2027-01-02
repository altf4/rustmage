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

const ALL_MINOTAURS: CreatureFilter = CreatureFilter::YOURS.with_subtype("Minotaur");
const OTHER_MINOTAURS: CreatureFilter = CreatureFilter::OTHER_YOURS.with_subtype("Minotaur");
const HASTE: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            ALL_MINOTAURS,
            Keywords::HASTE,
        ))],
    }],
    ..CardRules::EMPTY
};
const TRAMPLE: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                OTHER_MINOTAURS,
                Keywords::TRAMPLE,
            )),
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[OTHER_MINOTAURS],
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};

const MINOTAUR_CREATURES: CreatureFilter = CreatureFilter {
    required_kinds: CREATURE_KIND,
    ..ALL_MINOTAURS
};
const OTHER_MINOTAUR_CREATURES: CreatureFilter = CreatureFilter {
    other: true,
    ..MINOTAUR_CREATURES
};
const CREATURE_HASTE: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            MINOTAUR_CREATURES,
            Keywords::HASTE,
        ))],
    }],
    ..HASTE
};
const CREATURE_TRAMPLE: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                OTHER_MINOTAUR_CREATURES,
                Keywords::TRAMPLE,
            )),
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[OTHER_MINOTAUR_CREATURES],
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            },
        ],
    }],
    ..TRAMPLE
};

fn subtype_army(
    trample: &'static CardRules,
    haste: &'static CardRules,
    check: impl Fn(&Game, &[CardId], i128),
) {
    let p = Player::P0;
    let lord = Card::from_name("Felhide Petrifier").unwrap();
    let caller = Card::from_name("Ragemonger").unwrap();
    let _rules = fixture_rules::activate(&[(lord, trample), (caller, haste)]);
    for (sources, width) in [
        (1, 40),
        (1, 171),
        (40, 40),
        (40, 171),
        (171, 40),
        (171, 171),
    ] {
        let mut g = scenario(p);
        for _ in 0..sources {
            spawn(&mut g, p, lord, Zone::Battlefield);
            spawn(&mut g, p, caller, Zone::Battlefield);
        }
        let army: Vec<_> = (0..width)
            .map(|_| put(&mut g, p, "Borderland Minotaur", Zone::Battlefield))
            .collect();
        Game::limit_next_legality_check(240 * g.state.objects.len());
        g.check_work(|| check(&g, &army, sources))
            .unwrap_or_else(|| {
                panic!("repeated subtype grants from {sources} pairs across {width} recipients")
            });
    }
}

fn check_subtype_layers(g: &Game, army: &[CardId], _: i128) {
    let layers = ability_evaluation::evaluate_abilities(g);
    for &id in army {
        assert!(
            layers.result.objects[id as usize]
                .keywords
                .contains(Keywords::TRAMPLE.union(Keywords::HASTE))
        );
    }
}

fn check_subtype_characteristics(g: &Game, army: &[CardId], bonus: i128) {
    let query = g.characteristic_query();
    for &id in army {
        assert!(
            query
                .keywords(id)
                .contains(Keywords::TRAMPLE.union(Keywords::HASTE))
        );
        assert_eq!(
            query.stats(id),
            Stats {
                power: 4 + bonus,
                toughness: 3 + bonus
            }
        );
    }
}

#[test]
fn subtype_keywords_share_recipients_during_ability_evaluation() {
    subtype_army(&TRAMPLE, &HASTE, check_subtype_layers);
}

#[test]
fn subtype_keywords_and_bonuses_share_work_in_a_characteristic_query() {
    subtype_army(&TRAMPLE, &HASTE, check_subtype_characteristics);
}

#[test]
fn creature_only_subtype_grants_share_recipients_in_layer_six() {
    subtype_army(&CREATURE_TRAMPLE, &CREATURE_HASTE, check_subtype_layers);
}

#[test]
fn creature_only_subtype_bonuses_share_the_stat_provider_index() {
    subtype_army(
        &CREATURE_TRAMPLE,
        &CREATURE_HASTE,
        check_subtype_characteristics,
    );
}

#[test]
fn attacking_keywords_share_recipients_on_idle_and_attacking_boards() {
    const ATTACKERS: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter {
                    attacking: true,
                    ..CreatureFilter::YOURS
                },
                Keywords::DEATHTOUCH,
            ))],
        }],
        ..CardRules::EMPTY
    };
    let source = Card::from_name("Mirror Box").unwrap();
    let _rules = fixture_rules::activate(&[(source, &ATTACKERS)]);
    let p = Player::P0;
    for (sources, width) in [(1, 171), (40, 171), (171, 40), (171, 171)] {
        let mut g = scenario(p);
        let providers: Vec<_> = (0..sources)
            .map(|_| spawn(&mut g, p, source, Zone::Battlefield))
            .collect();
        let idle = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let army: Vec<_> = (0..width)
            .map(|_| put(&mut g, p, "Bear Cub", Zone::Battlefield))
            .collect();
        for (attacking, stolen) in [(false, false), (true, false), (true, true)] {
            if stolen {
                for &id in &providers {
                    g.change_controller(g.object_ref(id), p.other());
                }
            } else if attacking {
                for &card in &army {
                    g.state.attackers.push(Attacker {
                        card,
                        defender: Some(CombatDefender::Player(p.other())),
                        blocked: false,
                    });
                }
            }
            Game::limit_next_legality_check(150 * g.state.objects.len());
            g.check_work(|| {
                let evaluation = ability_evaluation::evaluate_abilities(&g);
                let has = |id: CardId| {
                    evaluation.result.objects[id as usize]
                        .keywords
                        .contains(Keywords::DEATHTOUCH)
                };
                assert!(!has(idle));
                for &card in &army {
                    assert_eq!(has(card), attacking && !stolen);
                }
            })
            .unwrap_or_else(|| {
                panic!("repeated attacking grants from {sources} sources across {width} recipients")
            });
            Game::limit_next_legality_check(150 * g.state.objects.len());
            g.check_work(|| {
                let query = g.characteristic_query();
                assert!(!query.keywords(idle).contains(Keywords::DEATHTOUCH));
                for &card in &army {
                    assert_eq!(
                        query.keywords(card).contains(Keywords::DEATHTOUCH),
                        attacking && !stolen
                    );
                }
            })
            .expect("a standalone query should share the attack and grant indexes");
        }
    }
}

#[test]
fn subtype_grants_track_effective_types_including_noncreature_kindred() {
    let pair = Keywords::HASTE.union(Keywords::TRAMPLE);
    for (trample, haste, kindred_bonus) in [
        (&TRAMPLE, &HASTE, pair),
        (&CREATURE_TRAMPLE, &CREATURE_HASTE, Keywords::NONE),
        (&TRAMPLE, &CREATURE_HASTE, Keywords::TRAMPLE),
        (&CREATURE_TRAMPLE, &HASTE, Keywords::HASTE),
    ] {
        let p = Player::P0;
        let lord = Card::from_name("Felhide Petrifier").unwrap();
        let caller = Card::from_name("Ragemonger").unwrap();
        let _rules = fixture_rules::activate(&[
            (lord, trample),
            (caller, haste),
            (Card::HillGiant, &OTHERS),
        ]);
        let mut g = scenario(p);
        let source = spawn(&mut g, p, lord, Zone::Battlefield);
        let inclusive = spawn(&mut g, p, caller, Zone::Battlefield);
        spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
        let changeling = put(&mut g, p, "Universal Automaton", Zone::Battlefield);
        let unrelated = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let kindred = put(&mut g, p, "Boggart Mischief", Zone::Battlefield);
        let enemy = put(&mut g, p.other(), "Borderland Minotaur", Zone::Battlefield);
        assert!(g.keywords(inclusive).contains(pair));
        assert!(g.keywords(source).contains(Keywords::HASTE));
        assert!(!g.keywords(source).contains(Keywords::TRAMPLE));
        assert!(g.keywords(changeling).contains(pair));
        for id in [unrelated, kindred, enemy] {
            assert!(!g.keywords(id).intersects(pair));
        }
        let id = g.object_ref(kindred);
        let mut recipe = CopyRecipe::new(g.object_view(kindred).card);
        recipe.replacement_subtype = Some(CreatureType::printed("Minotaur"));
        g.set_copy_recipe(id, recipe);
        assert!(!g.is_creature(kindred));
        assert_eq!(g.keywords(kindred).intersection(pair), kindred_bonus);
        assert_eq!(stats(&g, kindred), (0, 0));
        assert!(!g.keywords(kindred).contains(Keywords::VIGILANCE));
        g.clear_copy_recipe(id);
        assert!(!g.keywords(kindred).intersects(pair));
        let item = g.activation_packet(p, unrelated, 0);
        g.add_creature_types(&item, Subject::Source, &["Minotaur"]);
        assert!(g.keywords(unrelated).contains(pair));
        assert_eq!(stats(&g, unrelated), (3, 3));
    }
}

#[test]
fn subtype_keyword_and_bonus_groups_belong_to_their_payment_projection() {
    use rustmage_core::engine::{
        characteristic_query::CharacteristicQuery,
        funding::{FundingGoal, FundingState},
    };
    let p = Player::P0;
    let lord = Card::from_name("Felhide Petrifier").unwrap();
    let caller = Card::from_name("Ragemonger").unwrap();
    let _rules = fixture_rules::activate(&[
        (lord, &CREATURE_TRAMPLE),
        (caller, &CREATURE_HASTE),
        (Card::HillGiant, &OTHERS),
    ]);
    let mut g = scenario(p);
    let trample = spawn(&mut g, p, lord, Zone::Battlefield);
    let haste = spawn(&mut g, p, caller, Zone::Battlefield);
    spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    let ally = put(&mut g, p, "Universal Automaton", Zone::Battlefield);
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
    let team = Keywords::TRAMPLE
        .union(Keywords::HASTE)
        .union(Keywords::VIGILANCE);
    let base = CharacteristicQuery::in_world(&world).with_stat_provider_index();
    assert!(base.keywords(ally).contains(team));
    assert_eq!(base.stats(ally), Stats::from(2));
    for (sacrifice, lost, size) in [(trample, Keywords::TRAMPLE, 1), (haste, Keywords::HASTE, 2)] {
        assert!(
            world.cost_departures(&[g.object_ref(sacrifice)], Zone::Graveyard, &mut |next| {
                let projected = CharacteristicQuery::in_world(next).with_stat_provider_index();
                assert_eq!(
                    projected.keywords(ally).intersection(team),
                    team.without(lost)
                );
                assert_eq!(projected.stats(ally), Stats::from(size));
                assert!(base.keywords(ally).contains(team));
                assert!(g.keywords(ally).contains(team));
                true
            })
        );
    }
    assert_eq!(g.snapshot(), before);
}

#[test]
fn subtype_grants_keep_source_exclusions_and_ability_loss_in_timestamp_order() {
    let p = Player::P1;
    let lord = Card::from_name("Felhide Petrifier").unwrap();
    let caller = Card::from_name("Ragemonger").unwrap();
    let _rules = fixture_rules::activate(&[(lord, &CREATURE_TRAMPLE), (caller, &CREATURE_HASTE)]);
    let mut g = scenario(p);
    let first = spawn(&mut g, p, lord, Zone::Battlefield);
    let second = spawn(&mut g, p, lord, Zone::Battlefield);
    let haste = spawn(&mut g, p, caller, Zone::Battlefield);
    let ally = put(&mut g, p, "Borderland Minotaur", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Borderland Minotaur", Zone::Battlefield);
    let trample = |g: &Game, card| g.keywords(card).contains(Keywords::TRAMPLE);
    assert!(trample(&g, first) && trample(&g, second));
    assert_eq!(stats(&g, ally), (6, 5));
    g.change_controller(g.object_ref(first), p.other());
    assert!(!trample(&g, first) && !trample(&g, second));
    assert!(trample(&g, ally) && trample(&g, enemy));
    assert_eq!(stats(&g, ally), (5, 4));
    g.remove_abilities_exact(
        &[g.object_ref(ally), g.object_ref(haste)],
        g.object_ref(enemy),
        p.other(),
        AnimationDuration::EndOfTurn,
    );
    assert!(!trample(&g, ally));
    assert!(!g.keywords(second).contains(Keywords::HASTE));
    assert_eq!(stats(&g, ally), (5, 4));
    spawn(&mut g, p, caller, Zone::Battlefield);
    assert!(g.keywords(ally).contains(Keywords::HASTE));
    assert!(!trample(&g, ally));
    let prohibition = put(
        &mut g,
        p.other(),
        "Archetype of Aggression",
        Zone::Battlefield,
    );
    spawn(&mut g, p, lord, Zone::Battlefield);
    assert!(!trample(&g, ally) && !trample(&g, second));
    assert_eq!(stats(&g, ally), (6, 5));
    g.remove_abilities_exact(
        &[g.object_ref(prohibition)],
        g.object_ref(second),
        p,
        AnimationDuration::EndOfTurn,
    );
    assert!(trample(&g, ally) && trample(&g, second));
}

#[test]
fn other_keywords_follow_controller_and_surviving_grant_order() {
    let p = Player::P0;
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &OTHERS)]);
    let mut g = scenario(p);
    let first = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    let ally = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let vigilant = |g: &Game, card| g.keywords(card).contains(Keywords::VIGILANCE);
    assert!(!vigilant(&g, first));
    assert!(vigilant(&g, ally));
    let second = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    assert!(vigilant(&g, first) && vigilant(&g, second));
    g.change_controller(g.object_ref(first), p.other());
    assert!(!vigilant(&g, first) && !vigilant(&g, second));
    assert!(vigilant(&g, enemy) && vigilant(&g, ally));
    g.remove_abilities_exact(
        &[g.object_ref(ally), g.object_ref(first)],
        g.object_ref(enemy),
        p.other(),
        AnimationDuration::EndOfTurn,
    );
    assert!(!vigilant(&g, enemy) && !vigilant(&g, ally));
    let later = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    assert!(vigilant(&g, ally) && vigilant(&g, later) && vigilant(&g, second));
}

#[test]
fn keyword_prohibition_leaves_emblem_bonuses_in_force() {
    let p = Player::P0;
    let _rules = fixture_rules::activate(&[(FACTORY, &EMBLEM)]);
    let mut g = scenario(p);
    let ally = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.create_emblem(p, FACTORY);
    let enemy = put(
        &mut g,
        p.other(),
        "Archetype of Imagination",
        Zone::Battlefield,
    );
    g.create_emblem(p, FACTORY);
    assert!(!g.keywords(ally).contains(Keywords::FLYING));
    assert_eq!(stats(&g, ally), (6, 6));
    g.remove_abilities_exact(
        &[g.object_ref(enemy)],
        g.object_ref(ally),
        p,
        AnimationDuration::EndOfTurn,
    );
    assert!(g.keywords(ally).contains(Keywords::FLYING));
    assert_eq!(stats(&g, ally), (6, 6));
}

#[test]
fn inclusive_bonus_checks_live_subtype_of_the_provider_and_changelings() {
    let p = Player::P0;
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &ELEMENTALS)]);
    let mut g = scenario(p);
    let source = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    let ally = put(&mut g, p, "Universal Automaton", Zone::Battlefield);
    spawn(&mut g, p.other(), Card::HillGiant, Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Air Elemental", Zone::Battlefield);
    let initial = stats(&g, source);
    let item = g.activation_packet(p, source, 0);
    g.add_creature_types(&item, Subject::Source, &["Elemental"]);
    let verify = |g: &Game, receives: bool| {
        let bonus = i128::from(receives);
        let indexed = g.characteristic_query().with_stat_provider_index();
        assert_eq!(stats(g, source), (initial.0 + bonus, initial.1 + bonus));
        assert_eq!(stats(g, ally), (1 + bonus, 1 + bonus));
        assert_eq!(stats(g, enemy), (5, 5));
        for id in [source, ally, enemy] {
            assert_eq!(indexed.stats(id), g.stats(id));
        }
    };
    verify(&g, true);
    g.remove_abilities_exact(
        &[g.object_ref(source)],
        g.object_ref(enemy),
        p.other(),
        AnimationDuration::EndOfTurn,
    );
    verify(&g, false);
}

#[test]
fn mixed_keyword_and_subtype_sources_share_work_with_a_keyword_reader() {
    let p = Player::P0;
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &OTHERS),
        (Card::from_name("Bear Cub").unwrap(), &ELEMENTALS),
        (FACTORY, &EMBLEM),
    ]);
    for (sources, recipients) in [(40, 171), (171, 40), (171, 171)] {
        let mut g = scenario(p);
        let reader = put(&mut g, p, "Frondland Felidar", Zone::Battlefield);
        let enemy = put(&mut g, p.other(), "Air Elemental", Zone::Battlefield);
        for _ in 0..sources {
            spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
            put(&mut g, p, "Bear Cub", Zone::Battlefield);
            g.create_emblem(p, FACTORY);
        }
        let army: Vec<_> = (0..recipients)
            .map(|_| put(&mut g, p, "Firefiend Elemental", Zone::Battlefield))
            .collect();
        let n = g.state.objects.len();
        Game::take_layered_stat_work();
        Game::limit_next_legality_check(360 * n);
        g.check_work(|| {
            let query = g.characteristic_query();
            for &id in &army {
                assert!(
                    query
                        .keywords(id)
                        .contains(Keywords::VIGILANCE.union(Keywords::FLYING))
                );
                assert_eq!(query.stats(id).power, 3 + 3 * sources as i128);
            }
            assert!(!query.keywords(enemy).contains(Keywords::VIGILANCE));
            assert_eq!(query.stats(enemy).power, 4);
        })
        .unwrap_or_else(|| {
            panic!("mixed grants repeated {sources} providers across {recipients} recipients")
        });
        let (visits, _) = Game::take_layered_stat_work();
        assert!(visits <= 3 * n, "{visits} provider visits for {n} objects");
        assert!(g.object_view(army[0]).grant_available(
            g.object_ref(reader),
            Card::from_name("Frondland Felidar").unwrap(),
            0,
            None,
        ));
    }
}

#[test]
fn a_keyword_reader_waits_only_for_providers_that_change_membership() {
    let p = Player::P0;
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &OTHERS)]);
    for before in [0, 1, 2, 171] {
        let mut g = scenario(p);
        let reader = put(&mut g, p, "Frondland Felidar", Zone::Battlefield);
        let ally = put(&mut g, p, "Youthful Knight", Zone::Battlefield);
        for _ in 0..before {
            spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
        }
        let unconditional = put(&mut g, p, "Phenax, God of Deception", Zone::Battlefield);
        for _ in before..171 {
            spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
        }
        let n = g.state.objects.len();
        Game::limit_next_legality_check(360 * n);
        let grants = g
            .check_work(|| g.object_view(ally).abilities.unwrap().grants)
            .unwrap_or_else(|| {
                panic!("activation reader revisited all providers with {before} earlier grants")
            });
        // The first vigilance grant misses itself. The second covers it,
        // so the reader with the earliest timestamp can now apply.
        let expected = if before < 2 {
            [unconditional, reader]
        } else {
            [reader, unconditional]
        };
        assert_eq!(
            grants
                .iter()
                .map(|row| row.grantor.card)
                .collect::<Vec<_>>(),
            expected
        );
    }
}

#[test]
fn keyword_readers_wait_for_the_first_new_member_of_each_subtype() {
    const MINOTAURS: CardRules = CardRules {
        effect: Effect::Creature(2, 3),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                OTHER_MINOTAURS,
                Keywords::VIGILANCE,
            ))],
        }],
        ..CardRules::EMPTY
    };
    const BEARS: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter::YOURS.with_subtype("Bear"),
                Keywords::VIGILANCE,
            ))],
        }],
        ..CardRules::EMPTY
    };
    let p = Player::P0;
    let source = Card::from_name("Ragemonger").unwrap();
    let _rules = fixture_rules::activate(&[(source, &MINOTAURS), (Card::HillGiant, &BEARS)]);
    for (early, distinct, prohibition) in [
        (1, false, false),
        (2, false, false),
        (2, true, false),
        (2, false, true),
        (2, true, true),
    ] {
        let mut g = scenario(p);
        let reader = put(&mut g, p, "Frondland Felidar", Zone::Battlefield);
        let ally = put(&mut g, p, "Universal Automaton", Zone::Battlefield);
        let bear = distinct.then(|| put(&mut g, p, "Bear Cub", Zone::Battlefield));
        for _ in 0..early {
            spawn(&mut g, p, source, Zone::Battlefield);
        }
        let other = put(&mut g, p, "Phenax, God of Deception", Zone::Battlefield);
        // Prohibitions require the full ordering path. On the additive path
        // many later copies must not cause repeated dependency scans.
        let total = if prohibition {
            put(
                &mut g,
                p.other(),
                "Archetype of Aggression",
                Zone::Battlefield,
            );
            3
        } else {
            171
        };
        for _ in early..total {
            spawn(&mut g, p, source, Zone::Battlefield);
        }
        let unrelated = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
        let n = g.state.objects.len();
        Game::limit_next_legality_check(360 * n);
        let grants = g
            .check_work(|| g.object_view(ally).abilities.unwrap().grants)
            .expect("watch each distinct subtype, not every provider");
        // The overlapping changeling qualifies early. A second lord is
        // needed to cover the first, and only a separate Bear can make
        // the later Bear grant change membership.
        let expected = if early == 1 || distinct {
            [other, reader]
        } else {
            [reader, other]
        };
        assert_eq!(
            grants
                .iter()
                .map(|row| row.grantor.card)
                .collect::<Vec<_>>(),
            expected,
            "early={early}, distinct={distinct}, prohibition={prohibition}"
        );
        if let Some(id) = bear {
            assert!(g.keywords(id).contains(Keywords::VIGILANCE));
        }
        assert!(!g.keywords(unrelated).contains(Keywords::VIGILANCE));
    }
}

#[test]
fn a_counter_keyword_delays_only_readers_with_newly_qualified_recipients() {
    const COUNTED: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::CounterKeywords(CounterGrant {
                other: true,
                own_turn: true,
                ..CounterGrant::plus_one(Keywords::VIGILANCE)
            })],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &COUNTED)]);
    let p = Player::P1;
    for count_first in [false, true] {
        let mut g = scenario(p);
        let reader = put(&mut g, p, "Frondland Felidar", Zone::Battlefield);
        let ally = put(&mut g, p, "Youthful Knight", Zone::Battlefield);
        let first = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
        let other = put(&mut g, p, "Phenax, God of Deception", Zone::Battlefield);
        spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
        g.add_counter(ally, CounterKind::PlusOne, 1);
        if count_first {
            g.add_counter(first, CounterKind::PlusOne, 1);
        }
        let grants = |g: &Game| {
            g.object_view(ally)
                .abilities
                .unwrap()
                .grants
                .into_iter()
                .map(|grant| grant.grantor.card)
                .collect::<Vec<_>>()
        };
        // Only a counter on the first source makes the second grant relevant.
        assert_eq!(
            grants(&g),
            if count_first {
                [other, reader]
            } else {
                [reader, other]
            }
        );
        g.state.active = p.other();
        assert_eq!(grants(&g), [other]);
    }
}
