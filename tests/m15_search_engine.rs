use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn opponent_search_observers_keep_the_searching_player_even_on_a_failed_find() {
    const WATCHER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::LibrarySearched {
                relation: CastRelation::Opponent,
            },
            &[Instruction::LoseLife(
                PlayerSet::EventPlayer,
                AmountValue::Fixed(2),
            )],
        )],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &WATCHER)]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let watcher = spawn(&mut game, p.other(), Card::GrizzlyBears, Zone::Battlefield);
        spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
        let spell = put(&mut game, p, "Rampant Growth", Zone::Hand);
        cast(&mut game, spell, None);
        passes(&mut game);
        assert!(game.observe(p.other()).search_choice.is_none());
        act(&mut game, Action::FinishSearch);
        assert_eq!(game.state.stack.len(), 1);
        game.change_controller(game.object_ref(watcher), p);
        settle(&mut game);
        assert_eq!(game.state.players[p.index()].life, 18);
        assert_eq!(game.state.players[p.other().index()].life, 20);
    }
}
