use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn the_wearer_owns_each_static_combat_damage_grant_at_the_moment_damage_is_dealt() {
    let owner = Player::P0;
    let mut base = scenario(owner);
    let a = put(&mut base, owner, "Quintessential Katana", Zone::Battlefield);
    let b = put(&mut base, owner, "Quintessential Katana", Zone::Battlefield);
    let wearer = put(&mut base, owner.other(), "Hill Giant", Zone::Battlefield);
    let foe = put(&mut base, owner, "Bear Cub", Zone::Battlefield);
    let recipient = base.object_ref(wearer);
    for id in [a, b] {
        base.state.objects[id as usize].attached_to = Some(recipient);
    }
    for removed in [false, true] {
        let mut g = base.clone();
        g.state.objects[wearer as usize].tapped = true;
        if removed {
            g.move_object(b, Zone::Graveyard);
        }
        let source = g.damage_source(wearer);
        g.apply_damage_batch(&[
            DamageEvent {
                source,
                target: Target::Card(foe),
                amount: 1,
                combat: true,
                preventable: true,
            },
            DamageEvent {
                source,
                target: Target::Player(owner),
                amount: 1,
                combat: true,
                preventable: true,
            },
        ]);
        let expected = if removed { 1 } else { 2 };
        assert_eq!(g.state.pending_triggers.len(), expected);
        assert!(g.state.pending_triggers.iter().all(
            |t| t.controller == owner.other() && t.source.as_ref().unwrap().object == recipient
        ));
        g.move_object(a, Zone::Graveyard);
        g.prepare_triggers();
        while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut g, |act| matches!(act, Action::PutTrigger { .. }));
        }
        settle(&mut g);
        assert!(!g.object_view(wearer).tapped);
        assert_eq!(
            g.state.players[owner.other().index()].life,
            20 + 2 * expected as i128
        );
        assert_eq!(g.state.players[owner.index()].life, 19);
    }
}

#[test]
fn dropkick_bomber_grants_a_sacrifice_to_the_exact_goblin_that_dealt_damage() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bomber = put(&mut g, p, "Dropkick Bomber", Zone::Battlefield);
    let goblin = put(&mut g, p, "Goblin Assailant", Zone::Battlefield);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: bomber,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(bomber),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(goblin),
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert!(g.keywords(goblin).contains(Keywords::FLYING));
    let recipient = g.object_ref(goblin);
    g.apply_damage_batch(&[DamageEvent {
        source: g.damage_source(goblin),
        target: Target::Player(p.other()),
        amount: 3,
        combat: true,
        preventable: true,
    }]);
    assert_eq!(g.state.pending_triggers.len(), 1);
    assert_eq!(
        g.state.pending_triggers[0].source.as_ref().unwrap().object,
        recipient
    );
    g.prepare_triggers();
    if matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    let mut returned = g.clone();
    returned.move_object(goblin, Zone::Exile);
    returned.move_object(goblin, Zone::Battlefield);
    settle(&mut returned);
    assert_eq!(returned.object_view(goblin).zone, Zone::Battlefield);
    let mut stolen = g.clone();
    stolen.change_controller(recipient, p.other());
    settle(&mut stolen);
    assert_eq!(stolen.object_view(goblin).zone, Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.object_view(goblin).zone, Zone::Graveyard);
    assert_eq!(g.object_view(bomber).zone, Zone::Battlefield);
}

#[test]
fn a_conditional_grant_checks_its_provider_at_damage_time() {
    use rustmage_core::cards::authored::CardRules;
    const CONDITIONAL: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::SourceDealtCombatDamage),
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(2)],
        }],
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentConditionalTrigger {
                ability: 0,
                condition: StatValue::SourceCounters(CounterKind::Charge),
            }],
        }],
        ..CardRules::EMPTY
    };
    let p = Player::P0;
    let equipment = Card::from_name("Short Bow").unwrap();
    let _fixture = fixture_rules::activate(&[(equipment, &CONDITIONAL)]);
    let mut g = scenario(p);
    let a = spawn(&mut g, p, equipment, Zone::Battlefield);
    let c = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    g.state.objects[a as usize].attached_to = Some(g.object_ref(c));
    for expected in [0, 1] {
        if expected == 1 {
            g.add_counter(a, CounterKind::Charge, 1);
        }
        let source = g.damage_source(c);
        g.apply_damage_batch(&[DamageEvent {
            source,
            target: Target::Player(p.other()),
            amount: 1,
            combat: true,
            preventable: true,
        }]);
        g.prepare_triggers();
        assert_eq!(g.state.stack.len(), expected);
        settle(&mut g);
    }
    assert_eq!(g.state.players[p.index()].life, 22);
}

const COMBAT_RECIPIENT_EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_END_STEP,
        &[Instruction::SacrificeSource],
    )],
    ..CardRules::EMPTY
};

#[test]
fn an_equipped_creature_is_spared_after_hitting_a_creature_before_attachment() {
    let short_bow = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(short_bow, &COMBAT_RECIPIENT_EQUIPMENT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let equipment = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let wearer = put(&mut g, p, "Giant Spider", Zone::Battlefield);
    let blocker = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    g.begin_step(Step::BeginCombat);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Attack { card: wearer });
    act(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(
        &mut g,
        Action::Block {
            blocker,
            attacker: wearer,
        },
    );
    act(&mut g, Action::FinishBlockers);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.state.step, Step::CombatDamage);
    assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
    assert_eq!(g.object_view(wearer).damage, 2);

    assert!(g.attach_equipment(g.object_ref(equipment), g.object_ref(wearer)));
    g.begin_step(Step::End);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    assert_eq!(g.object_view(wearer).zone, Zone::Battlefield);
}
