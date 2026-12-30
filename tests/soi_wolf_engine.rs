//! Live Wolf and Werewolf unions in layers, target acquisition and damage.
use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const WOLF: Card = Card::from_catalogue_id(5412);
const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledTypeTargetedByInstantSorcery(&[
            CreatureType::printed("Wolf"),
            CreatureType::printed("Werewolf"),
        ]),
        &[Instruction::create_tokens(WOLF, 1)],
    )],
    ..CardRules::EMPTY
};

const CREATURE: TargetSpec = TargetSpec::one(TargetRule::CREATURE);
const TWO_TARGETS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[CREATURE, CREATURE]),
        &[Instruction::draw(1)],
    ),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}
fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}
fn place_triggers(game: &mut Game) {
    for _ in 0..4 {
        if !matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            return;
        }
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
    panic!("unexpected trigger count");
}
fn wolves(game: &Game, player: Player) -> usize {
    game.controlled_token_ids(player)
        .filter(|&id| game.object_view(id).card == WOLF)
        .count()
}

#[test]
fn instant_or_sorcery_observer_counts_distinct_controlled_targets_of_either_type() {
    let observer = named("Ferocious Pup");
    let _rules = fixture_rules::activate(&[
        (observer, &OBSERVER),
        (named("Opt"), &TWO_TARGETS),
        (Card::Divination, &TWO_TARGETS),
    ]);
    let p = Player::P1;
    let mut start = scenario(p);
    let wolf = spawn(&mut start, p, observer, Zone::Battlefield);
    let werewolf = put(&mut start, p, "Kessig Prowler", Zone::Battlefield);
    let both = put(&mut start, p, "Universal Automaton", Zone::Battlefield);
    let bear = put(&mut start, p, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut start, p.other(), "Kessig Prowler", Zone::Battlefield);
    assert!(start.has_subtype(both, "Wolf") && start.has_subtype(both, "Werewolf"));
    for (caster, spell, first, second, expected) in [
        (p, "Divination", wolf, werewolf, 2),
        (p.other(), "Opt", both, both, 1),
        (p.other(), "Opt", both, werewolf, 2),
        (p, "Opt", bear, foe, 0),
    ] {
        let mut game = start.clone();
        if caster != p {
            act(&mut game, Action::Pass);
        }
        let spell = put(&mut game, caster, spell, Zone::Hand);
        announce(
            &mut game,
            spell,
            &[Target::Card(first), Target::Card(second)],
        );
        place_triggers(&mut game);
        assert_eq!(game.state.stack.len(), 1 + expected);
        settle(&mut game);
        assert_eq!(wolves(&game, p), expected);
        assert_eq!(wolves(&game, p.other()), 0);
    }
}

#[test]
fn one_target_can_match_both_types_once_for_each_live_observer() {
    let observer = named("Ferocious Pup");
    let _rules = fixture_rules::activate(&[(observer, &OBSERVER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    for owner in [p, p, p.other()] {
        spawn(&mut game, owner, observer, Zone::Battlefield);
    }
    let both = put(&mut game, p, "Universal Automaton", Zone::Battlefield);
    let spell = put(&mut game, p.other(), "Shock", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, spell, Some(Target::Card(both)));
    place_triggers(&mut game);
    assert_eq!(game.state.stack.len(), 3);
    settle(&mut game);
    assert_eq!(game.object_view(both).zone, Zone::Graveyard);
    assert_eq!(wolves(&game, p), 2);
    assert_eq!(wolves(&game, p.other()), 0);
}

#[test]
fn auras_and_equipment_abilities_do_not_trigger_the_instant_or_sorcery_observer() {
    let observer = named("Ferocious Pup");
    let _rules = fixture_rules::activate(&[(observer, &OBSERVER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let wolf = spawn(&mut game, p, observer, Zone::Battlefield);
    let aura = put(&mut game, p, "Pacifism", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(wolf)));
    settle(&mut game);
    assert_eq!(wolves(&game, p), 0);
    let equipment = put(&mut game, p, "Swiftfoot Boots", Zone::Battlefield);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: equipment,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(wolf),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(wolves(&game, p), 0);
}

#[test]
fn copies_acquire_final_bindings_and_retargets_report_only_new_ones() {
    const COPY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::SPELL)),
            &[Instruction::CopyTargetSpell {
                group: 0,
                retarget: true,
                exceptions: CopyExceptions::NONE,
            }],
        ),
        ..CardRules::EMPTY
    };
    const CHANGE: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::InstantSorcery,
                ordinal: None,
            },
            &[Instruction::ChangeCastSpellTargets],
        )],
        ..CardRules::EMPTY
    };
    let observer = named("Ferocious Pup");
    let _rules = fixture_rules::activate(&[
        (observer, &OBSERVER),
        (named("Opt"), &TWO_TARGETS),
        (Card::Shock, &COPY),
        (Card::HillGiant, &CHANGE),
    ]);
    let p = Player::P0;
    for copy in [true, false] {
        let mut game = scenario(p);
        let wolf = spawn(&mut game, p, observer, Zone::Battlefield);
        let werewolf = put(&mut game, p, "Kessig Prowler", Zone::Battlefield);
        let spell = put(&mut game, p, "Opt", Zone::Hand);
        if !copy {
            spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
        }
        announce(&mut game, spell, &[Target::Card(wolf), Target::Card(wolf)]);
        if copy {
            pass_pair(&mut game);
            assert_eq!(wolves(&game, p), 1);
            let copier = put(&mut game, p, "Shock", Zone::Hand);
            cast(&mut game, copier, Some(Target::Spell(spell)));
        } else {
            let id = game
                .state
                .ordering_triggers
                .iter()
                .find(|t| t.source.is_some_and(|s| s.id == wolf))
                .unwrap()
                .id;
            act(&mut game, Action::PutTrigger { id });
            place_triggers(&mut game);
        }
        pass_pair(&mut game);
        assert!(matches!(game.state.pending, Pending::Retarget { .. }));
        let checkpoint = game.snapshot();
        let mut unchanged = game.clone();
        act(&mut unchanged, Action::FinishStackTargets);
        place_triggers(&mut unchanged);
        settle(&mut unchanged);
        assert_eq!(wolves(&unchanged, p), if copy { 2 } else { 1 });

        act(
            &mut game,
            Action::SetStackTarget {
                index: 1,
                target: Target::Card(werewolf),
            },
        );
        let finish = Action::FinishStackTargets;
        let index = game
            .legal_actions()
            .iter()
            .position(|a| a == &finish)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(p, game.revision(), index).unwrap();
        act(&mut game, finish);
        assert_eq!(indexed.snapshot(), game.snapshot());
        place_triggers(&mut game);
        settle(&mut game);
        assert_eq!(wolves(&game, p), if copy { 3 } else { 2 });
        game.restore(&checkpoint).unwrap();
        assert!(matches!(game.state.pending, Pending::Retarget { .. }));
    }
}

