//! A private hand deployment grants ongoing haste and creates an independent exact sacrifice trigger.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const DEPLOY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PutHandPermanentHasteSacrifice(
            SearchFilter::Artifact,
        )],
    ),
    ..CardRules::EMPTY
};

#[test]
fn noncreature_artifacts_gain_haste_and_only_the_same_incarnation_is_sacrificed() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &DEPLOY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    let bow = put(&mut game, player, "Short Bow", Zone::Hand);
    let wrong = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(game.effect_choice_view(player.other()).is_none());
    let bad = Action::PutHandPermanent {
        object: game.object_ref(wrong),
    };
    reject(&mut game, bad);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineHandEntry);
    settle(&mut declined);
    assert_eq!(declined.object_view(bow).zone, Zone::Hand);
    assert!(declined.observe(player).delayed_sacrifices.is_empty());

    let good = Action::PutHandPermanent {
        object: game.object_ref(bow),
    };
    act(&mut game, good);
    settle(&mut game);
    assert_eq!(game.object_view(bow).zone, Zone::Battlefield);
    assert!(game.keywords(bow).contains(Keywords::HASTE));
    assert!(!game.object_view(bow).is_creature());
    game.move_object(spell, Zone::Exile);
    let returned = game.object_ref(bow);
    let mut blinked = game.clone();
    blinked.move_object(bow, Zone::Exile);
    blinked.move_object(bow, Zone::Battlefield);
    assert_ne!(blinked.object_ref(bow), returned);
    assert!(!blinked.keywords(bow).contains(Keywords::HASTE));
    for branch in [&mut game, &mut blinked] {
        branch.state.active = player.other();
        branch.state.priority = player.other();
        branch.state.step = Step::Main2;
        act(branch, Action::Pass);
        act(branch, Action::Pass);
        settle(branch);
    }
    assert_eq!(game.object_view(bow).zone, Zone::Graveyard);
    assert_eq!(blinked.object_view(bow).zone, Zone::Battlefield);
}
