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

const EQUIPPED_WARRIOR_KEYWORDS: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledEquippedSubtypeKeywords {
            subtype: "Warrior",
            keywords: Keywords::DOUBLE_STRIKE,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn the_equipped_subtype_grant_tracks_the_recipient_and_live_attachments() {
    use rustmage_core::engine::funding::{FundingGoal, FundingState};

    let _rules = fixture_rules::activate(&[(Card::HillGiant, &EQUIPPED_WARRIOR_KEYWORDS)]);
    let p = Player::P0;
    let mut game = scenario(p);
    spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let warrior = put(&mut game, p, "Battershield Warrior", Zone::Battlefield);
    let unequipped = put(&mut game, p, "Battershield Warrior", Zone::Battlefield);
    let opponent = put(
        &mut game,
        p.other(),
        "Battershield Warrior",
        Zone::Battlefield,
    );
    let bear = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let foreign_boots = put(&mut game, p.other(), "Swiftfoot Boots", Zone::Battlefield);
    let boots = put(&mut game, p, "Swiftfoot Boots", Zone::Battlefield);
    let bow = put(&mut game, p, "Short Bow", Zone::Battlefield);
    for (equipment, recipient) in [(foreign_boots, warrior), (boots, opponent), (bow, bear)] {
        assert!(game.attach_equipment(game.object_ref(equipment), game.object_ref(recipient)));
    }
    let recipients = [warrior, unequipped, opponent, bear];
    let actual =
        |game: &Game| recipients.map(|id| game.keywords(id).contains(Keywords::DOUBLE_STRIKE));
    assert_eq!(actual(&game), [true, false, false, false]);

    let aura = put(&mut game, p, "Arachnoform", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(bear)));
    settle(&mut game);
    assert!(game.has_subtype(bear, "Warrior"));
    assert_eq!(actual(&game), [true, false, false, true]);

    let departures = vec![
        game.entry_move(aura, Zone::Exile, false),
        game.entry_move(foreign_boots, Zone::Exile, false),
    ];
    let goal = FundingGoal {
        actor: p,
        required: [0; 6],
        generic: 0,
        reserve: None,
        source: None,
    };
    let funding = FundingState::from_game(&game, &goal);
    let read_projection = |world: &FundingState<'_>| {
        let query = characteristic_query::CharacteristicQuery::in_world(world);
        recipients.map(|id| query.keywords(id).contains(Keywords::DOUBLE_STRIKE))
    };
    assert_eq!(read_projection(&funding), actual(&game));
    let mut projected = None;
    funding.visit_entry_moves(departures.clone(), true, None, &mut |world| {
        projected = Some(read_projection(world));
        true
    });
    game.stage_entries(departures, None);
    game.advance_entries();
    assert_eq!(projected, Some([false; 4]));
    assert_eq!(actual(&game), [false; 4]);
}
