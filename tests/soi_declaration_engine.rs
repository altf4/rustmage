//! One targeted creature, one same-name exile batch and one investigation
//! per nontoken that actually reached exile.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const CLUE: Card = Card::from_catalogue_id(5296);
const EXILE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::ExileSameNamedCreaturesRememberNontokens,
            Instruction::Investigate {
                players: PlayerSet::RememberedControllers,
                clue: CLUE,
                amount: AmountValue::MovedCount,
            },
        ],
    ),
    ..CardRules::EMPTY
};

struct ResetMoves;
impl Drop for ResetMoves {
    fn drop(&mut self) {
        zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|slot| slot.set(None));
        zone_replacements::TEST_REDIRECT_EXILE_TO_LIBRARY_BOTTOM.with(|slot| slot.set(None));
    }
}

fn clues(game: &Game, player: Player) -> usize {
    game.controlled_token_ids(player)
        .filter(|&id| game.object_view(id).card == CLUE)
        .count()
}

fn resolve(game: &mut Game, id: CardId) {
    let player = game.actor().unwrap();
    let spell = spawn(game, player, Card::Divination, Zone::Hand);
    cast(game, spell, Some(Target::Card(id)));
    settle(game);
}

#[test]
fn surviving_target_changes_controller_during_exile_but_the_original_controller_investigates() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &EXILE)]);
    for caster in [Player::P0, Player::P1] {
        let mut game = scenario(caster);
        let stolen = put(&mut game, caster.other(), "Mind Flayer", Zone::Battlefield);
        let captor = put(&mut game, caster, "Mind Flayer", Zone::Hand);
        cast(&mut game, captor, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(stolen),
            },
        );
        settle(&mut game);
        let target = game.object_ref(stolen);
        assert_eq!(game.object_view(stolen).controller, caster);
        let spell = spawn(&mut game, caster, Card::Divination, Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(stolen)));
        act(&mut game, Action::Pass);
        // The stolen creature stays on the battlefield. Exiling its namesake
        // ends the control link before the investigation starts.
        let _guard = ResetMoves;
        zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|slot| slot.set(Some(target)));
        let before = game.snapshot();
        let mut fork = game.clone();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| a == &Action::Pass)
            .unwrap();
        fork.apply_index(caster.other(), game.revision(), index)
            .unwrap();
        act(&mut game, Action::Pass);
        assert_eq!(game.snapshot(), fork.snapshot());
        assert_eq!(game.object_view(captor).zone, Zone::Exile);
        assert_eq!(game.object_ref(stolen), target);
        assert_eq!(game.object_view(stolen).controller, caster.other());
        assert_eq!(clues(&game, caster), 1);
        assert_eq!(clues(&game, caster.other()), 0);
        fork.restore(&before).unwrap();
        assert_eq!(fork.object_view(stolen).controller, caster);
        act(&mut fork, Action::Pass);
        assert_eq!(fork.snapshot(), game.snapshot());
    }
}

#[test]
fn live_matching_creatures_move_together_with_redirects_and_tokens_excluded_from_the_count() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &EXILE)]);
    let caster = Player::P0;
    let other = caster.other();
    for width in [32, 128] {
        let mut game = scenario(caster);
        let target = put(&mut game, caster, "Grizzly Bears", Zone::Battlefield);
        let foreign = put(&mut game, caster, "Grizzly Bears", Zone::Battlefield);
        let match_id = put(&mut game, other, "Grizzly Bears", Zone::Battlefield);
        game.state.objects[match_id as usize].gained_keywords = Keywords::HEXPROOF;
        let redirected = put(&mut game, other, "Grizzly Bears", Zone::Battlefield);
        let token = game.state.objects.len() as CardId;
        game.stage_copy_creation(other, CopyRecipe::new(Card::GrizzlyBears), 1);
        assert!(!game.advance_replacements(false));
        assert!(!game.advance_entries());
        let token_ref = game.object_ref(token);
        assert!(game.object_view(token).is_token());
        for _ in 0..width {
            put(&mut game, other, "Bear Cub", Zone::Battlefield);
        }
        let spell = spawn(&mut game, caster, Card::Divination, Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(target)));
        let mut invalid = game.clone();
        invalid.move_object(target, Zone::Hand);
        invalid.move_object(target, Zone::Battlefield);
        settle(&mut invalid);
        assert_eq!(clues(&invalid, caster) + clues(&invalid, other), 0);
        assert!(
            [target, foreign, match_id, redirected, token]
                .into_iter()
                .all(|id| invalid.on_battlefield(id))
        );

        game.record_control(game.object_ref(target), other, None);
        let _guard = ResetMoves;
        zone_replacements::TEST_REDIRECT_EXILE_TO_LIBRARY_BOTTOM
            .with(|slot| slot.set(Some(game.object_ref(redirected))));
        settle(&mut game);
        assert_eq!(game.object_view(target).zone, Zone::Exile);
        assert_eq!(game.object_view(match_id).zone, Zone::Exile);
        assert!(game.on_battlefield(foreign));
        assert_eq!(game.object_view(redirected).zone, Zone::Library);
        assert_eq!(
            game.state.players[other.index()].library.first(),
            Some(&redirected)
        );
        assert!(!game.on_battlefield(token) || game.object_ref(token) != token_ref);
        assert_eq!(clues(&game, caster), 0);
        assert_eq!(clues(&game, other), 2);
    }
}

#[test]
fn animated_namesakes_are_creatures_and_nameless_targets_leave_alone() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &EXILE)]);
    let caster = Player::P1;
    let mut game = scenario(caster);
    let player = caster.other();
    let basic = put(&mut game, player, "Forest", Zone::Battlefield);
    let animated = [(); 2].map(|_| {
        let land = put(&mut game, player, "Forest", Zone::Battlefield);
        let aura = put(&mut game, caster, "Wind Zendikon", Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(land)));
        settle(&mut game);
        land
    });
    resolve(&mut game, animated[0]);
    assert_eq!(game.object_view(basic).zone, Zone::Battlefield);
    assert!(
        animated
            .into_iter()
            .all(|id| game.object_view(id).zone == Zone::Exile)
    );
    assert_eq!(clues(&game, player), 2);

    let ids = [(); 2].map(|_| spawn(&mut game, player, Card::GrizzlyBears, Zone::Library));
    let entries = ids
        .into_iter()
        .map(|id| game.manifest_entry(game.object_ref(id), player).unwrap())
        .collect();
    game.stage_entries(entries, None);
    assert!(!game.advance_entries());
    assert!(ids.iter().all(|&id| game.object_view(id).name().is_empty()));
    resolve(&mut game, ids[0]);
    assert_eq!(game.object_view(ids[0]).zone, Zone::Exile);
    assert!(game.on_battlefield(ids[1]));
    assert_eq!(clues(&game, player), 3);
}
