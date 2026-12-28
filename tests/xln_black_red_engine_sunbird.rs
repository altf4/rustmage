use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const fn spell(program: &'static [Instruction]) -> CardRules {
    CardRules {
        effect: Effect::Spell(TargetPlan::NONE, program),
        ..CardRules::EMPTY
    }
}

const LOOK_TWELVE: CardRules = spell(&[
    Instruction::CastLibraryTopFree(12),
    Instruction::BottomLookedLibraryRandom,
]);
const LOOK_FORTY_EIGHT: CardRules = spell(&[
    Instruction::CastLibraryTopFree(48),
    Instruction::BottomLookedLibraryRandom,
]);

fn reach_resolution_casts(game: &mut Game, player: Player) {
    for _ in 0..24 {
        if game.state.pending == (Pending::ResolutionCasts { player }) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass
                    | Action::PutTrigger { .. }
                    | Action::PayCosts { .. }
                    | Action::FinishTargets
            )
        });
    }
    panic!("did not reach the resolution casting offer");
}

#[test]
fn random_cast_remainder_bottom_placement_visits_each_library_row_once() {
    let names = [named("Opt"), named("Consider")];
    let _rules =
        fixture_rules::activate(&[(names[0], &LOOK_TWELVE), (names[1], &LOOK_FORTY_EIGHT)]);
    let player = Player::P0;
    for (definition, width, depth) in [(names[0], 12, 64), (names[1], 48, 64), (names[1], 48, 192)]
    {
        let mut game = scenario(player);
        let untouched: Vec<_> = (0..depth)
            .map(|_| put(&mut game, player, "Plains", Zone::Library))
            .collect();
        let mut revealed: Vec<_> = (0..width)
            .map(|_| put(&mut game, player, "Forest", Zone::Library))
            .collect();
        let spell = spawn(&mut game, player, definition, Zone::Hand);
        cast(&mut game, spell, None);
        reach_resolution_casts(&mut game, player);

        // The physical bottom order was a shuffle of the top-to-bottom cohort.
        revealed.reverse();
        let mut expected_rng = game.state.rng.clone();
        expected_rng.shuffle(&mut revealed);
        revealed.extend_from_slice(&untouched);

        Game::take_relation_reads();
        act(&mut game, Action::FinishResolutionCasts);
        let rows = Game::take_relation_reads();
        assert_eq!(game.state.players[player.index()].library, revealed);
        assert!(
            rows <= 8 * (width + depth),
            "{rows} membership rows for {width} random placements and {depth} untouched cards",
        );
    }
}
