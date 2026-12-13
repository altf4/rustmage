use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const MILL_AND_RETURN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(4)),
            Instruction::ChooseGraveyardCreatureReturnTapped,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn mandatory_tapped_return_can_choose_a_newly_milled_creature_without_targeting() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &MILL_AND_RETURN)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let previous = put(&mut game, p, "Bear Cub", Zone::Graveyard);
    let foreign = put(&mut game, p.other(), "Bear Cub", Zone::Graveyard);
    let milled = put(&mut game, p, "Ghalta, Primal Hunger", Zone::Library);
    let land = put(&mut game, p, "Mountain", Zone::Library);
    let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
    cast(&mut game, spell, None);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    assert_eq!(game.object_view(milled).zone, Zone::Library);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(p));
    assert_eq!(game.object_view(milled).zone, Zone::Graveyard);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    assert_eq!(game.state.players[p.index()].library.len(), 6);
    reject(&mut game, Action::DeclineEffectPayment);
    for card in [foreign, land] {
        let object = game.object_ref(card);
        reject(&mut game, Action::SelectGraveyardReturn { object });
    }
    let object = game.object_ref(milled);
    let chosen = Action::SelectGraveyardReturn { object };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == chosen)
        .unwrap();
    let saved = game.snapshot();
    let mut branch = game.clone();
    branch.apply_index(p, branch.revision(), index).unwrap();
    act(&mut game, chosen);
    assert_eq!(game.snapshot(), branch.snapshot());
    assert_ne!(game.object_ref(milled), object);
    assert!(game.on_battlefield(milled) && game.object_view(milled).tapped);
    assert_eq!(game.object_view(previous).zone, Zone::Graveyard);
    branch.restore(&saved).unwrap();
    let object = branch.object_ref(previous);
    act(&mut branch, Action::SelectGraveyardReturn { object });
    assert!(branch.on_battlefield(previous) && branch.object_view(previous).tapped);
    assert_eq!(branch.object_view(milled).zone, Zone::Graveyard);
}

#[test]
fn no_eligible_creature_skips_the_choice_but_keeps_the_mill() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &MILL_AND_RETURN)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let foreign = put(&mut game, p.other(), "Bear Cub", Zone::Graveyard);
    let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].library.len(), 4);
    assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
}
