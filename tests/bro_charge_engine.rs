use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const CHARGE: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    cost: ActivationCost {
        mana_component: true,
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[
        Instruction::ActivationXWithMinimum {
            symbols: 2,
            minimum: 0,
        },
        Instruction::PutCountersScaled {
            subject: Subject::Source,
            kind: CounterKind::Charge,
            amount: AmountValue::ChosenX,
        },
    ],
    sorcery: false,
    once_per_turn: false,
};
const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        CHARGE,
        ActivatedAbility {
            cost: ActivationCost {
                mana_component: true,
                tap: true,
                sacrifice: true,
                generic: 3,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::DestroyManaValueExactly {
                kinds: u16::MAX,
                excluded: 2,
                amount: AmountValue::SourceCounterQuantity(CounterKind::Charge),
            }],
            ..CHARGE
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn twice_x_and_a_sacrificed_sources_exact_charge_count_are_independent() {
    let land = Card::from_name("Hidden Cataract").unwrap();
    let _rules = fixture_rules::activate(&[(land, &RULES)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, land, Zone::Battlefield);
    let one = put(&mut game, player, "Candy Trail", Zone::Battlefield);
    let two = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let zero = put(&mut game, player.other(), "Forest", Zone::Battlefield);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 4];
    let announce = |ability| Action::AnnounceActivate {
        card: source,
        ability,
        counter_payment: Counters::default(),
    };
    act(&mut game, announce(0));
    assert!(game.observe(player.other()).x_choice.is_none());
    reject(&mut game, Action::ChooseX { value: 3 });
    let saved = game.snapshot();
    act(&mut game, Action::ChooseX { value: 0 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].mana[5], 4);
    assert_eq!(game.counter_count(source, CounterKind::Charge), 0);
    game.restore(&saved).unwrap();
    act(&mut game, Action::ChooseX { value: 2 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].mana[5], 0);
    assert_eq!(game.counter_count(source, CounterKind::Charge), 2);
    game.state.objects[source as usize].tapped = false;
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 3];
    act(&mut game, announce(1));
    pay(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    game.move_object(source, Zone::Battlefield);
    game.add_counter(source, CounterKind::Charge, 1);
    settle(&mut game);
    assert_eq!(game.object_view(two).zone, Zone::Graveyard);
    for id in [source, zero, one] {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    }
}
