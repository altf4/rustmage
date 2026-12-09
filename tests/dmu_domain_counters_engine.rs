use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

mod support;
use support::*;

const COUNTERS_ON_TAP: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesTapped,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutControlledCreatureCountersBelowToughness {
            threshold: AmountValue::Stat(StatValue::ControllerDomain),
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn counters_use_live_domain_and_a_strict_toughness_threshold() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &COUNTERS_ON_TAP)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let low = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let high = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
    let opposing = put(
        &mut game,
        player.other(),
        "Llanowar Elves",
        Zone::Battlefield,
    );
    for name in ["Commercial District", "Forest"] {
        put(&mut game, player, name, Zone::Battlefield);
    }

    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);

    let mut higher_domain = game.clone();
    put(&mut higher_domain, player, "Swamp", Zone::Battlefield);
    for (game, expected) in [(&mut game, 0), (&mut higher_domain, 1)] {
        settle(game);
        assert_eq!(game.counter_count(low, CounterKind::PlusOne), 1);
        assert_eq!(game.counter_count(source, CounterKind::PlusOne), expected);
        assert_eq!(game.counter_count(high, CounterKind::PlusOne), 0);
        assert_eq!(game.counter_count(opposing, CounterKind::PlusOne), 0);
    }
}
