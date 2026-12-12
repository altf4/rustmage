use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const CREATE_AND_DISTRIBUTE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokensScaledRememberEntrants {
                token: Card::DrakeToken,
                amount: AmountValue::Fixed(2),
                tapped: false,
            },
            Instruction::DistributeCreatureCounterKindsToRememberedEntrants,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn mixed_counter_kinds_can_be_assigned_to_the_same_exact_new_token() {
    let definition = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &CREATE_AND_DISTRIBUTE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let bearer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let old_token =
        game.create_token_batch_capture(player, Card::DrakeToken, 1, false, None, true)[0];
    let enemy = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    game.add_counter(bearer, CounterKind::PlusOne, 2);
    game.add_counter(old_token.card, CounterKind::Shield, 2);
    game.add_counter(enemy, CounterKind::Stun, 1);

    let source = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, source, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    reject(&mut game, Action::ChooseEffectObject { object: old_token });
    let choices: Vec<_> = game
        .legal_actions()
        .into_iter()
        .filter_map(|action| match action {
            Action::ChooseEffectObject { object } => Some(object),
            _ => None,
        })
        .collect();
    let [first, second] = choices.as_slice() else {
        panic!("expected the exact two entrants");
    };
    act(&mut game, Action::ChooseEffectObject { object: *first });
    assert_eq!(game.counter_count(first.card, CounterKind::PlusOne), 0);
    let mut split = game.clone();
    act(&mut game, Action::ChooseEffectObject { object: *first });
    act(&mut split, Action::ChooseEffectObject { object: *second });
    assert_eq!(game.counter_count(first.card, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(first.card, CounterKind::Shield), 1);
    assert_eq!(game.counter_count(first.card, CounterKind::Stun), 0);
    assert_eq!(split.counter_count(first.card, CounterKind::Shield), 0);
    assert_eq!(split.counter_count(second.card, CounterKind::Shield), 1);
}
