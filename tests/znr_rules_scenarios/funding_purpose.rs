//! A live cost prohibition may change during the mana-ability window.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const CREATURE_LANDS: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::ControlledNontokenCreaturesGainLandType(BasicLandType::Forest),
        ],
    }],
    ..CardRules::EMPTY
};
const PROHIBITION: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CantPayLifeOrSacrificeNonlandsForSpellsOrAbilities],
    }],
    ..CardRules::EMPTY
};

fn sacrifice(game: &Game, card: CardId) -> Action {
    Action::ChooseAdditionalCost {
        object: game.object_ref(card),
    }
}

#[test]
fn the_reserved_artifact_can_be_paid_after_mana_removes_the_prohibition() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &CREATURE_LANDS),
        (Card::HillGiant, &PROHIBITION),
    ]);
    let p = Player::P1;
    let mut game = scenario(p);
    let enabler = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let prohibition = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let other_creature = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let altar = put(&mut game, p, "Transmogrant Altar", Zone::Battlefield);
    let spell = put(&mut game, p, "Splitting the Powerstone", Zone::Hand);
    game.state.players[p.index()].mana = [0, 1, 1, 0, 0, 0];
    assert_ne!(game.object_view(prohibition).kinds & 2, 0);
    assert_eq!(game.object_view(altar).kinds & 2, 0);
    let announce = Action::AnnounceCast { card: spell };

    let mut still_prohibited = game.clone();
    still_prohibited.move_object(enabler, Zone::Exile);
    still_prohibited.state.players[p.index()].mana[5] = 3;
    reject(&mut still_prohibited, announce.clone());
    assert!(still_prohibited.on_battlefield(prohibition));
    assert!(still_prohibited.on_battlefield(altar));

    act(&mut game, announce);
    let reserve = sacrifice(&game, altar);
    act(&mut game, reserve);
    assert!(game.on_battlefield(altar));
    assert!(game.on_battlefield(prohibition));
    act(
        &mut game,
        Action::AnnounceMana {
            card: altar,
            ability: 0,
            counter_payment: Counters::default(),
            production: [0, 0, 0, 0, 0, 3],
        },
    );
    let wrong = sacrifice(&game, other_creature);
    reject(&mut game, wrong);
    let release = sacrifice(&game, prohibition);
    let checkpoint = game.snapshot();
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| action == &release)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(p, revision, index).unwrap();
    act(&mut game, release.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(
        indexed.apply_index(p, revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut indexed, release);
    for branch in [&mut game, &mut indexed] {
        pay(branch);
        assert_eq!(branch.object_view(prohibition).zone, Zone::Graveyard);
        assert!(branch.on_battlefield(altar) && branch.object_view(altar).tapped);
        assert_eq!(branch.state.players[p.index()].mana, [0, 1, 0, 0, 0, 3]);
        pay(branch);
        assert_eq!(branch.object_view(altar).zone, Zone::Graveyard);
        assert_eq!(branch.object_view(spell).zone, Zone::Stack);
        assert_eq!(branch.state.players[p.index()].mana, [0, 0, 0, 0, 0, 1]);
        settle(branch);
        assert_eq!(branch.object_view(spell).zone, Zone::Graveyard);
    }
    assert_eq!(game.snapshot(), indexed.snapshot());
}
