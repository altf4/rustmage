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

#[test]
fn only_the_original_chapter_holds_a_completed_saga_on_the_battlefield() {
    use crate::thb::aim;
    let p = Player::P0;
    let mut g = scenario(p);
    let weaver = put(&mut g, p, "Weaver of Harmony", Zone::Battlefield);
    let saga = put(&mut g, p, "The Birth of Meletis", Zone::Battlefield);
    g.state.objects[saga as usize].counters.lore = 2;
    next_chapter(&mut g);
    let original = g.state.stack.last().unwrap().id;
    act(
        &mut g,
        Action::AnnounceActivate {
            card: weaver,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    aim(&mut g, Target::Stack(original));
    pay(&mut g);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.state.stack.len(), 2);
    let copy = g.state.stack.last().unwrap();
    assert!(copy.is_copy && copy.id != original);
    let copy = copy.id;

    for (counter, kept) in [(copy, true), (original, false)] {
        let mut child = g.clone();
        let answer = put(&mut child, p, "Defabricate", Zone::Hand);
        act(&mut child, Action::AnnounceCast { card: answer });
        act(&mut child, Action::ChooseMode { mode: 1 });
        aim(&mut child, Target::Stack(counter));
        pay(&mut child);
        act(&mut child, Action::Pass);
        branch(&mut child, Action::Pass);
        assert_eq!(child.state.stack.len(), 1);
        assert_eq!(child.state.stack[0].is_copy, !kept);
        assert_eq!(child.on_battlefield(saga), kept);
        assert_eq!(child.state.players[p.index()].life, STARTING_LIFE);
        settle(&mut child);
        assert_eq!(child.object_view(saga).zone, Zone::Graveyard);
        assert_eq!(child.state.players[p.index()].life, STARTING_LIFE + 2);
    }
}

#[test]
fn public_top_reveal_compares_the_chosen_name_before_the_payoff() {
    const LOCK: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseCardName { nonland: false },
                Instruction::RevealTopIfChosenName { skip: 2 },
                Instruction::SacrificeSource,
                Instruction::Draw(PlayerSet::Controller, 3),
            ],
            sorcery: true,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        }],
        ..CardRules::EMPTY
    };

    let lock = Card::from_name("Treasure Map").unwrap();
    let _scope = fixture_rules::activate(&[(lock, &LOCK)]);
    let player = Player::P0;
    let mut original = scenario(player);
    let source = spawn(&mut original, player, lock, Zone::Battlefield);
    let second = put(&mut original, player, "Forest", Zone::Library);
    let first = put(&mut original, player, "Island", Zone::Library);
    let top = put(&mut original, player, "Shock", Zone::Library);
    act(
        &mut original,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(original.state.pending, Pending::PayCosts { .. }) {
        pay(&mut original);
    }

    for (name, matching, destroys_source) in [
        ("Lightning Strike", false, false),
        ("Shock", true, false),
        ("Shock", true, true),
    ] {
        let mut game = original.clone();
        if destroys_source {
            game.move_object(source, Zone::Exile);
        }
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert!(matches!(game.state.pending, Pending::CardName { .. }));
        assert!(game.observe(player.other()).last_library_reveal.is_none());
        assert!(game.observe(player).last_library_reveal.is_none());

        let value = EntryChoiceValue::CardName(CardName::from_name(name).unwrap());
        branch(&mut game, Action::ChooseEntryValue { value });
        let reveal = game.observe(player.other()).last_library_reveal.unwrap();
        assert_eq!(reveal.revealed.card, Card::Shock);
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            if matching { 3 } else { 0 },
        );
        for card in [top, first, second] {
            assert_eq!(
                game.object_view(card).zone,
                if matching { Zone::Hand } else { Zone::Library },
            );
        }
        let expected_source = match (matching, destroys_source) {
            (_, true) => Zone::Exile,
            (true, false) => Zone::Graveyard,
            (false, false) => Zone::Battlefield,
        };
        assert_eq!(game.object_view(source).zone, expected_source);
    }
}
