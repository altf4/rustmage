//! Mox Amber's played outputs and the direct menu's color-inventory bounds.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const ZERO: Mana = [0; 6];
const WHITE: Mana = [1, 0, 0, 0, 0, 0];
const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const RED: Mana = [0, 0, 0, 1, 0, 0];
const GREEN: Mana = [0, 0, 0, 0, 1, 0];

fn outputs(actions: &[Action], source: CardId) -> Vec<Mana> {
    actions
        .iter()
        .filter_map(|action| match action {
            Action::ActivateMana {
                card, production, ..
            } if *card == source => Some(*production),
            _ => None,
        })
        .collect()
}

#[test]
fn mox_amber_menu_reads_stable_color_inventory_once_with_many_untapped_copies() {
    for scale in [12, 60] {
        let mut game = scenario(P);
        put(&mut game, P, "Mirror Box", Zone::Battlefield);
        let mut moxen = Vec::new();
        for _ in 0..scale {
            moxen.push(put(&mut game, P, "Mox Amber", Zone::Battlefield));
            spawn(&mut game, P, Card::HillGiant, Zone::Battlefield);
            spawn(&mut game, P.other(), Card::GrizzlyBears, Zone::Battlefield);
        }
        let _hostile = put(
            &mut game,
            P.other(),
            "Tatyova, Benthic Druid",
            Zone::Battlefield,
        );
        Game::take_mox_amber_color_rows();
        let menu = game.legal_actions();
        for &source in &moxen {
            assert_eq!(outputs(&menu, source), [ZERO]);
        }
        assert_eq!(Game::take_mox_amber_color_rows(), game.state.objects.len());

        let zero = menu.into_iter().find(|action| matches!(action,
            Action::ActivateMana { card, production, .. } if *card == moxen[0] && *production == ZERO
        )).unwrap();
        let before = game.state.players[P.index()].mana;
        act(&mut game, zero);
        assert!(game.object_view(moxen[0]).tapped);
        assert_eq!(game.state.players[P.index()].mana, before);
    }
}

#[test]
fn mox_amber_keeps_exact_tap_dependent_and_copiable_colors() {
    let mut game = scenario(P);
    put(&mut game, P, "Mirror Box", Zone::Battlefield);
    let first = put(&mut game, P, "Mox Amber", Zone::Battlefield);
    let other = put(&mut game, P, "Mox Amber", Zone::Battlefield);
    put(&mut game, P, "Tatyova, Benthic Druid", Zone::Battlefield);
    let oath = put(&mut game, P, "Oath of Teferi", Zone::Battlefield);
    let piker = put(&mut game, P, "Goblin Piker", Zone::Battlefield);
    let reference = game.object_ref(piker);
    let mut recipe = CopyRecipe::new(game.state.objects[piker as usize].card);
    recipe.overrides = Some(CopyOverrides {
        legendary: Some(true),
        kinds: Some(16),
        ..CopyOverrides::NONE
    });
    game.set_copy_recipe(reference, recipe);
    let menu = game.legal_actions();
    assert_eq!(outputs(&menu, first), [BLUE, GREEN]);
    assert_eq!(outputs(&menu, other), [BLUE, GREEN]);

    recipe.overrides.as_mut().unwrap().kinds = Some(1 | 16);
    game.set_copy_recipe(reference, recipe);
    let timestamp = game.next_role_timestamp();
    let mut animation = characteristic_layers::animation_view(
        game.object_ref(oath),
        timestamp,
        AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Unchanged,
            base: Some((2, 2)),
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        },
        characteristic_layers::AnimationTypeMode::AddCreature,
        None,
        game.state.turn,
    );
    animation.while_source_tapped = Some(game.object_ref(first));
    game.state
        .roles
        .as_mut()
        .unwrap()
        .animations
        .push(animation);
    let menu = game.legal_actions();
    assert_eq!(outputs(&menu, first), [WHITE, BLUE, RED, GREEN]);
    assert_eq!(outputs(&menu, other), [BLUE, RED, GREEN]);
    let white = menu.into_iter().find(|action| matches!(action,
        Action::ActivateMana { card, production, .. } if *card == first && *production == WHITE
    )).unwrap();
    let before = game.state.players[P.index()].mana[ChoiceColor::White.index()];
    act(&mut game, white);
    assert!(game.is_creature(oath));
    assert_eq!(
        game.state.players[P.index()].mana[ChoiceColor::White.index()],
        before + 1
    );
    assert_eq!(
        outputs(&game.legal_actions(), other),
        [WHITE, BLUE, RED, GREEN]
    );
}
