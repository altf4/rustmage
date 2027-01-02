//! Exact public graveyard returns and follow-up effects on successful entrants.
use crate::{
    forks::{aim, branch},
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const TEMPORARY_RETURN: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
        },
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[Instruction::UnearthTarget],
    )],
    ..CardRules::EMPTY
};

fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn end_step(g: &mut Game) {
    g.state.step = Step::Main2;
    act(g, Action::Pass);
    act(g, Action::Pass);
    assert_eq!(g.state.step, Step::End);
}

#[test]
fn targeted_return_follows_the_entrant_when_the_ability_source_leaves() {
    let artifact = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[(artifact, &TEMPORARY_RETURN)]);
    let mut g = scenario(P);
    let source = spawn(&mut g, P, artifact, Battlefield);
    let target = put(&mut g, P, "Bear Cub", Graveyard);
    let other = put(&mut g, Q, "Bear Cub", Graveyard);
    branch(&mut g, activate(source));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    aim(&mut g, Target::Card(target));
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 1, 0, 0, 1],
        },
    );
    assert!(g.object_view(source).tapped);
    g.move_object(source, Exile);
    let mut stale = g.clone();
    stale.move_object(target, Exile);
    stale.move_object(target, Graveyard);
    let mut blocked = g.clone();
    put(&mut blocked, Q, "Soulless Jailer", Battlefield);
    for child in [&mut stale, &mut blocked] {
        settle(child);
        assert_eq!(child.object_view(target).zone, Graveyard);
        assert!(!child.object_view(target).exile_on_exit);
        assert!(child.state.delayed_returns.is_none());
    }

    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    let arrival = g.object_ref(target);
    assert!(g.on_battlefield(target));
    assert!(g.keywords(target).contains(Keywords::HASTE));
    assert!(g.object_view(target).exile_on_exit);
    assert!(!g.permanent_has_unearth(target));
    let mut stolen = g.clone();
    stolen.record_control(arrival, Q, None);
    end_step(&mut stolen);
    settle(&mut stolen);
    assert_eq!(stolen.object_view(target).zone, Exile);
    let mut phased = g.clone();
    phased.phase_out_batch(&[target]);
    end_step(&mut phased);
    settle(&mut phased);
    phased.phase_in_for_untap(P);
    assert_eq!(phased.object_ref(target), arrival);
    assert!(phased.object_view(target).exile_on_exit);
    phased.sacrifice_batch(&[(P, target)]);
    assert_eq!(phased.object_view(target).zone, Exile);
    let mut blinked = g.clone();
    let blink = put(&mut blinked, P, "Splash Portal", Hand);
    cast(&mut blinked, blink, Some(Target::Card(target)));
    settle(&mut blinked);
    assert_ne!(blinked.object_ref(target), arrival);
    assert!(!blinked.object_view(target).exile_on_exit);
    end_step(&mut blinked);
    settle(&mut blinked);
    assert!(blinked.on_battlefield(target));

    g.remove_abilities_exact(&[arrival], arrival, P, AnimationDuration::Permanent);
    assert!(!g.keywords(target).contains(Keywords::HASTE));
    end_step(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    let trigger = &g.state.stack[0];
    assert_eq!(trigger.kind, StackKind::DelayedReturn);
    assert_eq!(trigger.source.unwrap().id, source);
    assert_eq!(trigger.return_link.as_ref().unwrap().object, arrival);
    let mut denied = g.clone();
    let counter = put(&mut denied, P, "Spider-Sense", Hand);
    denied.state.players[0].mana = [8; 6];
    cast(&mut denied, counter, Some(Target::Stack(trigger.id)));
    settle(&mut denied);
    assert!(denied.object_view(target).exile_on_exit);
    end_step(&mut denied);
    assert!(denied.state.stack.is_empty());
    denied.move_object(target, Hand);
    assert_eq!(denied.object_view(target).zone, Exile);
    settle(&mut g);
    assert_eq!(g.object_view(target).zone, Exile);
    assert_eq!(g.object_view(other).zone, Graveyard);
}

const BROAD_RETURN: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::GraveyardCardsCannotBeTargeted],
    }],
    triggers: &[TriggeredAbility::dies(&[
        Instruction::ExileGraveyardArrival {
            from: TriggerObject::Source,
            result: ArrivalExile::Only,
        },
        Instruction::ReturnEachGraveyardKindsToHand(CREATURE_KIND),
    ])],
    ..CardRules::EMPTY
};

#[test]
fn graveyard_batch_reaches_both_owners_even_if_the_source_arrival_is_stale() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &BROAD_RETURN)]);
    let mut root = scenario(P);
    let subject = put(&mut root, P, "Hill Giant", Battlefield);
    let watcher = put(&mut root, Q, "Willow Geist", Battlefield);
    let cards = [(P, "Bear Cub"), (Q, "Bear Cub"), (Q, "Ornithopter")]
        .map(|(owner, name)| (owner, put(&mut root, owner, name, Graveyard)));
    let spell = put(&mut root, P, "Shock", Graveyard);
    root.move_object(subject, Graveyard);
    root.give_priority();
    root.prepare_triggers();
    assert_eq!(root.state.stack.len(), 1);
    for rekey in [false, true] {
        let mut g = root.clone();
        if rekey {
            g.move_object(subject, Exile);
            g.move_object(subject, Graveyard);
        }
        act(&mut g, Action::Pass);
        branch(&mut g, Action::Pass);
        assert_eq!(
            g.object_view(subject).zone,
            if rekey { Hand } else { Exile }
        );
        for (owner, card) in cards {
            assert_eq!(g.object_view(card).zone, Hand);
            assert_eq!(g.object_view(card).owner, owner);
        }
        assert_eq!(g.object_view(spell).zone, Graveyard);
        settle(&mut g);
        assert_eq!(g.counter_count(watcher, CounterKind::PlusOne), 1);
    }
}

#[test]
fn simultaneous_departures_exile_only_the_first_resolvers_source_and_keep_both_returns() {
    const TARGETED: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
            &[Instruction::RETURN_TO_HAND],
        ),
        ..CardRules::EMPTY
    };
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &BROAD_RETURN), (Card::Shock, &TARGETED)]);
    let mut g = scenario(P);
    let active = put(&mut g, P, "Hill Giant", Battlefield);
    let other = put(&mut g, Q, "Hill Giant", Battlefield);
    let old = put(&mut g, Q, "Bear Cub", Graveyard);
    let card = spawn(&mut g, P, Card::Shock, Hand);
    reject(&mut g, Action::AnnounceCast { card });
    let mut one = g.clone();
    one.move_object(other, Graveyard);
    one.give_priority();
    one.prepare_triggers();
    settle(&mut one);
    assert_eq!(one.object_view(old).zone, Hand);
    assert_eq!(one.object_view(other).zone, Exile);
    assert!(one.on_battlefield(active));

    g.destroy_objects_outcome([g.object_ref(active), g.object_ref(other)]);
    g.give_priority();
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 2);
    assert_eq!(g.state.stack.last().unwrap().controller, Q);
    let mut targetable = g.clone();
    cast(&mut targetable, card, Some(Target::Card(old)));
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    assert_eq!(g.object_view(other).zone, Exile);
    for id in [active, old] {
        assert_eq!(g.object_view(id).zone, Hand);
    }
    let late = put(&mut g, Q, "Grizzly Bears", Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(late).zone, Hand);
    assert_eq!(g.object_view(active).zone, Hand);
}
