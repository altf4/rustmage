use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const HALF_LIBRARY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::DrawHalfLibraryRoundedUp(PlayerSet::Targeted),
            Instruction::LoseLifeFraction {
                players: PlayerSet::Targeted,
                fraction: LifeFraction::HalfRoundedUp,
            },
        ],
    ),
    ..CardRules::EMPTY
};

const DOUBLE_DRAWS: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::DoubleDrawExceptFirst],
    }],
    ..CardRules::EMPTY
};

#[test]
fn draw_count_rounds_once_and_uses_the_targeted_players_draw_replacements() {
    let insight = Card::from_name("Leyline of Hope").unwrap();
    let _rules =
        fixture_rules::activate(&[(Card::Divination, &HALF_LIBRARY), (insight, &DOUBLE_DRAWS)]);
    let caster = Player::P0;
    for (target, count, doubled, expected) in [
        (caster.other(), 7, false, 4),
        (caster, 6, false, 3),
        (caster.other(), 8, true, 8),
        (caster, 0, false, 0),
    ] {
        let mut game = scenario(caster);
        let library = game.state.players[target.index()].library.to_vec();
        for &id in &library[count..] {
            game.move_object(id, Zone::Exile);
        }
        if doubled {
            spawn(&mut game, target, insight, Zone::Battlefield);
        }
        game.state.players[target.index()].life = 7;
        let spell = spawn(&mut game, caster, Card::Divination, Zone::Hand);
        cast(&mut game, spell, Some(Target::Player(target)));
        let waiting = game.snapshot();
        settle(&mut game);
        assert_eq!(game.state.players[target.index()].life, 3);
        assert_eq!(
            game.state.players[target.index()].cards_drawn_this_turn,
            expected
        );
        assert_eq!(
            game.state.players[target.other().index()].cards_drawn_this_turn,
            0
        );
        assert_eq!(
            game.state.players[target.index()].library.len(),
            count - expected as usize
        );
        let resolved = game.snapshot();
        game.restore(&waiting).unwrap();
        settle(&mut game);
        assert_eq!(game.snapshot(), resolved);
    }
}
