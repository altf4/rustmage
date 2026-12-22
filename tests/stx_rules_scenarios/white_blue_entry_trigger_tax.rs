use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const TAX: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PermanentEntryCausedAbilityToTrigger,
        targets: TargetPlan::NONE,
        program: &[Instruction::CounterUnlessPay {
            cost: ManaCost {
                colored: [0; 6],
                generic: 2,
            },
            subject: CounterSubject::RelatedAbilityController,
            exile: false,
            unpaid_skip: 0,
        }],
    }],
    ..CardRules::EMPTY
};
const LANDFALL: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LandEntersYou,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
    }],
    ..CardRules::EMPTY
};
const ENTER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
    }],
    enters: InitialCounters {
        plus_one: 2,
        ..CardRules::EMPTY.enters
    },
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Ability),
        &[Instruction::CopyTargetAbility { group: 0 }],
    ),
    ..CardRules::EMPTY
};

const FIRST_DAY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ScheduleTurnTrigger {
            event: TurnCallbackEvent::CreatureEntry,
            ability: 0,
            once: false,
        }],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedTargetEvent,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PutCounters {
                subject: Subject::Entering,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Entering,
                keywords: Keywords::HASTE,
            },
        ],
    }],
    ..CardRules::EMPTY
};
const TWO_TOKENS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            token: Card::DrakeToken,
            amount: 2,
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};

fn order(game: &mut Game) {
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |a| matches!(a, Action::PutTrigger { .. }));
    }
}
fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn norn_and_konrad() {
    let p = Player::P0;
    let q = p.other();
    let mut observed = vec![];
    for provider in [
        None,
        Some((p, "Hushbringer")),
        Some((p, "Elesh Norn, Mother of Machines")),
        Some((q, "Elesh Norn, Mother of Machines")),
    ] {
        let mut g = scenario(p);
        put(&mut g, p, "Syr Konrad, the Grim", Zone::Battlefield);
        if let Some((player, name)) = provider {
            put(&mut g, player, name, Zone::Battlefield);
        }
        let bear = put(&mut g, p, "Bear Cub", Zone::Graveyard);
        let spell = put(&mut g, p, "Zombify", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(bear)));
        pass_pair(&mut g);
        assert_eq!(g.object_view(bear).zone, Zone::Battlefield);
        order(&mut g);
        settle(&mut g);
        observed.push(g.state.players[q.index()].life);
    }
    assert_eq!(observed, [19, 20, 18, 20]);
}

#[test]
fn proctor_sees_graveyard_departure_caused_by_entry() {
    let p = Player::P0;
    let q = Player::P1;
    for name in ["Spirited Companion", "Bear Cub"] {
        let mut g = scenario(p);
        put(&mut g, q, "Strict Proctor", Zone::Battlefield);
        if name == "Bear Cub" {
            put(&mut g, p, "Syr Konrad, the Grim", Zone::Battlefield);
        }
        let card = put(&mut g, p, name, Zone::Graveyard);
        let spell = put(&mut g, p, "Zombify", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(card)));
        for _ in 0..4 {
            act(&mut g, Action::Pass);
        }
        assert_eq!(g.object_view(card).zone, Zone::Battlefield);
        let tax = g.observe(p).resolution_payment;
        assert_eq!(
            tax.map(|pay| (pay.payer, pay.cost.generic)),
            Some((p, 2)),
            "{name}"
        );
        act(&mut g, Action::DeclineResolutionMana);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
        assert_eq!(g.state.players[q.index()].life, 20);
    }
}

