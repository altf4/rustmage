//! Live subtype grants, dependencies between keyword effects, and combat options.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const GRANT: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::VIGILANCE,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Creature),
        program: &[Instruction::Tap],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledCreatureKeywordActivation {
            keyword: Keywords::VIGILANCE,
            ability: 0,
        }],
    }],
    ..CardRules::EMPTY
};
const FILTER: CreatureFilter = CreatureFilter {
    relation: 0,
    other: true,
    subtype: Some("Human"),
    keyword: Keywords::NONE,
    attacking: false,
    tokens: None,
    artifact: false,
};
const LORD: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::ControlledSubtypeUnionKeywords {
                    subtypes: &["Human", "Warrior", "Bear"],
                    creature_only: true,
                    other: true,
                    legendary: false,
                    keywords: Keywords::VIGILANCE,
                },
                StaticAbilityFragment::CreatureGroupBonus {
                    filters: &[
                        FILTER,
                        CreatureFilter {
                            subtype: Some("Warrior"),
                            ..FILTER
                        },
                        CreatureFilter {
                            subtype: Some("Bear"),
                            ..FILTER
                        },
                    ],
                    stats: Stats {
                        power: 1,
                        toughness: 1,
                    },
                },
            ],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ControlledSubtypeUnionKeywords {
                subtypes: &["Human"],
                creature_only: false,
                other: false,
                legendary: true,
                keywords: Keywords::INDESTRUCTIBLE,
            }],
        },
    ],
    ..CardRules::EMPTY
};
const SCALE: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::OtherControlledCreatureKeywordCount(Keywords::FLYING),
    stats: Stats {
        power: 1,
        toughness: 1,
    },
};
const FLYER: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, SCALE)],
    }],
    extras: &CardExtras {
        scaling_modifiers: &[SCALE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const BYPASS: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledCreatureKeywordGrant {
            keyword: Keywords::TRAMPLE,
            grant: Keywords::ASSIGN_AS_UNBLOCKED,
        }],
    }],
    ..CardRules::EMPTY
};
const COMBAT_AURA: AuraSpec = AuraSpec {
    kinds: 1,
    relation: -1,
    bonus: EquipmentSpec {
        stats: Stats {
            power: 0,
            toughness: 0,
        },
        keywords: Keywords::NONE,
    },
};
const AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(COMBAT_AURA),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachmentCombatToughnessWithKeyword(
            Keywords::VIGILANCE,
        )],
    }],
    extras: &CardExtras {
        aura: Some(COMBAT_AURA),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const LARGE: CardRules = CardRules {
    effect: Effect::Creature(6, 3),
    ..CardRules::EMPTY
};
const DAMAGE_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Creatures {
                filter: CreatureFilter {
                    other: false,
                    keyword: Keywords::TRAMPLE,
                    subtype: None,
                    ..FILTER
                },
                qualification: DamageQualification::Any,
            },
            combat_only: true,
            opponent_only: false,
            one_or_more: true,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::DamageEventAmount,
        )],
    }],
    ..CardRules::EMPTY
};
fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn attack(g: &mut Game, attackers: &[CardId]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
    passes(g);
}

#[test]
fn delayed_grant_requires_the_live_keyword_including_a_newer_anthem_or_counter() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &GRANT), (Card::GrizzlyBears, &LORD)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let provider = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let recipient = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let grantor = g.object_ref(provider);
    let activation = |source| Action::AnnounceCreatureGrant {
        source,
        grantor,
        ability: 0,
    };
    let recipient_ref = g.object_ref(recipient);
    let enemy_ref = g.object_ref(enemy);
    assert!(g.legal_actions().contains(&activation(grantor)));
    reject(&mut g, activation(recipient_ref));
    let lord = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    assert!(g.legal_actions().contains(&activation(recipient_ref)));
    reject(&mut g, activation(enemy_ref));
    assert_eq!(stats(&g, recipient), (3, 3));
    assert_eq!(stats(&g, lord), (2, 2));
    assert!(!g.object_view(lord).keywords.contains(Keywords::VIGILANCE));
    g.move_object(lord, Zone::Exile);
    reject(&mut g, activation(recipient_ref));
    g.add_counter(recipient, CounterKind::Vigilance, 1);
    g.state.objects[recipient as usize].summoning_sick = true;
    reject(&mut g, activation(recipient_ref));
    g.state.objects[recipient as usize].summoning_sick = false;
    act(&mut g, activation(recipient_ref));
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    pay(&mut g);
    assert!(g.object_view(recipient).tapped);
    g.pay_counters(recipient, &Counters::of(CounterKind::Vigilance, 1));
    g.move_object(provider, Zone::Graveyard);
    settle(&mut g);
    assert!(g.object_view(enemy).tapped);
}

