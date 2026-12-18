//! Linked chapter choices and the exact first matching cast this turn.
use crate::support::*;
use crate::thb::branch;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{CardName, cards::*, engine::*};

const SAGA: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseCardName { nonland: false },
                Instruction::LinkChosenCardName,
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::FirstCastWithLinkedName,
                ability: 4,
                once: true,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 4 },
            targets: TargetPlan::NONE,
            program: &[],
        },
        TriggeredAbility {
            condition: TriggerCondition::DelayedTargetEvent,
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 2)],
        },
    ],
    ..CardRules::EMPTY
};

fn next_chapter(g: &mut Game) {
    g.begin_step(Step::Main1);
    g.prepare_triggers();
}

fn choose_name(g: &mut Game, name: &str) {
    next_chapter(g);
    act(g, Action::Pass);
    act(g, Action::Pass);
    let value = EntryChoiceValue::CardName(CardName::from_name(name).unwrap());
    branch(g, Action::ChooseEntryValue { value });
    settle(g);
}

fn shock(g: &mut Game, p: Player) {
    let spell = spawn(g, p, Card::Shock, Zone::Hand);
    g.state.priority = p;
    cast(g, spell, Some(Target::Player(p.other())));
    settle(g);
}

#[test]
fn first_matching_cast_is_linked_across_turns_and_survives_saga_departure() {
    let card = Card::from_name("Three Blind Mice").unwrap();
    let _scope = fixture_rules::activate(&[(card, &SAGA)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let saga = spawn(&mut g, p, card, Zone::Battlefield);
    g.add_counter(saga, CounterKind::Lore, 1);
    shock(&mut g, p);
    choose_name(&mut g, "Shock");
    let link: rustmage::LinkedCardName = g.observe(p.other()).linked_card_names[0];
    assert_eq!(link.source, g.object_ref(saga));
    assert_eq!(link.name.as_str(), "Shock");
    let mut earlier = g.clone();
    next_chapter(&mut earlier);
    settle(&mut earlier);
    shock(&mut earlier, p);
    assert_eq!(earlier.state.players[p.index()].cards_drawn_this_turn, 0);

    for active in [p.other(), p] {
        g.state.step = Step::End;
        g.give_priority();
        act(&mut g, Action::Pass);
        branch(&mut g, Action::Pass);
        assert_eq!(g.state.active, active);
    }
    next_chapter(&mut g);
    g.move_object(saga, Zone::Graveyard);
    settle(&mut g);
    g.state
        .players
        .iter_mut()
        .for_each(|player| player.mana = [8; 6]);
    shock(&mut g, p.other());
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
    let mut expired = g.clone();
    expired.state.step = Step::End;
    expired.give_priority();
    act(&mut expired, Action::Pass);
    act(&mut expired, Action::Pass);
    expired.state.players[p.index()].mana = [8; 6];
    shock(&mut expired, p);
    assert_eq!(expired.state.players[p.index()].cards_drawn_this_turn, 0);

    let spell = spawn(&mut g, p, Card::Shock, Zone::Hand);
    cast(&mut g, spell, Some(Target::Player(p.other())));
    assert_eq!(g.state.stack.len(), 2);
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    assert_eq!(g.object_view(spell).zone, Zone::Stack);
    settle(&mut g);
    shock(&mut g, p);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
}

#[test]
fn repeated_choices_form_one_trigger_and_do_not_cross_a_zone_change() {
    let card = Card::from_name("Three Blind Mice").unwrap();
    let _scope = fixture_rules::activate(&[(card, &SAGA)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let saga = spawn(&mut g, p, card, Zone::Battlefield);
    g.add_counter(saga, CounterKind::Lore, 1);
    choose_name(&mut g, "Shock");
    g.pay_counters(saga, &Counters::of(CounterKind::Lore, 1));
    choose_name(&mut g, "Forest");
    g.pay_counters(saga, &Counters::of(CounterKind::Lore, 1));
    choose_name(&mut g, "Grizzly Bears");
    assert_eq!(g.observe(p).linked_card_names.len(), 3);
    let mut blink = g.clone();
    blink.move_object(saga, Zone::Exile);
    blink.move_object(saga, Zone::Battlefield);
    // Resolve the fresh chapter I before simulating a skipped chapter II.
    blink.prepare_triggers();
    settle(&mut blink);
    let lore = blink.counter_count(saga, CounterKind::Lore);
    blink.add_counter(saga, CounterKind::Lore, 2 - lore);
    next_chapter(&mut blink);
    settle(&mut blink);
    shock(&mut blink, p);
    assert_eq!(blink.state.players[p.index()].cards_drawn_this_turn, 0);
    next_chapter(&mut g);
    settle(&mut g);
    shock(&mut g, p);
    let bear = spawn(&mut g, p, Card::GrizzlyBears, Zone::Hand);
    cast(&mut g, bear, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
}
