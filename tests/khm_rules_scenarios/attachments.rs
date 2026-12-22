use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, object, one};
use rustmage_core::engine::ability_evaluation::GrantedStaticRule;
use rustmage_core::engine::characteristic_query::CharacteristicQuery;
use rustmage_core::engine::funding::{FundingGoal, FundingState};
use rustmage_core::{cards::*, engine::*};

const EMPTY_BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 0,
        toughness: 0,
    },
    keywords: Keywords::NONE,
};
const FLYING_BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 1,
        toughness: 1,
    },
    keywords: Keywords::FLYING,
};
const ENCHANT: AuraSpec = AuraSpec {
    kinds: 0,
    relation: -1,
    bonus: EMPTY_BONUS,
};
const fn aura(groups: &'static [StaticAbilityGroup]) -> CardRules {
    CardRules {
        effect: Effect::Aura(one(object(0))),
        aura: Some(ENCHANT),
        static_groups: groups,
        ..CardRules::EMPTY
    }
}
const RUNE: CardRules = aura(&[
    StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentConditionalBonus {
            condition: StatValue::AttachedPermanentIsCreature,
            bonus: FLYING_BONUS,
        }],
    },
    StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::EnchantedEquipmentGrantsBonus(
            FLYING_BONUS,
        )],
    },
]);
const BLANK: CardRules = aura(&[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::RemoveAttachedAbilities],
}]);
const NO_FLYING: CardRules = aura(&[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::RemoveAttachedKeywords(
        Keywords::FLYING,
    )],
}]);
const EQUIP: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    cycling: false,
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost {
        generic: 1,
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: one(TargetRule::creature_you_control()),
    program: &[Instruction::AttachSource],
    sorcery: true,
    once_per_turn: false,
};
const GEAR: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[EQUIP],
    ..CardRules::EMPTY
};
const WINGS: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[EQUIP],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedSubtype("Bird"),
            StaticAbilityFragment::AttachmentKeywords(Keywords::FLYING),
            StaticAbilityFragment::AttachmentStats(Stats {
                power: 1,
                toughness: 0,
            }),
        ],
    }],
    extras: &CardExtras {
        equipment: Some(EquipmentSpec {
            stats: Stats {
                power: 1,
                toughness: 0,
            },
            keywords: Keywords::FLYING,
        }),
        attached_subtype: Some("Bird"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const BLOCKED: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::EquippedCreatureBecomesBlocked,
    targets: TargetPlan::NONE,
    program: &[Instruction::EventObjectDamagePlayers(
        PlayerSet::EventPlayer,
        1,
    )],
};
const HELM: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[EQUIP],
    triggers: &[BLOCKED],
    ..CardRules::EMPTY
};
const CREATURE_HELM: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[BLOCKED],
    ..CardRules::EMPTY
};
fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}
fn enchant(g: &mut Game, name: &str, target: CardId) -> CardId {
    let source = put(g, g.state.active, name, Zone::Hand);
    cast(g, source, Some(Target::Card(target)));
    settle(g);
    assert_eq!(
        g.object_view(source).attached_to,
        Some(g.object_ref(target))
    );
    source
}
fn equip(g: &mut Game, source: CardId, target: CardId) {
    act(
        g,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        g,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    pay(g);
    settle(g);
    assert_eq!(
        g.object_view(source).attached_to,
        Some(g.object_ref(target))
    );
}
fn assert_creature(g: &Game, id: CardId, expected: (i128, i128), flying: bool) {
    assert_eq!(stats(g, id), expected);
    assert_eq!(
        g.object_view(id).keywords.contains(Keywords::FLYING),
        flying
    );
}

#[test]
fn repeated_rune_bonuses_cost_one_lookup_per_recipient() {
    let _rules = fixture_rules::activate(&[
        (card("Combat Research"), &RUNE),
        (card("Kor Halberd"), &GEAR),
    ]);
    for n in [4, 24] {
        let p = Player::P0;
        let mut game = scenario(p);
        let bear = put(&mut game, p, "Bear Cub", Zone::Battlefield);
        let giant = put(&mut game, p, "Hill Giant", Zone::Battlefield);
        let gear = put(&mut game, p, "Kor Halberd", Zone::Battlefield);
        equip(&mut game, gear, giant);
        for _ in 0..n {
            let rune = put(&mut game, p, "Combat Research", Zone::Battlefield);
            game.state.objects[rune as usize].attached_to = Some(game.object_ref(gear));
        }
        let layers = ability_evaluation::evaluate_abilities(&game);
        let bonus = |id| layers.equipped_creature_bonus(id);
        let total = Stats {
            power: n,
            toughness: n,
        };
        assert_eq!(bonus(giant), total);
        Game::limit_next_legality_check(0);
        assert!(game.check_work(|| bonus(giant)).is_none());
        Game::limit_next_legality_check(2);
        assert_eq!(
            game.check_work(|| (bonus(bear), bonus(giant))),
            Some((Stats::default(), total))
        );
        let before = game.snapshot();
        let move_gear = Action::AnnounceActivate {
            card: gear,
            ability: 0,
            counter_payment: Counters::default(),
        };
        assert_eq!(
            game.check_work(|| game.visit_requested_actions(Some(&move_gear), |a| a == move_gear)),
            Some(true),
            "moving Equipment with {n} Runes"
        );
        equip(&mut game, gear, bear);
        let moved = ability_evaluation::evaluate_abilities(&game);
        assert_eq!(moved.equipped_creature_bonus(giant), Stats::default());
        assert_eq!(moved.equipped_creature_bonus(bear), total);
        game.restore(&before).unwrap();
        assert_eq!(
            ability_evaluation::evaluate_abilities(&game).equipped_creature_bonus(giant),
            total
        );
    }
}

#[test]
fn an_enchantment_applies_independently_to_a_creature_and_to_an_equipment_ability() {
    let rune_card = card("Combat Research");
    let _rules = fixture_rules::activate(&[(rune_card, &RUNE), (card("Kor Halberd"), &GEAR)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let giant = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let gear = put(&mut g, p, "Kor Halberd", Zone::Battlefield);
    let land = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    enchant(&mut g, "Combat Research", land);
    assert!(!g.object_view(land).keywords.contains(Keywords::FLYING));
    let direct = enchant(&mut g, "Combat Research", bear);
    let rune = enchant(&mut g, "Combat Research", gear);
    assert!(g.object_view(gear).static_grant_available(
        g.object_ref(rune),
        rune_card,
        GrantedStaticRule::EquippedCreatureBonus
    ));
    assert!(!g.object_view(gear).keywords.contains(Keywords::FLYING));
    assert_creature(&g, bear, (3, 3), true);
    equip(&mut g, gear, bear);
    assert_creature(&g, bear, (4, 4), true);
    equip(&mut g, gear, giant);
    assert_creature(&g, bear, (3, 3), true);
    assert_creature(&g, giant, (4, 4), true);
    let mut stolen = g.clone();
    stolen.change_controller(stolen.object_ref(giant), p.other());
    assert_creature(&stolen, giant, (4, 4), true);
    stolen.change_controller(stolen.object_ref(rune), p.other());
    assert_creature(&stolen, giant, (4, 4), true);

    let saved = g.snapshot();
    let goal = FundingGoal {
        actor: p,
        required: [0; 6],
        generic: 0,
        reserve: None,
        source: None,
    };
    let projected = FundingState::from_game(&g, &goal);
    let before = CharacteristicQuery::in_world(&projected);
    assert_eq!(before.stats(giant).power, 4);
    assert!(before.keywords(giant).contains(Keywords::FLYING));
    for id in [rune, gear] {
        assert!(
            projected.cost_departures(&[g.object_ref(id)], Zone::Graveyard, &mut |world| {
                let after = CharacteristicQuery::in_world(world);
                assert_eq!(after.stats(giant).power, 3);
                assert!(!after.keywords(giant).contains(Keywords::FLYING));
                assert_eq!(after.stats(bear).power, 3);
                true
            })
        );
    }
    assert_eq!(g.snapshot(), saved);
    let destroy = put(&mut g, p, "Disenchant", Zone::Hand);
    cast(&mut g, destroy, Some(Target::Card(direct)));
    settle(&mut g);
    assert_creature(&g, bear, (2, 2), false);
    assert_creature(&g, giant, (4, 4), true);
}

#[test]
fn reconfiguring_a_creature_equipment_switches_between_both_attachment_paths() {
    let _rules = fixture_rules::activate(&[(card("Combat Research"), &RUNE)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let sling = put(&mut g, p, "Simian Sling", Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    enchant(&mut g, "Combat Research", sling);
    assert_creature(&g, sling, (2, 2), true);
    equip(&mut g, sling, bear);
    assert_eq!(g.object_view(sling).kinds, 16);
    assert!(!g.object_view(sling).keywords.contains(Keywords::FLYING));
    assert_creature(&g, bear, (4, 4), true);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: sling,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(sling).kinds, 17);
    assert_creature(&g, sling, (2, 2), true);
    assert_creature(&g, bear, (2, 2), false);
}

#[test]
fn equipment_ability_loss_and_acquisition_follow_their_own_timestamps() {
    let rune_card = card("Combat Research");
    let _rules = fixture_rules::activate(&[
        (rune_card, &RUNE),
        (card("Kor Halberd"), &GEAR),
        (card("Witness Protection"), &BLANK),
        (card("Stasis Field"), &NO_FLYING),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let giant = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let gear = put(&mut g, p, "Kor Halberd", Zone::Battlefield);
    equip(&mut g, gear, bear);
    let mut blank_first = g.clone();
    enchant(&mut blank_first, "Witness Protection", gear);
    assert!(!blank_first.object_view(gear).printed_abilities_available());
    enchant(&mut blank_first, "Combat Research", gear);
    assert_creature(&blank_first, bear, (3, 3), true);
    let rune = enchant(&mut g, "Combat Research", gear);
    let mut blank_gear = g.clone();
    let blank = enchant(&mut blank_gear, "Witness Protection", gear);
    assert!(!blank_gear.object_view(gear).static_grant_available(
        blank_gear.object_ref(rune),
        rune_card,
        GrantedStaticRule::EquippedCreatureBonus
    ));
    assert_creature(&blank_gear, bear, (2, 2), false);
    let removal = put(&mut blank_gear, p, "Disenchant", Zone::Hand);
    cast(&mut blank_gear, removal, Some(Target::Card(blank)));
    settle(&mut blank_gear);
    assert_creature(&blank_gear, bear, (3, 3), true);
    let mut blank_aura = g.clone();
    let blank = put(&mut blank_aura, p, "Witness Protection", Zone::Hand);
    cast(&mut blank_aura, blank, Some(Target::Card(rune)));
    settle(&mut blank_aura);
    // Losing enchant makes the Rune an illegally attached Aura. Its departure
    // then leaves the ability-removing Aura unattached in the next SBA check.
    assert_eq!(blank_aura.object_view(rune).zone, Zone::Graveyard);
    assert_eq!(blank_aura.object_view(blank).zone, Zone::Graveyard);
    assert_eq!(
        blank_aura.object_view(gear).attached_to,
        Some(blank_aura.object_ref(bear))
    );
    assert_creature(&blank_aura, bear, (2, 2), false);
    enchant(&mut g, "Stasis Field", bear);
    assert_creature(&g, bear, (3, 3), false);
    equip(&mut g, gear, giant);
    assert_creature(&g, bear, (2, 2), false);
    equip(&mut g, gear, bear);
    assert_creature(&g, bear, (3, 3), true);
}

#[test]
fn an_equipment_adds_bird_without_erasing_the_bearers_subtypes() {
    let _rules = fixture_rules::activate(&[(card("Kor Halberd"), &WINGS)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let gear = put(&mut g, p, "Kor Halberd", Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let giant = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: gear,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(foreign),
        },
    );
    let choice = Action::ChooseTarget {
        target: Target::Card(bear),
    };
    let saved = g.snapshot();
    let mut indexed = g.clone();
    let index = g
        .legal_actions()
        .iter()
        .position(|action| action == &choice)
        .unwrap();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut g, choice);
    assert_eq!(g.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.snapshot(), saved);
    pay(&mut g);
    settle(&mut g);
    assert!(g.has_subtype(bear, "Bear") && g.has_subtype(bear, "Bird"));
    assert_creature(&g, bear, (3, 2), true);
    equip(&mut g, gear, giant);
    assert!(g.has_subtype(bear, "Bear") && !g.has_subtype(bear, "Bird"));
    assert!(g.has_subtype(giant, "Giant") && g.has_subtype(giant, "Bird"));
    assert_creature(&g, bear, (2, 2), false);
    assert_creature(&g, giant, (4, 3), true);
}

fn block(g: &mut Game, attacker: CardId, blockers: &[CardId]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(g, Action::Attack { card: attacker });
    act(g, Action::FinishAttackers);
    act(g, Action::Pass);
    act(g, Action::Pass);
    for &blocker in blockers {
        act(g, Action::Block { blocker, attacker });
    }
    act(g, Action::FinishBlockers);
}

#[test]
fn only_the_equipped_attacker_triggers_once_and_remains_the_damage_source() {
    let _rules = fixture_rules::activate(&[
        (card("Kor Halberd"), &HELM),
        (card("Simian Sling"), &CREATURE_HELM),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let first = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let second = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let unattached = put(&mut g, p, "Simian Sling", Zone::Battlefield);
    let mut self_attack = g.clone();
    block(&mut self_attack, unattached, &[first]);
    assert!(self_attack.state.stack.is_empty());
    let helm = put(&mut g, p, "Kor Halberd", Zone::Battlefield);
    equip(&mut g, helm, attacker);
    g.change_controller(g.object_ref(helm), p.other());
    block(&mut g, attacker, &[first, second]);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.stack[0].controller, p.other());
    g.grant_keyword_effects(&[attacker], g.object_ref(attacker), Keywords::LIFELINK);
    g.move_object(attacker, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.observe(p).players[p.index()].life, 21);
    assert_eq!(g.observe(p).players[p.other().index()].life, 19);
}

const BASE_POWER: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::Attached,
    condition: None,
    power: Some(LiveStatValue::Fixed(0)),
    toughness: None,
    bonus_power: 0,
    bonus_toughness: 0,
    keywords: Keywords::NONE,
    cannot_block_subtype: None,
};
const UPKEEP_AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec {
        kinds: 1,
        ..ENCHANT
    }),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Base,
            fragments: &[StaticAbilityFragment::LiveBase(0, BASE_POWER)],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentTrigger(0)],
        },
    ],
    extras: &CardExtras {
        live_static_effects: &[BASE_POWER],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::MaySacrificeOrLoseLife {
            players: PlayerSet::Controller,
            life: 1,
            filter: SacrificeFilter {
                source_only: true,
                keywords: Keywords::NONE,
                kinds: 0,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
        }],
    }],
    ..CardRules::EMPTY
};
const SET_BASE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::SetBaseStatsPermanent {
            subject: Subject::Targets,
            power: Some(5),
            toughness: Some(7),
        }],
    ),
    ..CardRules::EMPTY
};
const PLAIN_AURA: CardRules = aura(&[]);
const ATTACHED_STRIKE: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::EnchantedOrEquippedCreaturesYouControl { tokens: None },
    power: None,
    keywords: Keywords::DOUBLE_STRIKE,
    ..BASE_POWER
};
const ATTACHED_TOKEN: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::EnchantedOrEquippedCreaturesYouControl { tokens: Some(true) },
    power: None,
    bonus_power: 1,
    bonus_toughness: 1,
    ..BASE_POWER
};
const ATTACHMENT_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::LiveKeywords(0, ATTACHED_STRIKE)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::LiveBonus(1, ATTACHED_TOKEN)],
        },
    ],
    extras: &CardExtras {
        live_static_effects: &[ATTACHED_STRIKE, ATTACHED_TOKEN],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: 1,
            relation: CastRelation::You,
            subject: DepartureSubject::EnchantedOrEquipped { other: true },
            nontoken: true,
            destinations: &[Zone::Graveyard],
            ..DepartureRule::ANY
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnEventCardToHand],
    }],
    ..CardRules::EMPTY
};
const HOST_DEPARTURE_AURA: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            subject: DepartureSubject::AttachedToSource,
            ..DepartureRule::ANY
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..aura(&[])
};
const SWEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: object(0),
            min: 1,
            max: 8,
        }),
        &[Instruction::DestroyAllTargets],
    ),
    ..CardRules::EMPTY
};
const OBSERVE_TAP: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::SourceEnchantedOrEquipped,
            event: &TriggerCondition::SelfBecomesTapped,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card::DrakeToken,
            amount: 1,
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
const TAP: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Creature), &[Instruction::Tap]),
    ..CardRules::EMPTY
};

