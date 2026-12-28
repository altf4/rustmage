//! Aether Revolt's mana-value gate and paid-resolution hand continuation.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const EXPERTISE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1 | 16,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: 3,
        }),
        &[
            Instruction::ReturnToHand,
            Instruction::CastHandFreeUpTo(AmountValue::Fixed(4)),
        ],
    ),
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn free(game: &Game, card: CardId, face: CastFace) -> Action {
    Action::CastFreeDuringResolution {
        object: game.object_ref(card),
        face,
    }
}

#[test]
fn expertise_checks_both_split_halves_before_offering_a_cast_from_hand() {
    let spell = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &EXPERTISE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let expertise = spawn(&mut game, player, spell, Zone::Hand);
    let returned = put(&mut game, player, "Mind Stone", Zone::Battlefield);
    put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let expensive = put(&mut game, player, "Consign // Oblivion", Zone::Hand);
    let cheap = put(&mut game, player, "Fire // Ice", Zone::Hand);
    let room = put(
        &mut game,
        player,
        "Dollmaker's Shop // Porcelain Gallery",
        Zone::Hand,
    );

    cast(&mut game, expertise, Some(Target::Card(returned)));
    pass_pair(&mut game);
    assert!(matches!(
        game.state.pending,
        Pending::ResolutionCasts { .. }
    ));
    assert!(game.observe(player.other()).resolution_free_casts.is_none());
    assert_eq!(game.object_view(returned).zone, Zone::Hand);

    for action in [
        free(&game, expensive, CastFace::SplitLeft),
        free(&game, room, CastFace::RoomLeft),
    ] {
        reject(&mut game, action);
    }
    for action in [
        free(&game, cheap, CastFace::SplitLeft),
        free(&game, cheap, CastFace::SplitRight),
        free(&game, returned, CastFace::Normal),
    ] {
        assert!(game.legal_actions().contains(&action));
    }

    let root = game.snapshot();
    let recast = free(&game, returned, CastFace::Normal);
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == recast)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, recast);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&root).unwrap();
    assert_eq!(indexed.snapshot(), root);
    settle(&mut game);
    assert_eq!(game.object_view(returned).zone, Zone::Battlefield);
}
