//! Card-granted exile abilities remain on their exact object independently of the grantor.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const GRANT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::MayExileHandCardWithCountdown {
            kinds: 4 | 8,
            counter: CounterKind::Page,
            amount: 3,
            generic_reduction: 4,
        }],
    ),
    ..CardRules::EMPTY
};

const COUNTER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Ability)),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};

fn pass_to(g: &mut Game, ready: impl Fn(&Game) -> bool) {
    for _ in 0..16 {
        if ready(g) {
            return;
        }
        choose(g, |action| {
            matches!(action, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("missing resolution choice");
}

fn grant(g: &mut Game, p: Player) -> CardId {
    let spell = put(g, p, "Opt", Zone::Hand);
    let card = put(g, p, "Exsanguinate", Zone::Hand);
    let unrelated = put(g, p, "Hill Giant", Zone::Hand);
    let foreign = put(g, p.other(), "Exsanguinate", Zone::Hand);
    cast(g, spell, None);
    pass_to(g, |g| {
        matches!(g.state.pending, Pending::HandCardChoice { .. })
    });
    let private = g.observe(p).hand_choice.unwrap();
    assert_eq!(private.candidates, vec![g.object_ref(card)]);
    assert!(g.observe(p.other()).hand_choice.is_none());
    for wrong in [unrelated, foreign] {
        let object = Some(g.object_ref(wrong));
        reject(g, Action::ChooseHandCard { object });
    }
    let mut declined = g.clone();
    act(&mut declined, Action::ChooseHandCard { object: None });
    settle(&mut declined);
    assert!(declined.observe(p).exile_countdowns.is_none());
    assert_eq!(declined.object_view(card).zone, Zone::Hand);
    let action = Action::ChooseHandCard {
        object: Some(g.object_ref(card)),
    };
    act(g, action);
    settle(g);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(g.counter_count(card, CounterKind::Page), 3);
    let grants = g.observe(p.other()).exile_countdowns.unwrap();
    assert_eq!(grants.len(), 1);
    assert_eq!(grants[0].object, g.object_ref(card));
    assert_eq!(grants[0].generic_reduction, 4);
    card
}

fn offer(g: &mut Game) {
    pass_to(g, |g| {
        matches!(g.state.pending, Pending::ResolutionCasts { .. })
    });
}

fn cast_action(g: &Game, card: CardId) -> Action {
    Action::CastExiledDuringResolution {
        object: g.object_ref(card),
        face: CastFace::Normal,
    }
}

#[test]
fn owner_upkeep_and_external_last_counter_use_counterable_separate_triggers() {
    let opt = Card::from_name("Opt").unwrap();
    let _scope = fixture_rules::activate(&[
        (opt, &GRANT),
        (Card::from_name("Negate").unwrap(), &COUNTER),
    ]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let card = grant(&mut g, p);
        g.state.active = p.other();
        g.begin_step(Step::Upkeep);
        assert!(g.state.pending_triggers.is_empty());
        g.state.active = p;
        g.begin_step(Step::Upkeep);
        g.give_priority();
        pass_to(&mut g, |g| {
            g.state
                .stack
                .iter()
                .any(|item| matches!(item.kind, StackKind::ExileCounterTick { .. }))
        });
        let tick = g.state.stack.last().unwrap();
        assert_eq!(
            tick.kind,
            StackKind::ExileCounterTick {
                counter: CounterKind::Page
            }
        );
        assert_eq!(tick.source.unwrap().object, g.object_ref(card));
        assert_eq!(tick.controller, p);
        settle(&mut g);
        assert_eq!(g.counter_count(card, CounterKind::Page), 2);

        g.pay_counters(card, &Counters::of(CounterKind::Page, 2));
        g.give_priority();
        pass_to(&mut g, |g| {
            g.state
                .stack
                .iter()
                .any(|item| matches!(item.kind, StackKind::ExileCounterCast { .. }))
        });
        let trigger = g.state.stack.last().unwrap();
        assert_eq!(
            trigger.kind,
            StackKind::ExileCounterCast {
                generic_reduction: 4
            }
        );
        let id = trigger.id;
        let mut countered = g.clone();
        let responder = countered.actor().unwrap();
        let counter = put(&mut countered, responder, "Negate", Zone::Hand);
        cast(&mut countered, counter, Some(Target::Stack(id)));
        settle(&mut countered);
        assert!(countered.observe(p).resolution_free_casts.is_none());
        assert_eq!(countered.object_view(card).zone, Zone::Exile);
        countered.begin_step(Step::Upkeep);
        assert!(matches!(
            countered.state.pending_triggers[0].kind,
            StackKind::ExileCounterTick { .. }
        ));
        countered.give_priority();
        pass_to(&mut countered, |g| {
            g.state
                .stack
                .iter()
                .any(|item| matches!(item.kind, StackKind::ExileCounterTick { .. }))
        });
        settle(&mut countered);
        assert_eq!(countered.counter_count(card, CounterKind::Page), 0);

        let mut stale = g.clone();
        stale.move_object(card, Zone::Hand);
        stale.move_object(card, Zone::Exile);
        settle(&mut stale);
        assert!(stale.observe(p).exile_countdowns.is_none());
        assert!(stale.observe(p).resolution_free_casts.is_none());

        g.add_counter(card, CounterKind::Page, 1);
        offer(&mut g);
        let action = cast_action(&g, card);
        assert!(g.legal_actions().contains(&action));
        act(&mut g, Action::FinishResolutionCasts);
        settle(&mut g);
        assert!(!g.legal_actions().contains(&action));
        assert_eq!(g.counter_count(card, CounterKind::Page), 1);
    }
}

#[test]
fn the_exact_paid_spell_reduces_generic_x_preserves_color_and_restores_the_offer() {
    let _scope = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &GRANT)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let card = grant(&mut g, p);
    let other = put(&mut g, p, "Exsanguinate", Zone::Exile);
    g.pay_counters(card, &Counters::of(CounterKind::Page, 3));
    g.give_priority();
    offer(&mut g);
    let action = cast_action(&g, card);
    let wrong = cast_action(&g, other);
    reject(&mut g, wrong);
    g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 4];
    reject(&mut g, action.clone());
    g.state.players[p.index()].mana = [0, 0, 2, 0, 0, 0];
    let checkpoint = g.snapshot();
    let mut indexed = g.clone();
    let ordinal = g.legal_actions().iter().position(|a| a == &action).unwrap();
    indexed.apply_index(p, indexed.revision(), ordinal).unwrap();
    act(&mut g, action.clone());
    assert_eq!(g.snapshot(), indexed.snapshot());
    for branch in [&mut g, &mut indexed] {
        reject(branch, Action::ChooseX { value: 5 });
        act(branch, Action::ChooseX { value: 4 });
        pay(branch);
        let cast = branch.state.stack.last().unwrap().cast.unwrap();
        assert_eq!(
            (cast.method, cast.origin),
            (CastMethod::Normal, Zone::Exile)
        );
        assert_eq!(cast.payment, [0, 0, 2, 0, 0, 0]);
        act(branch, Action::FinishResolutionCasts);
        settle(branch);
        assert_eq!(branch.state.players[p.other().index()].life, 16);
        assert_eq!(branch.object_view(card).zone, Zone::Graveyard);
        assert!(branch.observe(p).exile_countdowns.is_none());
    }
    assert_eq!(g.snapshot(), indexed.snapshot());
    indexed.restore(&checkpoint).unwrap();
    assert!(indexed.legal_actions().contains(&action));
}