#[test]
fn an_aura_observes_only_its_own_creatures_departure_to_any_zone() {
    let _rules = fixture_rules::activate(&[(card("Witness Protection"), &HOST_DEPARTURE_AURA)]);
    let p = Player::P0;
    let q = p.other();
    let mut root = scenario(p);
    let host = put(&mut root, q, "Grizzly Bears", Zone::Battlefield);
    let unrelated = put(&mut root, q, "Bear Cub", Zone::Battlefield);
    let observer = enchant(&mut root, "Witness Protection", host);
    let reference = root.object_ref(observer);
    enchant(&mut root, "Pacifism", unrelated);

    let mut detached = root.clone();
    detached.move_object(observer, Zone::Exile);
    detached.move_object(host, Zone::Hand);
    detached.prepare_triggers();
    settle(&mut detached);
    assert_eq!(detached.state.players[p.index()].life, 20);

    let mut different_host = root.clone();
    different_host.move_object(unrelated, Zone::Graveyard);
    different_host.prepare_triggers();
    settle(&mut different_host);
    assert_eq!(different_host.state.players[p.index()].life, 20);

    for destination in [Zone::Graveyard, Zone::Hand, Zone::Exile] {
        let mut game = root.clone();
        if destination == Zone::Exile {
            let departures = game.move_objects_raw(&[observer, host, unrelated], destination);
            game.finish_zone_events(&departures, &[]);
        } else {
            if destination == Zone::Hand {
                let exact = game.object_ref(host);
                game.state.objects[host as usize].card = Card::Forest;
                game.set_copy_recipe(exact, CopyRecipe::new(Card::Forest));
                assert!(!game.object_view(host).is_creature());
                assert_eq!(game.object_view(observer).attached_to, Some(exact));
            }
            game.move_object(host, destination);
        }
        game.prepare_triggers();
        assert_eq!(game.state.stack.len(), 1);
        let packet = game.state.stack.last().unwrap();
        assert_eq!(
            (packet.source.unwrap().object, packet.controller),
            (reference, p)
        );
        let mut indexed = game.clone();
        let checkpoint = game.snapshot();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|a| *a == Action::Pass)
            .unwrap();
        indexed.apply_index(p, indexed.revision(), index).unwrap();
        act(&mut game, Action::Pass);
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&checkpoint).unwrap();
        settle(&mut indexed);
        settle(&mut game);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.state.players[p.index()].life, 21);
        assert_eq!(game.state.players[q.index()].life, 20);
    }
}

