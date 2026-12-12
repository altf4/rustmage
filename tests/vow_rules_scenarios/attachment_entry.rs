use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const GRANT: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentTrigger(0)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::CreatureEntersYou),
        targets: TargetPlan::NONE,
        program: &[Instruction::Grow {
            subject: Subject::Source,
            power: 1,
            toughness: 1,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn the_bearer_observes_each_creature_its_controller_gets_and_owns_the_queued_growth() {
    let p = Player::P0;
    let aura = Card::from_name("Pacifism").unwrap();
    let _fixture = fixture_rules::activate(&[(aura, &GRANT)]);
    let mut g = scenario(p);
    let bearer = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let source = spawn(&mut g, p, aura, Zone::Hand);
    cast(&mut g, source, Some(Target::Card(bearer)));
    settle(&mut g);
    assert_eq!(
        g.object_view(source).attached_to,
        Some(g.object_ref(bearer))
    );
    let mut suppressed = g.clone();
    put(
        &mut suppressed,
        p,
        "Elesh Norn, Mother of Machines",
        Zone::Battlefield,
    );
    let entrant = put(&mut suppressed, p.other(), "Bear Cub", Zone::Hand);
    suppressed.move_object(entrant, Zone::Battlefield);
    assert!(suppressed.state.pending_triggers.is_empty());

    let mut doubled = g.clone();
    put(
        &mut doubled,
        p.other(),
        "Elesh Norn, Mother of Machines",
        Zone::Battlefield,
    );
    let entrant = put(&mut doubled, p.other(), "Bear Cub", Zone::Hand);
    doubled.move_object(entrant, Zone::Battlefield);
    doubled.prepare_triggers();
    while matches!(doubled.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut doubled, |act| matches!(act, Action::PutTrigger { .. }));
    }
    settle(&mut doubled);
    assert_eq!(doubled.object_view(bearer).power, 5);

    let own = put(&mut g, p, "Bear Cub", Zone::Hand);
    let first = put(&mut g, p.other(), "Bear Cub", Zone::Hand);
    let second = put(&mut g, p.other(), "Grizzly Bears", Zone::Hand);
    let events = g.move_objects_raw(&[own, first, second], Zone::Battlefield);
    g.finish_zone_events(&events, &[]);
    let expected = [g.object_ref(first), g.object_ref(second)];
    assert_eq!(g.state.pending_triggers.len(), 2);
    for (trigger, entrant) in g.state.pending_triggers.iter().zip(expected) {
        assert_eq!(trigger.controller, p.other());
        assert_eq!(
            trigger.source.as_ref().unwrap().object,
            g.object_ref(bearer)
        );
        assert_eq!(trigger.entering_object, Some(entrant));
    }
    g.move_object(source, Zone::Graveyard);
    let mut blinked = g.clone();
    blinked.move_object(bearer, Zone::Exile);
    blinked.move_object(bearer, Zone::Battlefield);
    for (game, expected_power) in [(&mut g, 5), (&mut blinked, 3)] {
        game.prepare_triggers();
        while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            choose(game, |act| matches!(act, Action::PutTrigger { .. }));
        }
        settle(game);
        assert_eq!(game.object_view(bearer).power, expected_power);
    }
}
