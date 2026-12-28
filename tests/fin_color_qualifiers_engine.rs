use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const BOUNCE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 0,
                relation: 1,
                other: false,
                nonland: true,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::ColorCount(ColorCount::OtherThan(2)),
        })),
        &[Instruction::ReturnToHand],
    ),
    ..CardRules::EMPTY
};

const PICK_AFTER_TWO_COLORS: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::ColorCount(ColorCount::Exactly(2)),
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(3),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::ColorCount(ColorCount::Exactly(2)),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
        ))],
    }],
    ..CardRules::EMPTY
};

#[test]
fn other_than_two_colors_is_live_at_announcement_and_resolution() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &BOUNCE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    let [none, one, two, three] =
        std::array::from_fn(|_| put(&mut game, player.other(), "Bear Cub", Zone::Battlefield));
    for (object, colors) in [(none, 0), (one, 1), (two, 3), (three, 7)] {
        game.set_color_effects(&[object], colors, AnimationDuration::EndOfTurn);
    }
    let yours = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let land = put(&mut game, player.other(), "Forest", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: spell });
    let target = |card| Action::ChooseTarget {
        target: Target::Card(card),
    };
    for card in [none, one, three] {
        assert!(game.legal_actions().contains(&target(card)));
    }
    for card in [two, yours, land] {
        reject(&mut game, target(card));
    }
    act(&mut game, target(three));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    let mut recolored = game.clone();
    recolored.set_color_effects(&[three], 3, AnimationDuration::EndOfTurn);
    settle(&mut recolored);
    assert_eq!(recolored.object_view(three).zone, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.object_view(three).zone, Zone::Hand);
}

#[test]
fn exact_color_trigger_uses_the_cast_face_and_library_pick_uses_the_card() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PICK_AFTER_TWO_COLORS)]);
    let player = Player::P1;
    let mut game = scenario(player);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let cast_face = put(&mut game, player, "Tony Stark", Zone::Hand);
    let colorless = put(&mut game, player, "Short Bow", Zone::Hand);
    let tri_color = put(&mut game, player, "Muldrotha, the Gravetide", Zone::Hand);
    let buried = put(&mut game, player, "Kraum, Violent Cacophony", Zone::Library);
    let triple = put(&mut game, player, "Muldrotha, the Gravetide", Zone::Library);
    let chosen = put(&mut game, player, "Kraum, Violent Cacophony", Zone::Library);
    let modal = put(&mut game, player, "Tony Stark", Zone::Library);
    for spell in [cast_face, colorless, tri_color] {
        let mut branch = game.clone();
        cast(&mut branch, spell, None);
        settle(&mut branch);
        assert_eq!(branch.object_view(spell).zone, Zone::Battlefield);
        assert_eq!(
            branch.state.players[player.index()].library.last(),
            Some(&modal)
        );
    }

    let foreign = game.state.players[player.other().index()].library.clone();
    act(&mut game, Action::AnnounceBack { card: cast_face });
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let selection = game.observe(player).library_selection.unwrap();
    assert_eq!(selection.candidates, [game.object_ref(chosen)]);
    assert_eq!(selection.remaining.len(), 3);
    assert!(game.observe(player.other()).library_selection.is_none());
    for card in [modal, triple, buried] {
        reject(&mut game, Action::SelectLibrary { card });
    }
    act(&mut game, Action::SelectLibrary { card: chosen });
    let finish = Action::FinishLibrarySelection;
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &finish)
        .unwrap();
    let saved = game.snapshot();
    let mut indexed = game.clone();
    act(&mut game, finish);
    indexed.apply_index(player, revision, index).unwrap();
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.snapshot(), saved);
    settle(&mut game);
    assert_eq!(game.object_view(chosen).zone, Zone::Hand);
    assert_eq!(game.object_view(chosen).owner, player);
    let library = &game.state.players[player.index()].library;
    assert_eq!(library.last(), Some(&buried));
    assert!(library[..2].contains(&modal) && library[..2].contains(&triple));
    assert_eq!(game.state.players[player.other().index()].library, foreign);
}