#[test]
fn wolf_union_applies_one_anthem_and_each_live_power_once() {
    const ANTHEM: CardRules = CardRules {
        effect: Effect::Permanent,
        keywords: Keywords::FLASH,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::ControlledSubtypeUnionKeywords {
                    subtypes: &["Wolf", "Werewolf"],
                    creature_only: true,
                    other: false,
                    legendary: false,
                    keywords: Keywords::TRAMPLE,
                },
                StaticAbilityFragment::CreatureGroupBonus {
                    filters: &[
                        CreatureFilter::YOURS.with_subtype("Wolf"),
                        CreatureFilter::YOURS.with_subtype("Werewolf"),
                    ],
                    stats: Stats {
                        power: 1,
                        toughness: 1,
                    },
                },
            ],
        }],
        ..CardRules::EMPTY
    };
    const HUNT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::OPPOSING_CREATURE)),
            &[Instruction::PermanentsDealPowerDamage {
                filters: &[
                    BattlefieldFilter {
                        subtype: Some("Wolf"),
                        ..BattlefieldFilter::YOUR_CREATURE
                    },
                    BattlefieldFilter {
                        subtype: Some("Werewolf"),
                        ..BattlefieldFilter::YOUR_CREATURE
                    },
                ],
                exclude_source: false,
            }],
        ),
        ..CardRules::EMPTY
    };
    let enchantment = named("Omen of the Sea");
    let _rules = fixture_rules::activate(&[(enchantment, &ANTHEM), (Card::Shock, &HUNT)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let target = put(&mut game, p.other(), "Colossal Dreadmaw", Zone::Battlefield);
    let enemy = put(
        &mut game,
        p.other(),
        "Universal Automaton",
        Zone::Battlefield,
    );
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let spell = spawn(&mut game, p, Card::Shock, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(target)));
    settle(&mut game);
    assert_eq!(game.object_view(target).damage, 0);
    let both = put(&mut game, p, "Universal Automaton", Zone::Battlefield);
    let werewolf = put(&mut game, p, "Kessig Prowler", Zone::Battlefield);
    let spell = spawn(&mut game, p, Card::Shock, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(target)));
    let anthem = spawn(&mut game, p, enchantment, Zone::Hand);
    cast(&mut game, anthem, None);
    settle(&mut game);
    assert_eq!(stats(&game, both), (2, 2));
    assert_eq!(stats(&game, werewolf), (3, 2));
    assert_eq!(stats(&game, enemy), (1, 1));
    assert_eq!(stats(&game, bear), (2, 2));
    for id in [both, werewolf] {
        assert!(game.object_view(id).keywords.contains(Keywords::TRAMPLE));
        assert_eq!(game.object_view(id).damage, 0);
    }
    assert!(!game.object_view(enemy).keywords.contains(Keywords::TRAMPLE));
    assert_eq!(game.object_view(target).damage, 5);
}
