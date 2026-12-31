//! A turn-duration delayed ability can make the damaged object the later damage source.
use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};
const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn branch(g: &mut Game, action: Action) {
    let before = g.snapshot();
    let ix = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let mut other = scenario(Q);
    other.restore(&before).unwrap();
    other
        .apply_index(other.actor().unwrap(), other.revision(), ix)
        .unwrap();
    assert_eq!(before, g.snapshot());
    act(g, action);
    assert_eq!(other.snapshot(), g.snapshot());
}

const WATCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::DelayTargetEvent {
            event: DelayedTargetEvent::ReceivesDamage,
            ability: 0,
        }],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedTargetEvent,
        &[Instruction::EventObjectDamagesOtherCreaturesAndPlayers(
            AmountValue::DamageReceivedAmount,
        )],
    )],
    ..CardRules::EMPTY
};
fn watch(g: &mut Game, recipient: CardId) {
    let spell = spawn(g, P, Card::Divination, Zone::Hand);
    cast(g, spell, Some(Target::Card(recipient)));
    settle(g);
}
#[test]
fn lethal_hit_uses_the_subjects_lifelink_and_deathtouch_after_departure() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &WATCH)]);
    let mut g = scenario(P);
    let victim = put(&mut g, Q, "Vampire Nighthawk", Zone::Battlefield);
    let bystander = put(&mut g, P, "Craw Wurm", Zone::Battlefield);
    let ref_before = g.object_ref(victim);
    watch(&mut g, victim);
    let bolt = put(&mut g, P, "Lightning Bolt", Zone::Hand);
    cast(&mut g, bolt, Some(Target::Card(victim)));
    passes(&mut g);
    assert!(!g.on_battlefield(victim));
    let trigger = g.state.stack.last().unwrap();
    assert_eq!(trigger.controller, P);
    let damage = trigger.damage_received.as_ref().unwrap();
    assert_eq!(damage.recipient, ref_before);
    assert_eq!(damage.amount, 3);
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    assert!(!g.on_battlefield(bystander));
    assert_eq!(g.state.players[P.index()].life, 17);
    assert_eq!(g.state.players[Q.index()].life, 26);
}
#[test]
fn successive_hits_see_live_characteristics_and_blink_breaks_the_watch() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &WATCH)]);
    let mut g = scenario(P);
    let subject = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.add_counter(subject, CounterKind::PlusOne, 4);
    let bystander = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    g.add_counter(bystander, CounterKind::PlusOne, 4);
    watch(&mut g, subject);
    for n in 1..=2 {
        let shock = put(&mut g, P, "Shock", Zone::Hand);
        cast(&mut g, shock, Some(Target::Card(subject)));
        passes(&mut g);
        assert_eq!(g.state.stack.len(), 1);
        if n == 1 {
            let exact = g.object_ref(subject);
            g.grant_keyword_effects(&[subject], exact, Keywords::LIFELINK);
        } else {
            g.move_object(subject, Zone::Exile);
            g.move_object(subject, Zone::Battlefield);
        }
        settle(&mut g);
        assert_eq!(g.object_view(subject).damage, 2);
        assert_eq!(g.object_view(bystander).damage, 2 * n);
    }
    // Three recipients on the first resolution and four on the second, including the new incarnation.
    assert_eq!(g.state.players[P.index()].life, 16);
    assert_eq!(g.state.players[Q.index()].life, 30);
    let shock = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Card(subject)));
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 16);
}
#[test]
fn only_actual_damage_counts_once_per_batch_and_the_watch_expires() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &WATCH)]);
    let mut g = scenario(P);
    let subject = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let a = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let b = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    watch(&mut g, subject);
    let hit = |g: &Game, id| DamageEvent {
        source: g.damage_source(id),
        target: Target::Card(subject),
        amount: 1,
        combat: false,
        preventable: true,
    };
    let mut protected = g.clone();
    protected.add_counter(subject, CounterKind::Shield, 1);
    protected.apply_damage_batch(&[hit(&protected, a)]);
    assert!(protected.state.pending_triggers.is_empty());
    assert_eq!(protected.object_view(subject).damage, 0);
    let mut expired = g.clone();
    let turn = g.state.turn;
    for _ in 0..40 {
        if expired.state.turn != turn {
            break;
        }
        choose(&mut expired, |a| {
            matches!(
                a,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    assert_ne!(expired.state.turn, turn);
    expired.apply_damage_batch(&[hit(&expired, a)]);
    assert!(expired.state.pending_triggers.is_empty());
    g.apply_damage_batch(&[hit(&g, a), hit(&g, b)]);
    assert_eq!(g.state.pending_triggers.len(), 1);
    assert_eq!(
        g.state.pending_triggers[0]
            .damage_received
            .as_ref()
            .unwrap()
            .amount,
        2
    );
}
