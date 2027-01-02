//! Departing attachments and exact successful entry results across delayed triggers.
use crate::{forks::branch, support::*};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const RECURRING_AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[
        TriggeredAbility::on_departure(
            DepartureRule::ENCHANTED_PERMANENT_DIES,
            &[
                Instruction::CaptureEntryResult,
                Instruction::ReturnEventCard(ReturnSpec::OWNER),
                Instruction::ScheduleNextEndStepWithEntryAndDepartedSource { ability: 1 },
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ReturnDelayedSourceAttachedToEntry],
        ),
    ],
    ..CardRules::EMPTY
};

const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ABILITY),
        &[Instruction::COPY_TARGET_ABILITY],
    ),
    ..CardRules::EMPTY
};

fn aura() -> Card {
    Card::from_name("Witness Protection").unwrap()
}

fn attach_then_die(g: &mut Game, host: CardId, together: bool, death_step: Step) -> CardId {
    let source = spawn(g, P, aura(), Hand);
    cast(g, source, Some(Target::Card(host)));
    settle(g);
    let host_ref = g.object_ref(host);
    let source_ref = g.object_ref(source);
    assert_eq!(g.object_view(source).attached_to, Some(host_ref));
    g.record_control(host_ref, Q, None);
    g.record_control(source_ref, Q, None);
    if death_step != g.state.step {
        g.begin_step(death_step);
    }
    if together {
        g.destroy_objects_outcome([host_ref, source_ref]);
    } else {
        g.destroy_objects_outcome([host_ref]);
    }
    g.state_based_actions();
    g.give_priority();
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    let trigger = &g.state.stack[0];
    assert_eq!(trigger.controller, Q);
    assert_eq!(
        trigger.source_move.as_ref().unwrap().after,
        g.object_ref(source)
    );
    assert_eq!(g.object_view(source).zone, Graveyard);
    source
}

fn next_end(g: &mut Game) {
    g.begin_step(Step::End);
    g.give_priority();
    g.prepare_triggers();
}

#[test]
fn aura_returns_only_to_the_exact_entrant_and_rechecks_enchant_without_targeting() {
    let _rules = fixture_rules::activate(&[(aura(), &RECURRING_AURA)]);
    for together in [false, true] {
        let mut g = scenario(P);
        let host = put(&mut g, P, "Bear Cub", Battlefield);
        put(&mut g, P, "Grizzly Bears", Battlefield);
        let source = attach_then_die(&mut g, host, together, Step::Main1);
        let mut moved = g.clone();
        moved.move_object(source, Exile);
        moved.move_object(source, Graveyard);
        settle(&mut moved);
        assert!(moved.on_battlefield(host));
        next_end(&mut moved);
        settle(&mut moved);
        assert_eq!(moved.object_view(source).zone, Graveyard);

        act(&mut g, Action::Pass);
        branch(&mut g, Action::Pass);
        let entrant = g.object_ref(host);
        assert!(g.on_battlefield(host));
        assert_eq!(g.object_view(host).controller, P);
        assert_eq!(g.object_view(source).zone, Graveyard);
        let mut blinked = g.clone();
        let blink = put(&mut blinked, P, "Splash Portal", Hand);
        cast(&mut blinked, blink, Some(Target::Card(host)));
        settle(&mut blinked);
        assert_ne!(blinked.object_ref(host), entrant);
        next_end(&mut blinked);
        settle(&mut blinked);
        assert_eq!(blinked.object_view(source).zone, Graveyard);

        next_end(&mut g);
        assert_eq!(g.state.stack.len(), 1);
        let trigger = &g.state.stack[0];
        assert_eq!(trigger.controller, Q);
        assert!(trigger.targets.is_empty());
        assert_eq!(trigger.event_object.as_ref().unwrap().object, entrant);
        let mut denied = g.clone();
        let counter = put(&mut denied, P, "Spider-Sense", Hand);
        cast(&mut denied, counter, Some(Target::Stack(trigger.id)));
        settle(&mut denied);
        next_end(&mut denied);
        assert!(denied.state.stack.is_empty());
        assert_eq!(denied.object_view(source).zone, Graveyard);
        let mut protected = g.clone();
        protected.state.objects[host as usize].gained_keywords = Keywords::PROTECTION_BLUE;
        settle(&mut protected);
        assert_eq!(protected.object_view(source).zone, Graveyard);
        g.state.objects[host as usize].gained_keywords = Keywords::HEXPROOF;
        act(&mut g, Action::Pass);
        branch(&mut g, Action::Pass);
        let returned = g.object_view(source);
        assert_eq!(returned.zone, Battlefield);
        assert_eq!(returned.owner, P);
        assert_eq!(returned.controller, Q);
        assert_eq!(returned.attached_to, Some(entrant));
    }
}

#[test]
fn only_the_copy_that_returns_the_card_schedules_an_attachment_after_entry_choices() {
    let copier = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(aura(), &RECURRING_AURA), (copier, &COPY)]);
    let mut g = scenario(P);
    let host = put(&mut g, P, "Zhur-Taa Goblin", Battlefield);
    let source = attach_then_die(&mut g, host, false, Step::End);
    let original = g.state.stack[0].id;
    let copy = spawn(&mut g, P, copier, Hand);
    cast(&mut g, copy, Some(Target::Stack(original)));
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert!(g.state.stack.last().unwrap().is_copy);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    branch(&mut g, Action::ChooseEntryRiot { counter: true });
    settle(&mut g);
    assert_eq!(g.counter_count(host, CounterKind::PlusOne), 1);
    assert_eq!(g.object_view(source).zone, Graveyard);
    g.state.active = Q;
    next_end(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.stack[0].controller, P);
    settle(&mut g);
    assert_eq!(g.object_view(source).controller, P);
    assert_eq!(g.object_view(source).attached_to, Some(g.object_ref(host)));
}

#[test]
fn a_token_stale_graveyard_card_or_prohibited_entry_has_no_attachment_result() {
    let _rules = fixture_rules::activate(&[(aura(), &RECURRING_AURA)]);
    let mut g = scenario(P);
    let host = put(&mut g, P, "Bear Cub", Battlefield);
    let source = attach_then_die(&mut g, host, false, Step::Main1);
    let mut blocked = g.clone();
    put(&mut blocked, P, "Soulless Jailer", Battlefield);
    g.move_object(host, Exile);
    g.move_object(host, Graveyard);
    for child in [&mut g, &mut blocked] {
        settle(child);
        next_end(child);
        assert!(child.state.stack.is_empty());
        assert_eq!(child.object_view(host).zone, Graveyard);
        assert_eq!(child.object_view(source).zone, Graveyard);
    }

    let mut g = scenario(P);
    let token = g.state.objects.len() as CardId;
    g.create_tokens(P, Card::DrakeToken, 1, false);
    let source = attach_then_die(&mut g, token, false, Step::Main1);
    settle(&mut g);
    next_end(&mut g);
    assert!(g.state.stack.is_empty());
    assert!(!g.on_battlefield(token));
    assert_eq!(g.object_view(source).zone, Graveyard);
}