#[test]
fn power_only_base_effect_preserves_toughness_counters_and_the_bearers_upkeep_choice() {
    let _rules = fixture_rules::activate(&[
        (card("Witness Protection"), &UPKEEP_AURA),
        (card("Giant Growth"), &SET_BASE),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let creature = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    g.add_counter(creature, CounterKind::PlusOne, 1);
    let growth = put(&mut g, p, "Giant Growth", Zone::Hand);
    cast(&mut g, growth, Some(Target::Card(creature)));
    settle(&mut g);
    assert_eq!(stats(&g, creature), (6, 8));
    let crown = enchant(&mut g, "Witness Protection", creature);
    assert_eq!(stats(&g, creature), (1, 8));
    let mut newer = g.clone();
    let growth = put(&mut newer, p, "Giant Growth", Zone::Hand);
    cast(&mut newer, growth, Some(Target::Card(creature)));
    settle(&mut newer);
    assert_eq!(stats(&newer, creature), (6, 8));
    g.state.active = p.other();
    g.state.priority = p.other();
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(
        g.state.stack[0].source.unwrap().object,
        g.object_ref(creature)
    );
    assert_eq!(g.state.stack[0].controller, p.other());

    let mut removed = g.clone();
    let kill = put(&mut removed, p.other(), "Murder", Zone::Hand);
    cast(&mut removed, kill, Some(Target::Card(creature)));
    settle(&mut removed);
    assert_eq!(removed.observe(p).players[p.other().index()].life, 19);
    assert!(removed.on_battlefield(other));

    let removal = put(&mut g, p.other(), "Disenchant", Zone::Hand);
    cast(&mut g, removal, Some(Target::Card(crown)));
    for _ in 0..2 {
        act(&mut g, Action::Pass);
    }
    assert_eq!(stats(&g, creature), (6, 8));
    for _ in 0..2 {
        act(&mut g, Action::Pass);
    }
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    settle(&mut decline);
    assert_eq!(decline.observe(p).players[p.other().index()].life, 19);
    assert!(decline.on_battlefield(creature));
    let wrong = g.object_ref(other);
    reject(&mut g, Action::Sacrifice { object: wrong });
    let exact = g.object_ref(creature);
    act(&mut g, Action::Sacrifice { object: exact });
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(g.observe(p).players[p.other().index()].life, 20);
}

#[test]
fn enchanted_or_equipped_membership_uses_one_bonus_and_the_entire_predeparture_board() {
    let _rules = fixture_rules::activate(&[
        (card("Hill Giant"), &ATTACHMENT_OBSERVER),
        (card("Witness Protection"), &PLAIN_AURA),
        (card("Kor Halberd"), &GEAR),
        (card("Abrade"), &SWEEP),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let provider = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let borrowed = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    g.change_controller(g.object_ref(borrowed), p);
    let counter_only = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.add_counter(counter_only, CounterKind::PlusOne, 1);
    let token = spawn(&mut g, p, Card::DrakeToken, Zone::Battlefield);
    let foreign = spawn(&mut g, p.other(), Card::DrakeToken, Zone::Battlefield);
    let gear = put(&mut g, p, "Kor Halberd", Zone::Battlefield);
    let borrowed_aura = enchant(&mut g, "Witness Protection", borrowed);
    g.change_controller(g.object_ref(borrowed_aura), p.other());
    let stats_before = stats(&g, token);
    let token_aura = enchant(&mut g, "Witness Protection", token);
    g.change_controller(g.object_ref(token_aura), p.other());
    equip(&mut g, gear, token);
    enchant(&mut g, "Witness Protection", foreign);
    enchant(&mut g, "Witness Protection", provider);
    for id in [borrowed, provider, token] {
        assert!(g.object_view(id).keywords.contains(Keywords::DOUBLE_STRIKE));
    }
    assert!(
        !g.object_view(counter_only)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
    assert!(
        !g.object_view(foreign)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
    assert!(!g.object_view(borrowed).modified);
    assert_eq!(stats(&g, borrowed), (2, 2));
    assert_eq!(stats(&g, token), (stats_before.0 + 1, stats_before.1 + 1));

    let goal = FundingGoal {
        actor: p,
        required: [0; 6],
        generic: 0,
        reserve: None,
        source: None,
    };
    let projected = FundingState::from_game(&g, &goal);
    assert!(projected.cost_departures(
        &[g.object_ref(token_aura), g.object_ref(gear)],
        Zone::Graveyard,
        &mut |world| {
            let after = CharacteristicQuery::in_world(world);
            assert_eq!(after.stats(token).power, stats_before.0);
            assert!(!after.keywords(token).contains(Keywords::DOUBLE_STRIKE));
            assert!(after.keywords(borrowed).contains(Keywords::DOUBLE_STRIKE));
            true
        }
    ));
    let sweep = put(&mut g, p, "Abrade", Zone::Hand);
    let targets = [
        borrowed_aura,
        token_aura,
        gear,
        token,
        provider,
        borrowed,
        counter_only,
    ]
    .map(Target::Card);
    announce(&mut g, sweep, &targets);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.stack[0].controller, p);
    let mut responded = g.clone();
    responded.move_object(borrowed, Zone::Exile);
    responded.move_object(borrowed, Zone::Graveyard);
    settle(&mut responded);
    assert_eq!(responded.object_view(borrowed).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(borrowed).zone, Zone::Hand);
    assert_eq!(g.object_view(borrowed).owner, p.other());
    assert_eq!(g.object_view(provider).zone, Zone::Graveyard);
    assert_eq!(g.object_view(counter_only).zone, Zone::Graveyard);
}

#[test]
fn a_tap_trigger_rechecks_live_attachments_and_uses_the_departing_incarnations_last_status() {
    let _rules = fixture_rules::activate(&[
        (card("Hill Giant"), &OBSERVE_TAP),
        (card("Witness Protection"), &PLAIN_AURA),
        (card("Giant Growth"), &TAP),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let skald = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    g.add_counter(skald, CounterKind::PlusOne, 1);
    let tap = put(&mut g, p, "Giant Growth", Zone::Hand);
    let mut plain = g.clone();
    cast(&mut plain, tap, Some(Target::Card(skald)));
    settle(&mut plain);
    assert!(plain.object_view(skald).tapped);
    assert_eq!(plain.controlled_token_ids(p).count(), 0);
    let aura = enchant(&mut g, "Witness Protection", skald);
    g.change_controller(g.object_ref(aura), p.other());
    cast(&mut g, tap, Some(Target::Card(skald)));
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.state.stack.len(), 1);
    let mut detached = g.clone();
    let disenchant = put(&mut detached, p, "Disenchant", Zone::Hand);
    cast(&mut detached, disenchant, Some(Target::Card(aura)));
    let mut both_left = detached.clone();
    act(&mut both_left, Action::Pass);
    act(&mut both_left, Action::Pass);
    let kill = put(&mut both_left, p, "Murder", Zone::Hand);
    cast(&mut both_left, kill, Some(Target::Card(skald)));
    settle(&mut both_left);
    assert_eq!(both_left.controlled_token_ids(p).count(), 0);
    settle(&mut detached);
    assert_eq!(detached.controlled_token_ids(p).count(), 0);
    let mut killed = g.clone();
    let kill = put(&mut killed, p, "Murder", Zone::Hand);
    cast(&mut killed, kill, Some(Target::Card(skald)));
    settle(&mut killed);
    assert_eq!(killed.controlled_token_ids(p).count(), 1);
    settle(&mut g);
    assert_eq!(g.controlled_token_ids(p).count(), 1);
    let tap_again = put(&mut g, p, "Giant Growth", Zone::Hand);
    cast(&mut g, tap_again, Some(Target::Card(skald)));
    settle(&mut g);
    assert_eq!(g.controlled_token_ids(p).count(), 1);
}

const fn count_controlled(subtype: &'static str) -> AmountValue {
    AmountValue::Stat(StatValue::Count(CountFilter {
        zone: CountZone::Battlefield,
        relation: 0,
        kind: 0,
        exclude: 0,
        subtype: Some(subtype),
        other: false,
        basic: false,
        cards_only: false,
    }))
}
const EQUIP_ENTRANTS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokensScaledRememberEntrants {
                token: Card::DrakeToken,
                amount: AmountValue::Sum(&[
                    count_controlled("Vehicle"),
                    count_controlled("Equipment"),
                ]),
                tapped: false,
            },
            Instruction::MayAttachEquipmentToRememberedEntrants,
        ],
    ),
    ..CardRules::EMPTY
};
const EQUIP_SUBTYPE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::AnimatePermanentGroup {
                filters: &[BattlefieldFilter {
                    kinds: 0,
                    relation: 0,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: Some("Vehicle"),
                    max_mana: u32::MAX,
                }],
                spec: AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Unchanged,
                    base: None,
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
            },
            Instruction::AttachAnyEquipmentToChosenSubtype("Dwarf"),
        ],
    ),
    ..CardRules::EMPTY
};
fn attachment_pick(equipment: Option<ObjectRef>) -> Action {
    Action::ChooseEquipmentAttachment { equipment }
}

