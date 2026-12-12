use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::CreatureCardsEnterAnyGraveyard,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 10)],
        },
        TriggeredAbility {
            condition: TriggerCondition::LandCardEntersYourGraveyard,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
    ],
    ..CardRules::EMPTY
};
const MILL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Mill(PlayerSet::Each, MillAmount::Fixed(3))],
    ),
    ..CardRules::EMPTY
};

#[test]
fn two_owners_in_one_creature_batch_and_each_land_in_your_own_graveyard() {
    let _r = fixture_rules::activate(&[(Card::GrizzlyBears, &OBSERVER), (Card::Shock, &MILL)]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    for owner in [p, p.other()] {
        put(&mut g, owner, "Bear Cub", Zone::Library);
        put(&mut g, owner, "Island", Zone::Library);
        put(&mut g, owner, "Forest", Zone::Library);
    }
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    let before = g.state.players[p.index()].life;
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    assert_eq!(g.state.stack.len(), 3);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, before + 12);
}

const WARD: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::GraveyardCardsCannotBeTargeted],
    }],
    ..CardRules::EMPTY
};
const RECOVER: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[Instruction::ReturnToHand],
    ),
    ..CardRules::EMPTY
};

#[test]
fn graveyard_protection_checks_both_players_at_cast_and_resolution() {
    let _r = fixture_rules::activate(&[(Card::GrizzlyBears, &WARD), (Card::Shock, &RECOVER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let ward = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    let mine = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let theirs = put(&mut g, p.other(), "Bear Cub", Zone::Graveyard);
    reject(&mut g, Action::AnnounceCast { card: spell });
    g.move_object(ward, Zone::Hand);
    for target in [mine, theirs] {
        let mut branch = g.clone();
        cast(&mut branch, spell, Some(Target::Card(target)));
        branch.move_object(ward, Zone::Battlefield);
        settle(&mut branch);
        assert_eq!(branch.object_view(target).zone, Zone::Graveyard);
    }
    cast(&mut g, spell, Some(Target::Card(mine)));
    settle(&mut g);
    assert_eq!(g.object_view(mine).zone, Zone::Hand);
}

const DELAYED: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ScheduleTurnTrigger {
            event: TurnCallbackEvent::ControlledPermanentEntry(1 | 32),
            ability: 0,
            once: false,
        }],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedTargetEvent,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
#[test]
fn delayed_entry_observer_checks_controller_and_counts_an_enchantment_creature_once() {
    let _r = fixture_rules::activate(&[(Card::Shock, &DELAYED)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    g.move_object(spell, Zone::Exile);
    let life = g.state.players[p.index()].life;
    for (owner, name, expected) in [
        (p.other(), "Bear Cub", 0),
        (p, "Swiftfoot Boots", 0),
        (p, "Bear Cub", 1),
        (p, "Fang of Shigeki", 2),
        (p, "Roaring Earth", 3),
    ] {
        let id = put(&mut g, owner, name, Zone::Hand);
        g.move_object(id, Zone::Battlefield);
        g.prepare_triggers();
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, life + expected, "{name}");
    }
}
