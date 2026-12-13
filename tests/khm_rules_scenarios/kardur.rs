use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const OPPOSING_ATTACKS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::RequireOpposingAttacksUntilNextTurn],
    ),
    ..CardRules::EMPTY
};

fn attack_step(game: &mut Game) {
    game.begin_step(Step::Attackers);
    game.state.pending = Pending::Attackers;
}

fn next_turn(game: &mut Game) {
    game.begin_step(Step::End);
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn opposing_attack_requirement_follows_current_control_and_expires_on_the_controllers_turn() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &OPPOSING_ATTACKS)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let spell = put(&mut game, player, "Shock", Zone::Hand);
        let defender = put(&mut game, player, "Liliana of the Veil", Zone::Battlefield);
        game.add_counter(defender, CounterKind::Loyalty, 4);
        let friendly = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let given = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let taken = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
        cast(&mut game, spell, None);
        settle(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
        let mut own_combat = game.clone();
        attack_step(&mut own_combat);
        assert!(
            own_combat
                .legal_actions()
                .contains(&Action::FinishAttackers)
        );
        assert!(
            own_combat
                .legal_actions()
                .contains(&Action::Attack { card: friendly })
        );

        game.change_controller(game.object_ref(given), opponent);
        game.change_controller(game.object_ref(taken), player);
        next_turn(&mut game);
        assert_eq!(game.state.active, opponent);
        let later = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        let tapped = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        game.state.objects[tapped as usize].tapped = true;
        let mut expired = game.clone();
        next_turn(&mut expired);
        assert_eq!(expired.state.active, player);
        assert!(
            expired
                .observe(player)
                .require_opposing_attack_until_next_turn
                .is_none()
        );
        next_turn(&mut expired);
        attack_step(&mut expired);
        assert!(expired.legal_actions().contains(&Action::FinishAttackers));

        attack_step(&mut game);
        reject(&mut game, Action::FinishAttackers);
        let walker = game.object_ref(defender);
        act(
            &mut game,
            Action::AttackPlaneswalker {
                card: given,
                defender: walker,
            },
        );
        reject(&mut game, Action::FinishAttackers);
        let action = Action::Attack { card: later };
        let index = game
            .legal_actions()
            .iter()
            .position(|candidate| *candidate == action)
            .unwrap();
        let mut sibling = game.clone();
        sibling
            .apply_index(opponent, sibling.revision(), index)
            .unwrap();
        act(&mut game, action);
        assert_eq!(sibling.snapshot(), game.snapshot());
        act(&mut game, Action::FinishAttackers);
        assert_eq!(game.state.attackers.len(), 2);
    }
}
