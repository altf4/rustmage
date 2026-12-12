use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const TRAINEE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::TRAINING,
        TriggeredAbility {
            condition: TriggerCondition::SelfTrains,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
        },
    ],
    ..CardRules::EMPTY
};
const BARRIER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CounterProhibition(1)],
    }],
    ..CardRules::EMPTY
};

fn declare(game: &mut Game, attackers: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

#[test]
fn training_compares_only_declared_attackers_and_remembers_the_attack_event() {
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &TRAINEE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let trainee = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let equal = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let stronger = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let initial = g.snapshot();
    declare(&mut g, &[trainee, equal]);
    assert!(g.state.stack.is_empty());
    g.restore(&initial).unwrap();
    declare(&mut g, &[trainee, stronger]);
    assert_eq!(g.state.stack.len(), 1);
    g.move_object(stronger, Zone::Graveyard);
    let mut blinked = g.clone();
    blinked.move_object(trainee, Zone::Exile);
    blinked.move_object(trainee, Zone::Battlefield);
    settle(&mut blinked);
    assert_eq!(blinked.counter_count(trainee, CounterKind::PlusOne), 0);
    assert_eq!(blinked.state.players[p.index()].life, 20);
    settle(&mut g);
    assert_eq!(g.counter_count(trainee, CounterKind::PlusOne), 1);
    assert_eq!(g.state.players[p.index()].life, 23);
}

#[test]
fn preventing_the_training_counter_prevents_the_separate_trained_trigger() {
    let p = Player::P1;
    let artifact = Card::from_name("Short Bow").unwrap();
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &TRAINEE), (artifact, &BARRIER)]);
    let mut g = scenario(p);
    let trainee = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let stronger = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    declare(&mut g, &[trainee, stronger]);
    assert_eq!(g.state.stack.len(), 1);
    spawn(&mut g, p.other(), artifact, Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.counter_count(trainee, CounterKind::PlusOne), 0);
    assert_eq!(g.state.players[p.index()].life, 20);
}
