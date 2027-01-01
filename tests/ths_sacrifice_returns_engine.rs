//! The paid sacrifice and declared target remain distinct through both resolutions.
use crate::{
    forks::{aim, branch},
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const RETURN: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[
            Instruction::ScheduleStepWithTargetsAndSacrifices {
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                ability: 0,
            },
            Instruction::ExileResolvingSpell,
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::ReturnDelayedObjectsUnderControl],
    )],
    ..CardRules::EMPTY
};

fn spell() -> Card {
    Card::from_name("Opt").unwrap()
}

fn pay_sacrifice(g: &mut Game, card: CardId, target: CardId, sacrifice: CardId) {
    act(g, Action::AnnounceCast { card });
    reject(
        g,
        Action::ChooseTarget {
            target: Target::Card(sacrifice),
        },
    );
    aim(g, Target::Card(target));
    assert_eq!(g.state.pending, Pending::AdditionalCost { player: P });
    reject(g, Action::Pass);
    let bad = g.object_ref(target);
    reject(g, Action::ChooseAdditionalCost { object: bad });
    let object = g.object_ref(sacrifice);
    branch(g, Action::ChooseAdditionalCost { object });
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        branch(
            g,
            Action::PayCosts {
                payment: [0, 1, 0, 0, 0, 0],
            },
        );
    }
}

fn upkeep(g: &mut Game, player: Player) {
    g.state.active = player;
    g.begin_step(Step::Upkeep);
    g.give_priority();
    g.prepare_triggers();
}

fn resolve(g: &mut Game) {
    act(g, Action::Pass);
    branch(g, Action::Pass);
}

fn settle_entries(g: &mut Game) {
    for _ in 0..20 {
        if g.state.pending == Pending::Priority && g.state.stack.is_empty() {
            return;
        }
        choose(g, |action| {
            matches!(
                action,
                Action::Pass | Action::PutTrigger { .. } | Action::ChooseEntryTimestamp { .. }
            )
        });
    }
    panic!("entry results did not settle");
}

#[test]
fn a_stolen_sacrifice_and_target_enter_together_only_on_the_casters_upkeep() {
    let _rules = fixture_rules::activate(&[(spell(), &RETURN)]);
    let mut g = scenario(P);
    let card = spawn(&mut g, P, spell(), Hand);
    let target = put(&mut g, P, "Impassioned Orator", Graveyard);
    let stolen = put(&mut g, Q, "Impassioned Orator", Battlefield);
    reject(&mut g, Action::AnnounceCast { card });
    g.record_control(g.object_ref(stolen), P, None);
    pay_sacrifice(&mut g, card, target, stolen);
    assert_eq!(g.object_view(stolen).zone, Graveyard);
    let receipt = g.state.stack[0]
        .reflexive_action_objects()
        .collect::<Vec<_>>();
    assert_eq!(receipt, [g.object_ref(stolen)]);

    let mut illegal = g.clone();
    illegal.move_object(target, Exile);
    illegal.move_object(target, Graveyard);
    settle(&mut illegal);
    assert_eq!(illegal.object_view(card).zone, Graveyard);
    assert_eq!(illegal.object_view(stolen).zone, Graveyard);
    upkeep(&mut illegal, P);
    assert!(illegal.state.stack.is_empty());

    let mut stale = g.clone();
    stale.move_object(stolen, Exile);
    stale.move_object(stolen, Graveyard);
    settle(&mut stale);
    upkeep(&mut stale, P);
    settle(&mut stale);
    assert_eq!(stale.object_view(stolen).zone, Graveyard);
    assert!(stale.on_battlefield(target));

    resolve(&mut g);
    assert_eq!(g.object_view(card).zone, Exile);
    upkeep(&mut g, Q);
    assert!(g.state.stack.is_empty());
    upkeep(&mut g, P);
    assert_eq!(g.state.stack.len(), 1);
    let trigger = &g.state.stack[0];
    assert!(trigger.targets.is_empty());
    assert_eq!(trigger.controller, P);
    let mut countered = g.clone();
    let counter = put(&mut countered, P, "Spider-Sense", Hand);
    cast(&mut countered, counter, Some(Target::Stack(trigger.id)));
    settle(&mut countered);
    upkeep(&mut countered, P);
    assert!(countered.state.stack.is_empty());
    for id in [target, stolen] {
        assert_eq!(countered.object_view(id).zone, Graveyard);
    }
    resolve(&mut g);
    settle_entries(&mut g);
    assert_eq!(g.state.players[P.index()].life, 22);
    assert_eq!(g.object_view(stolen).owner, Q);
    for id in [target, stolen] {
        assert!(g.on_battlefield(id));
        assert_eq!(g.object_view(id).controller, P);
    }
}

