use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::authored::{CardExtras, CardRules},
    cards::*,
    engine::*,
};

const JOURNAL: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::NamedStat {
                kind: CounterKind::Suspect,
                value: StatValue::GreatestPlayerCreatureCount,
            },
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const BONUS: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::CreaturesAttackingYou,
    condition: None,
    power: None,
    toughness: None,
    bonus_power: -1,
    bonus_toughness: 0,
    keywords: Keywords::NONE,
    cannot_block_subtype: None,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::LiveBonus(0, BONUS)],
}];
const WINDOW: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    extras: &CardExtras {
        static_ability_groups: GROUPS,
        live_static_effects: &[BONUS],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::Any,
            guard: StepGuard::Expression {
                value: StatValue::PlayerDamageReceivedThisTurn,
                minimum: Some(4),
                maximum: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileSourceGainLifeIfMoved(0)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn entering_artifact_samples_the_larger_players_creature_count() {
    let artifact = Card::from_name("Gilded Lotus").unwrap();
    let _scope = fixture_rules::activate(&[(artifact, &JOURNAL)]);
    let p = Player::P1;
    let mut g = scenario(p);
    for (player, count) in [(p, 1), (p.other(), 3)] {
        for _ in 0..count {
            put(&mut g, player, "Bear Cub", Zone::Battlefield);
        }
    }
    let id = spawn(&mut g, p, artifact, Zone::Hand);
    cast(&mut g, id, None);
    settle(&mut g);
    assert_eq!(
        g.object_view(id).counters,
        Counters::of(CounterKind::Suspect, 3)
    );
    put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    assert_eq!(g.counter_count(id, CounterKind::Suspect), 3);
}

#[test]
fn damage_from_spells_and_the_actual_combat_defender_control_the_window() {
    let artifact = Card::from_name("Gilded Lotus").unwrap();
    let _scope = fixture_rules::activate(&[(artifact, &WINDOW)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let window = spawn(&mut g, p.other(), artifact, Zone::Battlefield);
    let attacker = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let battle = put(&mut g, p, "@fixture/siege-front", Zone::Battlefield);
    let defender = g.object_ref(battle);
    g.add_counter(battle, CounterKind::Defense, 8);
    g.set_battle_protector(defender, p.other());
    let original = g.snapshot();
    for (action, expected) in [
        (
            Action::AttackBattle {
                card: attacker,
                defender,
            },
            3,
        ),
        (Action::Attack { card: attacker }, 2),
    ] {
        g.restore(&original).unwrap();
        g.state.step = Step::Attackers;
        g.state.pending = Pending::Attackers;
        act(&mut g, action);
        act(&mut g, Action::FinishAttackers);
        assert_eq!(g.stats(attacker).power, expected);
    }
    g.restore(&original).unwrap();
    for n in 1..=2 {
        let spell = put(&mut g, p, "Shock", Zone::Hand);
        cast(&mut g, spell, Some(Target::Player(p.other())));
        settle(&mut g);
        assert_eq!(
            g.observe(p).players[p.other().index()].damage_received_this_turn,
            n * 2
        );
    }
    g.begin_step(Step::End);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.object_view(window).zone, Zone::Exile);
}

#[test]
fn named_equipment_qualifies_by_its_recipients_controller() {
    let p = Player::P1;
    let mut g = scenario(p);
    let equipment = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
    let provider = put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
    let own = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let value = StatValue::NamedEquipmentOnControlledCreature("Short Bow");
    for (recipient, expected) in [(own, 1), (foe, 0)] {
        g.state.objects[equipment as usize].attached_to = Some(g.object_ref(recipient));
        assert_eq!(g.stat_value(value, g.object_ref(provider), p), expected);
    }
    g.move_object(foe, Zone::Graveyard);
    assert_eq!(g.stat_value(value, g.object_ref(provider), p), 0);
}
