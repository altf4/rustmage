use crate::eld::branch;
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

fn order_triggers(g: &mut Game) {
    for _ in 0..4 {
        if !matches!(g.state.pending, Pending::OrderTriggers { .. }) {
            break;
        }
        let id = g.state.ordering_triggers[0].id;
        branch(g, Action::PutTrigger { id });
    }
    assert!(!matches!(g.state.pending, Pending::OrderTriggers { .. }));
}

const CHILL: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceDealtCombatDamageToCreature,
        targets: TargetPlan::NONE,
        program: &[Instruction::TapEventObjectAndSkipNextUntap],
    }],
    ..CardRules::EMPTY
};
const EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedDealtCombatDamageToCreature,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
#[test]
fn combat_hits_group_by_creature_and_freeze_follows_only_the_original_incarnation() {
    let boot = Card::from_name("Swiftfoot Boots").unwrap();
    let _guard = fixture_rules::activate(&[(Card::GrizzlyBears, &CHILL), (boot, &EQUIPMENT)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let dealer = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let gear = spawn(&mut g, p, boot, Zone::Battlefield);
    assert!(g.attach_equipment(g.object_ref(gear), g.object_ref(dealer)));
    let [one, two, missed] =
        [0, 1, 2].map(|_| put(&mut g, p.other(), "Hill Giant", Zone::Battlefield));
    g.grant_keyword_effects(&[one], g.object_ref(one), Keywords::HEXPROOF);
    g.grant_keyword_effects(&[missed], g.object_ref(missed), Keywords::PREVENT_COMBAT_TO);
    let damage = [
        (Target::Card(one), true),
        (Target::Card(one), true),
        (Target::Card(two), true),
        (Target::Card(missed), true),
        (Target::Card(missed), false),
        (Target::Player(p.other()), true),
    ]
    .map(|(target, combat)| DamageEvent {
        source: g.damage_source(dealer),
        target,
        amount: 1,
        combat,
        preventable: true,
    });
    g.apply_damage_batch(&damage);
    g.advance_replacements(false);
    for _ in 0..damage.len() {
        if !matches!(g.state.pending, Pending::Replacement { .. }) {
            break;
        }
        choose(&mut g, |a| {
            matches!(
                a,
                Action::ChooseDamageEvent { .. } | Action::ChooseReplacement { .. }
            )
        });
    }
    assert!(!matches!(g.state.pending, Pending::Replacement { .. }));
    assert_eq!(g.state.objects[missed as usize].damage, 1);
    g.state_based_actions();
    g.prepare_triggers();
    assert_eq!(g.state.ordering_triggers.len(), 4);
    for row in &g.state.ordering_triggers {
        let receipt = row.creature_combat_event.as_ref().unwrap();
        assert_eq!(receipt.dealer, g.object_ref(dealer));
        let target = row.event_object.as_ref().unwrap().object;
        assert!(target == g.object_ref(one) || target == g.object_ref(two));
        assert_eq!(receipt.amount, if target.card == one { 2 } else { 1 });
    }
    order_triggers(&mut g);
    g.move_object(gear, Zone::Graveyard);
    g.move_object(dealer, Zone::Graveyard);
    g.move_object(two, Zone::Exile);
    g.move_object(two, Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 22);
    let tapped = |g: &Game| [one, two, missed].map(|id| g.object_view(id).tapped);
    assert_eq!(tapped(&g), [true, false, false]);
    g.state.active = p.other();
    g.untap_active_player();
    assert_eq!(tapped(&g), [true, false, false]);
    g.untap_active_player();
    assert_eq!(tapped(&g), [false, false, false]);
}

const GRAVE_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::CreatureCardLeavesYourGraveyard,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::CardsLeaveGraveyard,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn a_creature_entry_prohibition_also_stops_triggers_for_leaving_the_graveyard() {
    let _guard = fixture_rules::activate(&[(Card::GrizzlyBears, &GRAVE_OBSERVER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p.other(), "Torpor Orb", Zone::Battlefield);
    spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let bear = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let mut hand = g.clone();
    let mut mixed = g.clone();
    g.move_object(bear, Zone::Battlefield);
    g.prepare_triggers();
    assert_eq!(g.object_view(bear).zone, Zone::Battlefield);
    assert!(g.state.stack.is_empty() && g.state.ordering_triggers.is_empty());

    hand.move_object(bear, Zone::Hand);
    hand.prepare_triggers();
    assert_eq!(hand.state.ordering_triggers.len(), 2);

    let land = put(&mut mixed, p, "Forest", Zone::Graveyard);
    let batch = mixed.move_objects_raw(&[land, bear], Zone::Battlefield);
    mixed.finish_zone_events(&batch, &[]);
    mixed.prepare_triggers();
    assert_eq!(mixed.state.stack.len(), 1);
    settle(&mut mixed);
    assert_eq!(mixed.state.players[p.index()].life, 22);
}

const SILENCE: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::EntryTriggerSuppression(0, 1),
            StaticAbilityFragment::CreatureDeathTriggerSuppression,
        ],
    }],
    extras: &CardExtras {
        entry_trigger_suppression: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const ECHO: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersOrDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfLeaves,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Sacrificed {
                own_turn: false,
                filter: SacrificeFilter {
                    kinds: 1,
                    keywords: Keywords::NONE,
                    source_only: true,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 4)],
        },
    ],
    ..CardRules::EMPTY
};
const ARRIVALS: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureCardEntersYourGraveyard,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 8)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn death_and_leave_suppression_uses_last_known_abilities_but_sacrifice_still_triggers() {
    let bow = Card::from_name("Short Bow").unwrap();
    let _guard = fixture_rules::activate(&[
        (Card::GrizzlyBears, &SILENCE),
        (Card::GoblinPiker, &ECHO),
        (bow, &ARRIVALS),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    spawn(&mut g, p, bow, Zone::Battlefield);
    let silent = spawn(&mut g, p.other(), Card::GrizzlyBears, Zone::Hand);
    let echo = spawn(&mut g, p, Card::GoblinPiker, Zone::Hand);
    let entries = g.move_objects_raw(&[echo, silent], Zone::Battlefield);
    g.finish_zone_events(&entries, &[]);
    assert!(g.state.pending_triggers.is_empty());
    let mut simultaneous = g.clone();
    let mut bounce = g.clone();
    let mut blanked = g.clone();

    g.sacrifice_batch(&[(p, echo)]);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 24);

    bounce.move_object(echo, Zone::Hand);
    bounce.prepare_triggers();
    settle(&mut bounce);
    assert_eq!(bounce.state.players[p.index()].life, 22);

    let sources = simultaneous.death_trigger_sources();
    let deaths = simultaneous.move_objects_raw(&[silent, echo], Zone::Graveyard);
    simultaneous.finish_zone_events(&deaths, &sources);
    simultaneous.prepare_triggers();
    assert_eq!(simultaneous.state.stack.len(), 1);
    settle(&mut simultaneous);
    assert_eq!(simultaneous.state.players[p.index()].life, 28);

    let aura = put(&mut blanked, p, "Witness Protection", Zone::Hand);
    cast(&mut blanked, aura, Some(Target::Card(silent)));
    settle(&mut blanked);
    blanked.move_object(echo, Zone::Graveyard);
    blanked.prepare_triggers();
    assert_eq!(blanked.state.ordering_triggers.len(), 3);
}

const MIXED: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDepartureBatch(DepartureRule::ANY),
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::PermanentDiesBatch {
                kinds: 16,
                relation: CastRelation::Any,
                other: false,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
        },
    ],
    ..CardRules::EMPTY
};
#[test]
fn mixed_death_batches_still_report_the_noncreature_permanent() {
    let _guard =
        fixture_rules::activate(&[(Card::GrizzlyBears, &SILENCE), (Card::GoblinPiker, &MIXED)]);
    let p = Player::P1;
    let mut g = scenario(p);
    spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    spawn(&mut g, p.other(), Card::GoblinPiker, Zone::Battlefield);
    let food = put(&mut g, p, "Gingerbrute", Zone::Battlefield);
    let bow = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let mut alone = g.clone();
    alone.move_object(food, Zone::Graveyard);
    assert!(alone.state.pending_triggers.is_empty());
    let sources = g.death_trigger_sources();
    let deaths = g.move_objects_raw(&[food, bow], Zone::Graveyard);
    g.finish_zone_events(&deaths, &sources);
    g.prepare_triggers();
    assert_eq!(g.state.ordering_triggers.len(), 2);
    for packet in &g.state.ordering_triggers {
        assert_eq!(packet.event_object.as_ref().unwrap().object.card, bow);
    }
}

#[test]
fn a_remaining_multiplier_cannot_keep_suppressing_creature_deaths() {
    let bow = Card::from_name("Short Bow").unwrap();
    let _guard = fixture_rules::activate(&[(Card::GrizzlyBears, &SILENCE), (bow, &ARRIVALS)]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Drivnod, Carnage Dominus", Zone::Battlefield);
    spawn(&mut g, p, bow, Zone::Battlefield);
    let silent = spawn(&mut g, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    let [first, second] = [(); 2].map(|_| put(&mut g, p, "Bear Cub", Zone::Battlefield));
    g.move_object(first, Zone::Graveyard);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty() && g.state.ordering_triggers.is_empty());
    g.move_object(silent, Zone::Exile);
    g.move_object(second, Zone::Graveyard);
    g.prepare_triggers();
    order_triggers(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 36);
}
