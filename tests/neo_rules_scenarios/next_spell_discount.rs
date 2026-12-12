use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const DISCOUNT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ReduceNextSpellCostThisTurn(1)],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn assert_discount(game: &Game, player: Player, amount: u64) {
    for viewer in [player, player.other()] {
        let row = game.observe(viewer).players[player.index()].turn_cast_grants;
        assert_eq!(row.map_or(0, |g| g.next_spell_generic_reduction), amount);
    }
}

#[test]
fn next_spell_discounts_stack_once_and_survive_failed_payment_and_source_departure() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &DISCOUNT)]);
    let player = Player::P1;
    let mut game = scenario(player);
    for _ in 0..2 {
        let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        act(
            &mut game,
            Action::Activate {
                card: source,
                ability: 0,
                target: None,
                payment: [0; 6],
                counter_payment: Counters::default(),
            },
        );
        settle(&mut game);
        game.move_object(source, Zone::Graveyard);
    }
    assert_discount(&game, player, 2);

    let opposing = put(&mut game, player.other(), "Quick Study", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, opposing, None);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().mana_spent(),
        3
    );
    settle(&mut game);
    assert_discount(&game, player, 2);

    let generic = put(&mut game, player, "Hill Giant", Zone::Hand);
    let colored = put(&mut game, player, "Shock", Zone::Hand);
    let saved = game.snapshot();
    act(&mut game, Action::AnnounceCast { card: generic });
    reject(
        &mut game,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    assert_discount(&game, player, 2);
    act(
        &mut game,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 1],
        },
    );
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().mana_spent(),
        2
    );
    assert_discount(&game, player, 0);

    game.restore(&saved).unwrap();
    cast(&mut game, colored, Some(Target::Player(player.other())));
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().mana_spent(),
        1
    );
    assert_discount(&game, player, 0);

    game.restore(&saved).unwrap();
    game.finish_cleanup();
    assert_discount(&game, player, 0);
}