#[test]
fn a_replacement_exile_and_graveyard_target_are_rechecked_independently() {
    const UNEARTH: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        activated: &[ActivatedAbility::unearth(ManaCost::with_symbols(
            1,
            &[ChoiceColor::Black],
        ))],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(spell(), &RETURN), (Card::HillGiant, &UNEARTH)]);
    let mut g = scenario(P);
    let giant = spawn(&mut g, P, Card::HillGiant, Graveyard);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: giant,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert!(g.object_view(giant).exile_on_exit);
    let target = put(&mut g, P, "Bear Cub", Graveyard);
    let card = spawn(&mut g, P, spell(), Hand);
    pay_sacrifice(&mut g, card, target, giant);
    assert_eq!(g.object_view(giant).zone, Exile);
    settle(&mut g);
    upkeep(&mut g, P);
    let mut moved = g.clone();
    moved.move_object(giant, Graveyard);
    moved.move_object(giant, Exile);
    settle(&mut moved);
    assert!(moved.on_battlefield(target));
    assert_eq!(moved.object_view(giant).zone, Exile);
    let mut blocked = g.clone();
    put(&mut blocked, Q, "Soulless Jailer", Battlefield);
    settle(&mut blocked);
    assert!(blocked.on_battlefield(giant));
    assert_eq!(blocked.object_view(target).zone, Graveyard);
    g.move_object(target, Exile);
    g.move_object(target, Graveyard);
    resolve(&mut g);
    assert!(g.on_battlefield(giant));
    assert!(!g.object_view(giant).exile_on_exit);
    assert_eq!(g.object_view(target).zone, Graveyard);
}

#[test]
fn copies_inherit_the_sacrifice_but_use_their_own_controller_and_target() {
    const COPY_SPELL: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::SPELL),
            &[Instruction::CopyTargetSpell {
                group: 0,
                retarget: true,
                exceptions: CopyExceptions::NONE,
            }],
        ),
        ..CardRules::EMPTY
    };
    const COPY_TRIGGER: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::ABILITY),
            &[Instruction::COPY_TARGET_ABILITY],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (spell(), &RETURN),
        (Card::Shock, &COPY_SPELL),
        (Card::LightningBolt, &COPY_TRIGGER),
    ]);
    let mut g = scenario(P);
    let card = spawn(&mut g, P, spell(), Hand);
    let original = put(&mut g, P, "Bear Cub", Graveyard);
    let changed = put(&mut g, Q, "Grizzly Bears", Graveyard);
    let price = put(&mut g, P, "Hill Giant", Battlefield);
    pay_sacrifice(&mut g, card, original, price);
    act(&mut g, Action::Pass);
    let copier = spawn(&mut g, Q, Card::Shock, Hand);
    cast(&mut g, copier, Some(Target::Spell(card)));
    resolve(&mut g);
    branch(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(changed),
        },
    );
    act(&mut g, Action::FinishStackTargets);
    let copy = g.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(
        copy.reflexive_action_objects().next(),
        Some(g.object_ref(price))
    );
    settle(&mut g);
    upkeep(&mut g, Q);
    assert_eq!(g.state.stack.len(), 1);
    let trigger = g.state.stack[0].id;
    let mut copied = g.clone();
    act(&mut copied, Action::Pass);
    let copier = spawn(&mut copied, P, Card::LightningBolt, Hand);
    cast(&mut copied, copier, Some(Target::Stack(trigger)));
    settle_entries(&mut copied);
    settle_entries(&mut g);
    for (child, player) in [(&mut copied, P), (&mut g, Q)] {
        for id in [changed, price] {
            assert!(child.on_battlefield(id));
            assert_eq!(child.object_view(id).controller, player);
        }
        assert_eq!(child.object_view(original).zone, Graveyard);
        let first_entry = child.object_ref(price);
        upkeep(child, P);
        settle(child);
        assert_eq!(child.object_view(original).zone, Battlefield);
        assert_eq!(child.object_ref(price), first_entry);
    }
}
