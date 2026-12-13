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
    enchant(&mut blank_aura, "Witness Protection", rune);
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