#[test]
fn replacement_adjusted_entrants_receive_disjoint_optional_assignments_in_one_ordered_batch() {
    let _rules = fixture_rules::activate(&[(card("Abrade"), &EQUIP_ENTRANTS)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let old_token = spawn(&mut g, p, Card::DrakeToken, Zone::Battlefield);
    let rover = put(&mut g, p, "Rover Blades", Zone::Battlefield);
    let bow = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
    equip(&mut g, rover, old_token);
    let [rover, bow, foreign] = [rover, bow, foreign].map(|id| g.object_ref(id));
    put(&mut g, p, "Doubling Season", Zone::Battlefield);
    let spell = put(&mut g, p, "Abrade", Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let entrants: Vec<_> = g
        .controlled_token_ids(p)
        .filter(|&id| id != old_token)
        .map(|id| g.object_ref(id))
        .collect();
    assert_eq!(entrants.len(), 6);
    let view = g.observe(p.other()).equipment_attachment.unwrap();
    assert_eq!(view.recipient.reference, entrants[0]);
    assert_eq!(view.assignments, Some(vec![]));
    assert!(view.candidates.contains(&rover) && view.candidates.contains(&bow));
    reject(&mut g, attachment_pick(Some(foreign)));
    let mut decline = g.clone();
    for _ in &entrants {
        act(&mut decline, attachment_pick(None));
    }
    settle(&mut decline);
    assert_eq!(
        decline.object_view(rover.card).attached_to,
        Some(decline.object_ref(old_token))
    );
    assert!(decline.object_view(bow.card).attached_to.is_none());

    act(&mut g, attachment_pick(None));
    act(&mut g, attachment_pick(Some(rover)));
    let view = g.observe(p.other()).equipment_attachment.unwrap();
    assert_eq!(view.recipient.reference, entrants[2]);
    assert_eq!(view.assignments, Some(vec![(rover, entrants[1])]));
    reject(&mut g, attachment_pick(Some(rover)));
    assert_eq!(
        g.object_view(rover.card).attached_to,
        Some(g.object_ref(old_token))
    );
    let saved = g.snapshot();
    let mut indexed = g.clone();
    let choice = attachment_pick(Some(bow));
    let index = g
        .legal_actions()
        .iter()
        .position(|action| action == &choice)
        .unwrap();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut g, choice);
    assert_eq!(g.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(
        indexed
            .observe(p)
            .equipment_attachment
            .unwrap()
            .recipient
            .reference,
        entrants[2]
    );
    let ordering = g.observe(p).equipment_attachment.unwrap();
    assert_eq!(ordering.ordering, Some(true));
    assert_eq!(ordering.assignments.unwrap().len(), 2);
    assert!(g.object_view(bow.card).attached_to.is_none());
    reject(&mut g, attachment_pick(None));
    act(&mut g, attachment_pick(Some(bow)));
    settle(&mut g);
    assert_eq!(g.object_view(bow.card).attached_to, Some(entrants[2]));
    assert_eq!(g.object_view(rover.card).attached_to, Some(entrants[1]));
    assert!(
        g.object_view(entrants[1].card)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
    assert!(
        !g.object_view(old_token)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
    assert!(
        !g.object_view(entrants[0].card)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
}

#[test]
fn choosing_a_controlled_dwarf_is_nontargeted_after_vehicle_animation_and_obeys_protection() {
    const DWARF: CardRules = CardRules {
        effect: Effect::Creature(3, 1),
        keywords: Keywords::HEXPROOF.union(Keywords::PROTECTION_RED),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (card("Abrade"), &EQUIP_SUBTYPE),
        (card("Dwarfhold Champion"), &DWARF),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let dwarf = put(&mut g, p, "Dwarfhold Champion", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Dwarfhold Champion", Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let car = put(&mut g, p, "Hoard Hauler", Zone::Battlefield);
    let foreign_car = put(&mut g, p.other(), "Hoard Hauler", Zone::Battlefield);
    let rover = put(&mut g, p, "Rover Blades", Zone::Battlefield);
    let protected = put(&mut g, p, "Cori-Steel Cutter", Zone::Battlefield);
    let bow = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let pan = put(&mut g, p, "Gold Pan", Zone::Battlefield);
    let boots = put(&mut g, p, "Lavaspur Boots", Zone::Battlefield);
    let spell = put(&mut g, p, "Abrade", Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert!(g.is_creature(car) && g.is_creature(rover));
    assert!(!g.is_creature(foreign_car));
    for id in [foreign, bear] {
        let recipient = g.object_ref(id);
        reject(&mut g, Action::ChooseEquipmentRecipient { recipient });
    }
    let recipient = g.object_ref(dwarf);
    act(&mut g, Action::ChooseEquipmentRecipient { recipient });
    for id in [protected, rover] {
        let invalid = attachment_pick(Some(g.object_ref(id)));
        reject(&mut g, invalid);
    }
    let [bow, pan] = [bow, pan].map(|id| g.object_ref(id));
    act(&mut g, attachment_pick(Some(bow)));
    act(&mut g, attachment_pick(Some(pan)));
    act(&mut g, attachment_pick(None));
    assert!(g.object_view(bow.card).attached_to.is_none());
    act(&mut g, attachment_pick(Some(pan)));
    settle(&mut g);
    assert_eq!(g.object_view(bow.card).attached_to, Some(recipient));
    assert_eq!(g.object_view(pan.card).attached_to, Some(recipient));
    assert!(g.object_view(boots).attached_to.is_none());
    let late = put(&mut g, p, "Hoard Hauler", Zone::Battlefield);
    assert!(!g.is_creature(late));
    g.finish_cleanup();
    assert!(!g.is_creature(car) && !g.is_creature(rover));
}

const ATTACHMENT_TARGET: TargetRule = TargetRule::Filtered {
    base: &object(0),
    predicate: &TargetPredicate::AuraOrEquipmentAttachedToControlledCreature,
};
const MOVE_ATTACHMENT: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::Any,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::Groups(&[
            TargetSpec::one(ATTACHMENT_TARGET),
            TargetSpec::one(TargetRule::creature_you_control()),
        ]),
        program: &[Instruction::MayMoveAttachmentByGroups {
            attachment: 0,
            recipient: 1,
        }],
    }],
    ..CardRules::EMPTY
};
const OBSERVED_AURA: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesAttachedToCreature,
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..RUNE
};

fn combat_attachment(
    g: &mut Game,
    attachment: CardId,
    creature: CardId,
    invalid_sources: &[CardId],
) {
    g.begin_step(Step::BeginCombat);
    g.give_priority();
    let first = Action::ChooseTarget {
        target: Target::Card(attachment),
    };
    for _ in 0..4 {
        if g.legal_actions().contains(&first) {
            break;
        }
        choose(g, |action| {
            matches!(action, Action::PutTrigger { .. } | Action::Pass)
        });
    }
    for &invalid in invalid_sources {
        reject(
            g,
            Action::ChooseTarget {
                target: Target::Card(invalid),
            },
        );
    }
    act(g, first);
    act(
        g,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    assert_eq!(g.state.stack.last().unwrap().targets.len(), 2);
}
fn resolve_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn an_opponents_aura_can_move_during_their_combat_only_if_both_targets_and_the_attachment_are_legal()
 {
    let _rules = fixture_rules::activate(&[
        (card("Hill Giant"), &MOVE_ATTACHMENT),
        (card("Combat Research"), &OBSERVED_AURA),
    ]);
    let p = Player::P0;
    let opp = p.other();
    let mut g = scenario(opp);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let old = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let new = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let foreign = put(&mut g, opp, "Bear Cub", Zone::Battlefield);
    let loose = put(&mut g, opp, "Short Bow", Zone::Battlefield);
    let wrong = put(&mut g, opp, "Kor Halberd", Zone::Battlefield);
    equip(&mut g, wrong, foreign);
    let rune = enchant(&mut g, "Combat Research", old);
    assert_eq!(g.observe(opp).players[opp.index()].cards_drawn_this_turn, 1);
    assert_creature(&g, old, (3, 3), true);
    combat_attachment(&mut g, rune, new, &[loose, wrong, old]);
    assert_eq!(g.state.stack.last().unwrap().controller, p);
    let mut changed_host = g.clone();
    changed_host.change_controller(changed_host.object_ref(old), opp);
    settle(&mut changed_host);
    assert_eq!(
        changed_host.object_view(rune).attached_to,
        Some(changed_host.object_ref(old))
    );
    let mut protected = g.clone();
    protected.grant_keyword_effects(&[new], protected.object_ref(new), Keywords::PROTECTION_BLUE);
    settle(&mut protected);
    assert_creature(&protected, old, (3, 3), true);
    assert_creature(&protected, new, (2, 2), false);
    let mut gone = g.clone();
    gone.move_object(new, Zone::Graveyard);
    gone.move_object(new, Zone::Battlefield);
    settle(&mut gone);
    assert_eq!(
        gone.object_view(rune).attached_to,
        Some(gone.object_ref(old))
    );
    resolve_pair(&mut g);
    let mut declined = g.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert_eq!(
        declined.observe(opp).players[opp.index()].cards_drawn_this_turn,
        1
    );
    assert_creature(&declined, old, (3, 3), true);
    act(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.object_view(rune).controller, opp);
    assert_eq!(g.object_view(rune).attached_to, Some(g.object_ref(new)));
    assert_eq!(g.observe(opp).players[opp.index()].cards_drawn_this_turn, 2);
    assert_creature(&g, old, (2, 2), false);
    assert_creature(&g, new, (3, 3), true);
}

#[test]
fn transferring_a_control_aura_or_an_equipment_releases_the_old_bearer_and_keeps_the_attachment_controller()
 {
    let _rules = fixture_rules::activate(&[(card("Hill Giant"), &MOVE_ATTACHMENT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let stolen = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let friend = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let aura = enchant(&mut g, "Confiscate", stolen);
    assert_eq!(g.object_view(stolen).controller, p);
    let gear = put(&mut g, p.other(), "Kor Halberd", Zone::Battlefield);
    assert!(g.attach_equipment(g.object_ref(gear), g.object_ref(stolen)));
    let mut equipment_branch = g.clone();
    combat_attachment(&mut equipment_branch, gear, friend, &[]);
    resolve_pair(&mut equipment_branch);
    act(
        &mut equipment_branch,
        Action::ChooseOptional { accept: true },
    );
    settle(&mut equipment_branch);
    assert_eq!(equipment_branch.object_view(gear).controller, p.other());
    assert_eq!(
        equipment_branch.object_view(gear).attached_to,
        Some(equipment_branch.object_ref(friend))
    );
    assert_eq!(equipment_branch.object_view(stolen).controller, p);
    assert_eq!(stats(&equipment_branch, friend), (3, 3));
    combat_attachment(&mut g, aura, friend, &[]);
    resolve_pair(&mut g);
    act(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.object_view(stolen).controller, p.other());
    assert_eq!(g.object_view(friend).controller, p);
    assert_eq!(g.object_view(gear).attached_to, Some(g.object_ref(stolen)));
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(friend)));
}