#[test]
fn playing_a_land_from_the_graveyard_triggers_both_twice() {
    let p = Player::P0;
    let mut observed = Vec::new();
    for extra in [None, Some("Ancient Greenwarden"), Some("Traveling Chocobo")] {
        let mut g = scenario(p);
        put(&mut g, p, "Perennial Behemoth", Zone::Battlefield);
        if let Some(name) = extra {
            put(&mut g, p, name, Zone::Battlefield);
        }
        let insect = put(&mut g, p, "Kazandu Nectarpot", Zone::Battlefield);
        let geist = put(&mut g, p, "Willow Geist", Zone::Battlefield);
        let land = put(&mut g, p, "Forest", Zone::Graveyard);
        act(&mut g, Action::PlayLand { card: land });
        let counts = [insect, geist].map(|id| {
            g.state
                .stack
                .iter()
                .chain(&g.state.ordering_triggers)
                .filter(|item| item.source.is_some_and(|s| s.id == id))
                .count()
        });
        order(&mut g);
        settle(&mut g);
        let expected = if extra.is_some() { 3 } else { 2 };
        assert_eq!(stats(&g, geist), (expected, expected));
        observed.push(counts);
    }
    assert_eq!(observed, [[1, 1], [2, 2], [2, 2]]);
}

#[test]
fn returning_to_hand_does_not_count_as_an_entry() {
    let p = Player::P0;
    for controller in [p, p.other()] {
        let mut g = scenario(p);
        put(
            &mut g,
            controller,
            "Elesh Norn, Mother of Machines",
            Zone::Battlefield,
        );
        put(&mut g, p.other(), "Strict Proctor", Zone::Battlefield);
        put(&mut g, p, "Syr Konrad, the Grim", Zone::Battlefield);
        let geist = put(&mut g, p, "Willow Geist", Zone::Battlefield);
        let bear = put(&mut g, p, "Bear Cub", Zone::Graveyard);
        let spell = put(&mut g, p, "Dryad's Revival", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(bear)));
        pass_pair(&mut g);
        order(&mut g);
        assert_eq!(g.state.stack.len(), 2);
        settle(&mut g);
        assert_eq!(g.object_view(bear).zone, Zone::Hand);
        assert_eq!(stats(&g, geist), (2, 2));
        assert_eq!(g.state.players[p.other().index()].life, 19);
    }
}

#[test]
fn each_creature_entering_in_a_batch_gets_an_independently_taxed_turn_callback() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &TAX),
        (Card::Divination, &FIRST_DAY),
        (opt, &TWO_TOKENS),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let proctor = spawn(&mut game, p.other(), Card::HillGiant, Zone::Battlefield);
    let first_day = spawn(&mut game, p, Card::Divination, Zone::Hand);
    cast(&mut game, first_day, None);
    settle(&mut game);
    let pair = spawn(&mut game, p, opt, Zone::Hand);
    cast(&mut game, pair, None);
    pass_pair(&mut game);
    order(&mut game);
    assert_eq!(game.state.stack.len(), 4);
    let mut entrants = Vec::new();
    for pay in [false, true] {
        let tax = game.state.stack.last().unwrap();
        assert_eq!(tax.source.unwrap().id, proctor);
        let victim = tax.related_stack.unwrap().id;
        let trigger = game.state.stack.iter().find(|s| s.id == victim).unwrap();
        let entrant = trigger.entering_object.unwrap().card;
        entrants.push(entrant);
        pass_pair(&mut game);
        let request = game.observe(p).resolution_payment.unwrap();
        assert_eq!(
            (request.payer, request.victim, request.cost.generic),
            (p, Some(victim), 2)
        );
        if pay {
            choose(&mut game, |a| matches!(a, Action::PayResolutionMana { .. }));
        } else {
            act(&mut game, Action::DeclineResolutionMana);
        }
    }
    settle(&mut game);
    assert_ne!(entrants[0], entrants[1]);
    for (index, id) in entrants.into_iter().enumerate() {
        assert_eq!(game.counter_count(id, CounterKind::PlusOne), index as u64);
        assert_eq!(game.keywords(id).contains(Keywords::HASTE), index == 1);
    }
}

