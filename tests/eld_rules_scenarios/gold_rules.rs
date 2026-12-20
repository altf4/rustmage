//! Event snapshots, optional payments and resolution order for Eldraine's shared rules.
use crate::eld::branch;
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

const ADD: Instruction = Instruction::PutCounters {
    subject: Subject::Source,
    kind: CounterKind::PlusOne,
    amount: 1,
};
const COLOR_ENTRY: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherFilteredEntersYou(EntryPredicate::CreatureWithColor(
            ChoiceColor::Green,
        )),
        targets: TargetPlan::NONE,
        program: &[
            ADD,
            Instruction::IfEnteringPowerGreaterThanSource { skip: 1 },
            ADD,
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn colored_entry_compares_live_or_departed_power_after_the_first_counter() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &COLOR_ENTRY)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let observer = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let white = put(&mut g, p, "Novice Inspector", Zone::Hand);
    cast(&mut g, white, None);
    settle(&mut g);
    assert_eq!(stats(&g, observer), (1, 1));

    let green = put(&mut g, p, "Bear Cub", Zone::Hand);
    cast(&mut g, green, None);
    passes(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    let mut equal = g.clone();
    settle(&mut equal);
    assert_eq!(stats(&equal, observer), (2, 2));

    let boost = put(&mut g, p, "Giant Growth", Zone::Hand);
    cast(&mut g, boost, Some(Target::Card(green)));
    passes(&mut g);
    assert_eq!(stats(&g, green), (5, 5));
    let mut departed = g.clone();
    departed.move_object(green, Zone::Exile);
    departed.move_object(green, Zone::Battlefield);
    for game in [&mut g, &mut departed] {
        settle(game);
        assert_eq!(stats(game, observer), (3, 3));
    }
}

const GRAVE_GAIN: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::LifeGained {
                first_only: true,
                own_turn: false,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn graveyard_life_observers_track_the_first_event_and_exact_incarnation() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GRAVE_GAIN)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let observer = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let other = put(&mut g, p.other(), "Grizzly Bears", Zone::Graveyard);
    let spell = put(&mut g, p, "Revitalize", Zone::Hand);
    cast(&mut g, spell, None);
    passes(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    let mut stale = g.clone();
    stale.move_object(observer, Zone::Exile);
    stale.move_object(observer, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(observer).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(observer).zone, Zone::Hand);
    assert_eq!(g.object_view(other).zone, Zone::Graveyard);
    g.move_object(observer, Zone::Graveyard);
    let second = put(&mut g, p, "Revitalize", Zone::Hand);
    cast(&mut g, second, None);
    settle(&mut g);
    assert_eq!(g.object_view(observer).zone, Zone::Graveyard);
}

const OFFER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::SacrificeAsCost,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 16,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                amount: 2,
                optional_skip: Some(2),
            },
            Instruction::GainLife(PlayerSet::Controller, 5),
            Instruction::Skip(1),
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn optional_noncreature_payment_is_exact_and_committed_as_one_batch() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &OFFER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let one = put(&mut g, p, "Prophetic Prism", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Prophetic Prism", Zone::Battlefield);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    let life = g.state.players[p.index()].life;
    let mut short = g.clone();
    cast(&mut short, spell, None);
    settle(&mut short);
    assert_eq!(short.state.players[p.index()].life, life + 1);
    assert_eq!(short.object_view(one).zone, Zone::Battlefield);

    let two = put(&mut g, p, "Prophetic Prism", Zone::Battlefield);
    cast(&mut g, spell, None);
    passes(&mut g);
    let select = |card| Action::ChooseEffectObject {
        object: g.object_ref(card),
    };
    let choices = [select(one), select(two), select(other)];
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    settle(&mut decline);
    assert_eq!(decline.state.players[p.index()].life, life + 1);
    reject(&mut g, choices[2].clone());
    branch(&mut g, choices[0].clone());
    assert_eq!(g.object_view(one).zone, Zone::Battlefield);
    reject(&mut g, choices[0].clone());
    branch(&mut g, choices[1].clone());
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, life + 5);
    for card in [one, two] {
        assert_eq!(decline.object_view(card).zone, Zone::Battlefield);
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    }
}
