//! A conditional layer-7b base and one command-zone trigger for each artifact actually tapped.
use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const ANIMATE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 16,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[Instruction::AnimateTargetsWithBaseExceptSubtype {
            spec: AnimationSpec {
                artifact: true,
                creature_types: AnimationCreatureTypes::Unchanged,
                base: Some((4, 4)),
                keywords: Keywords::NONE,
                duration: AnimationDuration::Permanent,
            },
            subtype: "Vehicle",
        }],
    ),
    ..CardRules::EMPTY
};
const EMBLEM: CardRules = CardRules {
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledPermanentBecomesTapped { kinds: 16 },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn permanent_animation_rechecks_the_vehicle_exception_in_the_base_layer() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &ANIMATE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let artifact = put(&mut g, p, "Candy Trail", Zone::Battlefield);
    let vehicle = put(&mut g, p, "Getaway Car", Zone::Battlefield);
    for id in [artifact, vehicle] {
        let spell = put(&mut g, p, "Opt", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(id)));
        settle(&mut g);
        assert_eq!(g.current_kinds(id) & 17, 17);
    }
    assert_eq!(stats(&g, artifact), (4, 4));
    assert_eq!(stats(&g, vehicle), (4, 3));
    let recipient = g.object_ref(artifact);
    let snapshot = g.snapshot();
    let donor = g.copiable_recipe(g.object_ref(vehicle));
    g.apply_temporary_copy(recipient, donor, CopyDeadline::EndOfTurn);
    assert!(g.object_view(artifact).has_subtype("Vehicle"));
    assert_eq!(stats(&g, artifact), (4, 3));
    assert!(g.expire_temporary_copies(true));
    assert!(!g.object_view(artifact).has_subtype("Vehicle"));
    assert_eq!(stats(&g, artifact), (4, 4));
    g.restore(&snapshot).unwrap();
    g.move_object(artifact, Zone::Exile);
    g.move_object(artifact, Zone::Battlefield);
    assert!(!g.is_creature(artifact));
}

#[test]
fn simultaneous_taps_queue_one_draw_per_artifact_per_emblem() {
    let factory = Card::from_name("@emblem/dmu-ajani").unwrap();
    let _rules = fixture_rules::activate(&[(factory, &EMBLEM)]);
    let p = Player::P0;
    let mut g = scenario(p);
    g.create_emblem(p, factory);
    g.create_emblem(p, factory);
    g.create_emblem(p.other(), factory);
    let artifact = put(&mut g, p, "Candy Trail", Zone::Battlefield);
    let creature = put(&mut g, p, "Gleaming Barrier", Zone::Battlefield);
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
    let before = [p, p.other()].map(|actor| g.state.players[actor.index()].cards_drawn_this_turn);
    g.tap_objects_as(p, &[artifact, land, creature, foe]);
    assert_eq!(g.state.pending_triggers.len(), 5);
    g.tap_objects_as(p, &[artifact, land, creature, foe]);
    assert_eq!(g.state.pending_triggers.len(), 5);
    g.prepare_triggers();
    for _ in 0..32 {
        if g.state.stack.is_empty()
            && g.state.pending == Pending::Priority
            && g.state.pending_triggers.is_empty()
        {
            break;
        }
        choose(&mut g, |a| {
            matches!(a, Action::PutTrigger { .. } | Action::Pass)
        });
    }
    assert_eq!(
        g.state.players[p.index()].cards_drawn_this_turn,
        before[0] + 4
    );
    assert_eq!(
        g.state.players[p.other().index()].cards_drawn_this_turn,
        before[1] + 1
    );
}
