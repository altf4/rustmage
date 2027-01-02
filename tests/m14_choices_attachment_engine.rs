//! Follow exact attachment links through control, movement and replacement.
use crate::{
    flows::start_step,
    forks::{aim, branch},
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules, one},
        *,
    },
    engine::*,
};

const CURSE: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Filtered {
        base: &TargetRule::PERMANENT,
        predicate: &TargetPredicate::Subtype("Equipment"),
    })),
    aura: Some(AuraSpec {
        kinds: 0,
        relation: CastRelation::Any,
    }),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::EnchantedEquipmentHasCreature,
            event: &TriggerCondition::YOUR_UPKEEP,
        },
        &[Instruction::DestroyEnchantedEquipmentBearer],
    )],
    extras: &CardExtras {
        aura_kind_or_subtype: Some("Equipment"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn enchanted() -> (Game, CardId, CardId, CardId) {
    let mut g = scenario(P);
    let body = put(&mut g, Q, "Bear Cub", Battlefield);
    let other = put(&mut g, P, "Ornithopter", Battlefield);
    let gear = put(&mut g, Q, "Bonesplitter", Battlefield);
    let aura = put(&mut g, P, "Dark Favor", Hand);
    act(&mut g, Action::AnnounceCast { card: aura });
    for id in [body, other] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    aim(&mut g, Target::Card(gear));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(gear)));
    (g, aura, gear, body)
}

fn upkeep(g: &mut Game, gear: CardId, body: CardId) {
    assert!(g.attach_equipment(g.object_ref(gear), g.object_ref(body)));
    start_step(g, Step::Upkeep);
    assert_eq!(g.state.stack.len(), 1);
    assert!(g.state.stack[0].targets.is_empty());
    assert_eq!(g.state.stack[0].controller, P);
}

#[test]
fn only_the_auras_upkeep_and_a_live_creature_bearer_can_create_the_trigger() {
    let _fixture = fixture_rules::activate(&[(Card::from_name("Dark Favor").unwrap(), &CURSE)]);
    let (mut g, aura, gear, body) = enchanted();
    let mut empty = g.clone();
    start_step(&mut empty, Step::Upkeep);
    assert!(empty.state.stack.is_empty());
    assert!(empty.attach_equipment(empty.object_ref(gear), empty.object_ref(body)));
    assert!(empty.state.stack.is_empty());
    let mut theirs = g.clone();
    assert!(theirs.attach_equipment(theirs.object_ref(gear), theirs.object_ref(body)));
    theirs.state.active = Q;
    start_step(&mut theirs, Step::Upkeep);
    assert!(theirs.state.stack.is_empty());
    upkeep(&mut g, gear, body);
    let mut detached = g.clone();
    assert!(detached.unattach(detached.object_ref(gear)));
    settle(&mut detached);
    assert!(detached.on_battlefield(body));
    let mut protected = g.clone();
    protected.state.objects[body as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    settle(&mut protected);
    assert!(protected.on_battlefield(body));
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    assert_eq!(g.object_view(body).zone, Graveyard);
    assert_eq!(g.object_view(gear).attached_to, None);
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(gear)));
}

#[test]
fn the_last_enchanted_equipment_must_be_exact_but_the_bearer_can_change() {
    let _fixture = fixture_rules::activate(&[(Card::from_name("Dark Favor").unwrap(), &CURSE)]);
    let (mut g, aura, gear, body) = enchanted();
    let other = put(&mut g, Q, "Hill Giant", Battlefield);
    g.state.objects[other as usize].gained_keywords = Keywords::HEXPROOF;
    let new_gear = put(&mut g, P, "Bonesplitter", Battlefield);
    assert!(g.attach_equipment(g.object_ref(new_gear), g.object_ref(other)));
    upkeep(&mut g, gear, body);
    for aura_gone in [false, true] {
        let mut changed = g.clone();
        if aura_gone {
            changed.move_object(aura, Graveyard);
        }
        assert!(changed.attach_equipment(changed.object_ref(gear), changed.object_ref(other)));
        settle(&mut changed);
        assert!(changed.on_battlefield(body));
        assert_eq!(changed.object_view(other).zone, Graveyard);

        let mut moved = g.clone();
        moved.reattach_battlefield_aura(moved.object_ref(aura), moved.object_ref(new_gear));
        if aura_gone {
            moved.move_object(aura, Graveyard);
        }
        settle(&mut moved);
        assert!(moved.on_battlefield(body));
        assert_eq!(moved.object_view(other).zone, Graveyard);
    }

    // A new Aura at the same card ID cannot redirect an old trigger.
    let mut blink = g.clone();
    blink.move_object(aura, Exile);
    blink.move_object(aura, Battlefield);
    blink.reattach_battlefield_aura(blink.object_ref(aura), blink.object_ref(new_gear));
    settle(&mut blink);
    assert!(blink.on_battlefield(other));
    assert_eq!(blink.object_view(body).zone, Graveyard);

    // Re-equipping a new incarnation of the same card doesn't repair the lost link.
    g.move_object(aura, Graveyard);
    g.move_object(gear, Exile);
    g.move_object(gear, Battlefield);
    assert!(g.attach_equipment(g.object_ref(gear), g.object_ref(other)));
    settle(&mut g);
    assert!(g.on_battlefield(body));
    assert!(g.on_battlefield(other));
}