#[test]
fn landfall_occurrences_receive_separate_untargeted_taxes_above_both_and_their_controller_can_tap_for_one()
 {
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &TAX), (Card::GrizzlyBears, &LANDFALL)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let proctor = spawn(&mut game, p.other(), Card::HillGiant, Zone::Battlefield);
    let watcher = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    put(
        &mut game,
        p,
        "Elesh Norn, Mother of Machines",
        Zone::Battlefield,
    );
    let first = spawn(&mut game, p, Card::Forest, Zone::Battlefield);
    let land = spawn(&mut game, p, Card::Forest, Zone::Hand);
    game.state.players[p.index()].mana = [0; 6];
    act(&mut game, Action::PlayLand { card: land });
    order(&mut game);
    assert_eq!(game.state.stack.len(), 4);
    let affected: Vec<_> = game.state.stack[..2]
        .iter()
        .map(|s| {
            assert_eq!(s.source.unwrap().id, watcher);
            s.id
        })
        .collect();
    let linked: Vec<_> = game.state.stack[2..]
        .iter()
        .map(|s| {
            assert_eq!(s.source.unwrap().id, proctor);
            assert!(s.targets.is_empty());
            s.related_stack.unwrap().id
        })
        .collect();
    assert_ne!(linked[0], linked[1]);
    assert!(linked.iter().all(|id| affected.contains(id)));
    pass_pair(&mut game);
    let request = game.observe(p).resolution_payment.unwrap();
    assert_eq!(request.payer, p);
    assert_eq!(request.victim, Some(linked[1]));
    assert_eq!(request.cost.generic, 2);
    let saved = game.snapshot();
    let mut indexed = game.clone();
    let decline = Action::DeclineResolutionMana;
    let i = game
        .legal_actions()
        .iter()
        .position(|a| a == &decline)
        .unwrap();
    indexed.apply_index(p, indexed.revision(), i).unwrap();
    act(&mut game, decline);
    assert_eq!(indexed.snapshot(), game.snapshot());
    assert!(game.state.stack.iter().all(|s| s.id != linked[1]));
    pass_pair(&mut game);
    assert_eq!(
        game.observe(p).resolution_payment.unwrap().victim,
        Some(linked[0])
    );
    act(&mut game, Action::TapMana { card: first });
    act(&mut game, Action::TapMana { card: land });
    choose(&mut game, |a| matches!(a, Action::PayResolutionMana { .. }));
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 23);
    indexed.restore(&saved).unwrap();
    assert!(!indexed.object_view(first).tapped);
    assert!(!indexed.object_view(land).tapped);
}

#[test]
fn entry_replacements_are_unaffected_and_copying_a_trigger_does_not_retrigger_the_departed_observer()
 {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &TAX),
        (Card::GrizzlyBears, &ENTER),
        (opt, &COPY),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let proctor = spawn(&mut game, p.other(), Card::HillGiant, Zone::Battlefield);
    let creature = spawn(&mut game, p, Card::GrizzlyBears, Zone::Hand);
    let copy = spawn(&mut game, p, opt, Zone::Hand);
    let bounce = put(&mut game, p, "Unsummon", Zone::Hand);
    cast(&mut game, creature, None);
    pass_pair(&mut game);
    assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 2);
    assert_eq!(
        game.state.stack.len(),
        2,
        "only the actual entry trigger is taxed"
    );
    let target = game.state.stack[0].id;
    cast(&mut game, copy, Some(Target::Stack(target)));
    pass_pair(&mut game);
    assert_eq!(game.state.stack.len(), 3);
    assert!(game.state.stack.last().unwrap().is_copy);
    pass_pair(&mut game);
    assert_eq!(game.state.players[p.index()].life, 23);
    cast(&mut game, bounce, Some(Target::Card(proctor)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(proctor).zone, Zone::Hand);
    pass_pair(&mut game);
    assert_eq!(
        game.observe(p).resolution_payment.unwrap().victim,
        Some(target)
    );
    act(&mut game, Action::DeclineResolutionMana);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 23);
    assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 2);
}
