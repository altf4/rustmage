use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const PRINTED_CASUALTY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::Damage(1)],
    ),
    extras: &CardExtras {
        casualty: Some(2),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn choose_casualty_cost(game: &mut Game, instance: u16) {
    let index = game
        .observe(game.actor().unwrap())
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| row.clause == CastCostClause::Casualty(instance) && !row.paid)
        .expect("unpaid Casualty clause");
    act(
        game,
        Action::ChooseCastCost {
            clause: index.try_into().unwrap(),
        },
    );
}

fn casualty_triggers(game: &Game, player: Player) -> usize {
    let view = game.observe(player);
    view.stack
        .iter()
        .chain(&view.waiting_triggers)
        .filter(|item| item.kind == StackKind::CasualtyCopy)
        .count()
}

#[test]
fn printed_casualty_is_optional_and_creates_one_separate_retargetable_copy() {
    let definition = Card::from_name("Shock").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &PRINTED_CASUALTY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, definition, Zone::Hand);
    let payer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let too_small = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let original_target = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let new_target = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let original = Target::Card(original_target);

    act(&mut game, Action::AnnounceCast { card: source });
    let view = game.observe(player);
    let grant = view.casualty_declarations[0].grant;
    assert!(grant.printed);
    assert_eq!(grant.minimum, 2);
    assert_eq!(grant.source, game.object_ref(source));
    assert!(
        game.observe(player.other())
            .casualty_declarations
            .is_empty()
    );

    let mut decline = game.clone();
    act(&mut decline, Action::ChooseCasualty { pay: false });
    act(&mut decline, Action::ChooseTarget { target: original });
    pay(&mut decline);
    assert_eq!(casualty_triggers(&decline, player), 0);
    settle(&mut decline);
    assert_eq!(decline.object_view(original_target).damage, 1);
    assert_eq!(decline.object_view(new_target).damage, 0);
    assert_eq!(decline.object_view(payer).zone, Zone::Battlefield);

    act(&mut game, Action::ChooseCasualty { pay: true });
    act(&mut game, Action::ChooseTarget { target: original });
    pay(&mut game);
    choose_casualty_cost(&mut game, 0);
    for illegal in [too_small, new_target] {
        let object = game.object_ref(illegal);
        reject(&mut game, Action::PayCasualty { object });
    }
    let paid = Action::PayCasualty {
        object: game.object_ref(payer),
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == paid)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, paid);
    assert_eq!(game.snapshot(), indexed.snapshot());

    assert_eq!(game.object_view(payer).zone, Zone::Graveyard);
    assert_eq!(casualty_triggers(&game, player), 1);
    for _ in 0..8 {
        if matches!(game.state.pending, Pending::Retarget { .. }) {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.state.pending, Pending::Retarget { player });
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(new_target),
        },
    );
    act(&mut game, Action::FinishStackTargets);
    assert!(game.state.stack.last().unwrap().is_copy);
    settle(&mut game);
    assert_eq!(game.object_view(original_target).damage, 1);
    assert_eq!(game.object_view(new_target).damage, 1);
    assert_eq!(game.state.players[player.index()].spells_cast_this_turn, 1);
}

#[test]
fn printed_and_granted_casualty_have_independent_power_thresholds() {
    let definition = Card::from_name("Shock").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &PRINTED_CASUALTY)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, definition, Zone::Hand);
    put(
        &mut game,
        player,
        "Silverquill, the Disputant",
        Zone::Battlefield,
    );
    let large_payer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let small_payer = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let target = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);

    act(&mut game, Action::AnnounceCast { card: source });
    let declarations = game.observe(player).casualty_declarations;
    assert_eq!(declarations.len(), 2);
    assert!(declarations[0].grant.printed);
    assert!(!declarations[1].grant.printed);
    assert_eq!(declarations[1].grant.minimum, 1);
    act(&mut game, Action::ChooseCasualty { pay: true });
    act(&mut game, Action::ChooseCasualty { pay: true });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    pay(&mut game);

    for (instance, payer) in [(0, large_payer), (1, small_payer)] {
        choose_casualty_cost(&mut game, instance);
        let object = game.object_ref(payer);
        act(&mut game, Action::PayCasualty { object });
        assert_eq!(game.object_view(payer).zone, Zone::Graveyard);
    }
    assert_eq!(casualty_triggers(&game, player), 2);
}