#[test]
fn legendary_and_subtype_filters_apply_once_to_a_matching_multitype_permanent() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &LORD)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let hero = put(&mut g, p, "Alesha, Who Laughs at Fate", Zone::Battlefield);
    let foreign = put(
        &mut g,
        p.other(),
        "Alesha, Who Laughs at Fate",
        Zone::Battlefield,
    );
    let plain = put(&mut g, p, "Coppercoat Vanguard", Zone::Battlefield);
    let before = stats(&g, hero);
    let provider = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let both = Keywords::INDESTRUCTIBLE.union(Keywords::VIGILANCE);
    assert_eq!(stats(&g, hero), (before.0 + 1, before.1 + 1));
    assert!(g.object_view(hero).keywords.contains(both));
    assert!(
        !g.object_view(foreign)
            .keywords
            .contains(Keywords::VIGILANCE)
    );
    assert!(
        !g.object_view(plain)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    g.move_object(provider, Zone::Hand);
    assert!(
        !g.object_view(hero)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
}

#[test]
fn scale_counts_only_other_controlled_flyers_and_tracks_their_abilities() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &FLYER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let flyer = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&g, flyer), (1, 1));
    g.add_counter(bear, CounterKind::Flying, 2);
    assert_eq!(stats(&g, flyer), (2, 2));
    let token = g.create_token_batch_capture(p, Card::DrakeToken, 1, false, None, true)[0];
    assert_eq!(stats(&g, flyer), (3, 3));
    g.remove_all_counters(bear);
    assert_eq!(stats(&g, flyer), (2, 2));
    g.move_object(token.card, Zone::Graveyard);
    assert_eq!(stats(&g, flyer), (1, 1));
}

#[test]
fn vigilance_assignment_uses_lower_toughness_without_changing_actual_power() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &LARGE),
        (Card::from_name("Dead Weight").unwrap(), &AURA),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let aura = put(&mut g, p, "Dead Weight", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(attacker)));
    settle(&mut g);
    assert_eq!(
        g.combat_assignment_amount(attacker, g.keywords(attacker)),
        6
    );
    g.add_counter(attacker, CounterKind::Vigilance, 1);
    assert_eq!(
        g.combat_assignment_amount(attacker, g.keywords(attacker)),
        3
    );
    assert_eq!(stats(&g, attacker), (6, 3));
    let mut lost = g.clone();
    lost.pay_counters(attacker, &Counters::of(CounterKind::Vigilance, 1));
    assert_eq!(
        lost.combat_assignment_amount(attacker, lost.keywords(attacker)),
        6
    );
    attack(&mut g, &[attacker]);
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!(g.state.players[1].life, 17);
}

#[test]
fn trample_grants_an_optional_assignment_before_ordinary_lethal_amounts() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &BYPASS)]);
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let attacker = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    assert!(!g.may_assign_combat_damage_as_unblocked(attacker));
    g.add_counter(attacker, CounterKind::Trample, 1);
    attack(&mut g, &[attacker]);
    act(&mut g, Action::Block { attacker, blocker });
    act(&mut g, Action::FinishBlockers);
    let mut lost = g.clone();
    lost.remove_all_counters(attacker);
    assert!(!lost.may_assign_combat_damage_as_unblocked(attacker));
    passes(&mut g);
    let source = g.object_ref(attacker);
    let mut normal = g.clone();
    act(
        &mut normal,
        Action::ChooseDamageAsUnblocked {
            source,
            accept: false,
        },
    );
    if normal.state.pending == Pending::Damage {
        act(
            &mut normal,
            Action::AssignDamage {
                target: Target::Card(blocker),
                amount: 2,
            },
        );
    }
    assert_eq!(normal.state.players[0].life, 20);
    assert_eq!(normal.object_view(blocker).zone, Zone::Graveyard);
    act(
        &mut g,
        Action::ChooseDamageAsUnblocked {
            source,
            accept: true,
        },
    );
    assert_eq!(g.state.players[0].life, 18);
    assert_eq!(g.object_view(blocker).zone, Zone::Battlefield);
    assert_eq!(g.object_view(blocker).damage, 0);
}

#[test]
fn combat_damage_cohort_sums_only_matching_sources_for_one_player() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &DAMAGE_OBSERVER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let provider = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let unrelated = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    for id in [provider, other] {
        g.add_counter(id, CounterKind::Trample, 1);
    }
    attack(&mut g, &[provider, other, unrelated]);
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!(g.state.players[1].life, 13);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 25);
}
