//! Exact simultaneous exile receipts, public reveal, and sequential deployment.
mod support;

use rustmage::Card;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;
use support::*;

const fn target(kinds: u8) -> TargetSpec {
    TargetSpec {
        rule: TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        },
        min: 0,
        max: 1,
    }
}
const TRANSFORMATION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[target(16), target(1), target(32), target(64), target(2)]),
        &[Instruction::ExileTargetsReplaceWithSharedTypes],
    ),
    ..CardRules::EMPTY
};

fn cast(game: &mut Game, player: Player, spell: Card, targets: [Option<CardId>; 5]) {
    let card = spawn(game, player, spell, Zone::Hand);
    act(game, Action::AnnounceCast { card });
    while matches!(game.state.pending, Pending::Targets { .. }) {
        let group = game.state.announcing.as_ref().unwrap().group;
        let action = targets[usize::from(group)].map_or(Action::FinishTargets, |card| {
            Action::ChooseTarget {
                target: Target::Card(card),
            }
        });
        act(game, action);
    }
    pay(game);
    act(game, Action::Pass);
    act(game, Action::Pass);
}

struct ClearPrevention;
impl Drop for ClearPrevention {
    fn drop(&mut self) {
        zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(None));
    }
}

#[test]
fn overlapping_target_roles_and_prevented_exile_do_not_create_extra_receipts() {
    let spell = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &TRANSFORMATION)]);
    let _prevention = ClearPrevention;
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let physical = put(&mut game, player.other(), "Forest", Zone::Battlefield);
        let source = game.object_ref(physical);
        game.change_controller(source, player);
        let blueprint = Card::from_name("Gingerbrute").unwrap();
        game.apply_temporary_copy(source, CopyRecipe::new(blueprint), CopyDeadline::EndOfTurn);
        assert_eq!(game.object_view(physical).kinds, 17);

        let prevented = put(&mut game, player.other(), "Forest", Zone::Battlefield);
        let own_card = put(&mut game, player, "Bear Cub", Zone::Library);
        let another_match = put(&mut game, player, "Candy Trail", Zone::Library);
        let rival_card = put(&mut game, player.other(), "Mountain", Zone::Library);
        // The top creature exposes whether the exiled permanent uses its final
        // copied creature/artifact types or the land type of its physical card.
        game.state.players[player.index()].library.pop();
        let top = game.state.players[player.index()].library.pop().unwrap();
        assert_eq!(top, own_card);
        game.state.players[player.index()]
            .library
            .push(another_match);
        game.state.players[player.index()].library.push(own_card);
        zone_replacements::TEST_PREVENT_ZONE_MOVE
            .with(|rule| rule.set(Some(game.object_ref(prevented))));

        cast(
            &mut game,
            player,
            spell,
            [Some(physical), Some(physical), None, None, Some(prevented)],
        );
        settle(&mut game);
        assert_eq!(game.object_view(physical).zone, Zone::Exile);
        assert!(game.object_view(physical).card.is_land());
        assert_eq!(game.object_view(physical).owner, player.other());
        assert!(game.on_battlefield(prevented));
        assert_eq!(game.object_view(own_card).controller, player);
        assert!(game.on_battlefield(own_card));
        assert_eq!(game.object_view(another_match).zone, Zone::Library);
        assert_eq!(game.object_view(rival_card).zone, Zone::Library);
    }
}

#[test]
fn ordering_one_receipt_reveals_public_cards_through_its_entry_choice() {
    let spell = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &TRANSFORMATION)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let artifact = put(&mut game, player, "Candy Trail", Zone::Battlefield);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let artifact_result = put(&mut game, player, "Gingerbrute", Zone::Library);
    let passage = spawn(
        &mut game,
        player,
        Card::from_name("Multiversal Passage").unwrap(),
        Zone::Library,
    );
    let unrelated = put(&mut game, player, "Unsummon", Zone::Library);
    cast(
        &mut game,
        player,
        spell,
        [Some(artifact), None, None, None, Some(land)],
    );

    assert_eq!(game.object_view(artifact).zone, Zone::Exile);
    assert_eq!(game.object_view(land).zone, Zone::Exile);
    assert_eq!(game.actor(), Some(player));
    let candidates = game
        .observe(player.other())
        .effect_choice
        .unwrap()
        .candidates;
    assert_eq!(
        candidates,
        [game.object_ref(artifact), game.object_ref(land)]
    );
    let select_land = Action::ChooseEffectObject {
        object: game.object_ref(land),
    };
    let saved = game.snapshot();
    let mut indexed = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == select_land)
        .unwrap();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, select_land);
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&saved).unwrap();

    for viewer in [player, player.other()] {
        let observed = game.observe(viewer);
        assert_eq!(
            observed
                .revealed_library_batch
                .iter()
                .map(|view| view.id)
                .collect::<Vec<_>>(),
            [unrelated, passage]
        );
        assert!(
            !observed
                .revealed_library_batch
                .iter()
                .any(|view| view.id == artifact_result)
        );
    }
    assert_eq!(
        game.state.players[player.index()].library.last(),
        Some(&unrelated)
    );
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::BasicLandType(BasicLandType::Island),
        },
    );
    if game
        .legal_actions()
        .contains(&Action::ChooseEntryLife { pay: false })
    {
        act(&mut game, Action::ChooseEntryLife { pay: false });
    }
    settle(&mut game);
    assert!(game.has_subtype(passage, "Island"));
    assert!(game.on_battlefield(passage));
    assert!(game.on_battlefield(artifact_result));
    assert!(
        game.observe(player.other())
            .revealed_library_batch
            .is_empty()
    );
}
