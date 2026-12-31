//! Optional private observations of the exact face-down combatants.
use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const WIND: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::PreventCombatDamageFromPowerAtMostThisTurn(i128::MAX),
            Instruction::may(1),
            Instruction::LookAtFaceDownCombatCreatures,
        ],
    ),
    ..CardRules::EMPTY
};
const CLOAK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CloakLibraryTop(PlayerSet::Controller)],
    ),
    ..CardRules::EMPTY
};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn cloak(game: &mut Game, player: Player, name: &str) -> CardId {
    let card = put(game, player, name, Zone::Library);
    let spell = put(game, player, "Shock", Zone::Hand);
    game.state.priority = player;
    game.state.players[player.index()].mana = [8; 6];
    cast(game, spell, None);
    settle(game);
    assert!(game.is_face_down(game.object_ref(card)));
    card
}

fn declare_attack(game: &mut Game, attacker: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    game.state.objects[attacker as usize].summoning_sick = false;
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
    passes(game);
}

fn wind(game: &mut Game, viewer: Player, island: CardId) {
    if game.actor() != Some(viewer) {
        act(game, Action::Pass);
    }
    act(game, Action::TapMana { card: island });
    let spell = put(game, viewer, "Opt", Zone::Hand);
    cast(game, spell, None);
    passes(game);
}

fn known(game: &Game, viewer: Player, card: CardId) -> Option<Card> {
    game.observe(viewer)
        .face_down_permanents
        .iter()
        .find(|row| row.object == game.object_ref(card))
        .unwrap()
        .underlying
}

#[test]
fn a_private_look_learns_only_the_current_face_down_attackers_and_blockers() {
    let opt = Card::from_name("Opt").unwrap();
    let shock = Card::from_name("Shock").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &WIND), (shock, &CLOAK)]);
    let viewer = Player::P0;
    let enemy = viewer.other();
    for opposing_attacker in [false, true] {
        let active = if opposing_attacker { enemy } else { viewer };
        let mut game = scenario(active);
        let island = put(&mut game, viewer, "Island", Zone::Battlefield);
        let first = cloak(&mut game, enemy, "Grizzly Bears");
        let bench = cloak(&mut game, enemy, "Healer's Hawk");
        let friendly = cloak(&mut game, viewer, "Hill Giant");
        let (attacker, blocker) = if opposing_attacker {
            (first, friendly)
        } else {
            (friendly, first)
        };
        declare_attack(&mut game, attacker);
        act(&mut game, Action::Block { attacker, blocker });
        act(&mut game, Action::FinishBlockers);
        assert_eq!(known(&game, viewer, first), None);
        assert_eq!(known(&game, enemy, friendly), None);

        if !opposing_attacker {
            // Removing an attacker does not remove the creature blocking it
            // from combat. The independent blocker roster still qualifies.
            let mut abandoned = game.clone();
            abandoned.move_object(attacker, Zone::Exile);
            wind(&mut abandoned, viewer, island);
            act(&mut abandoned, Action::ChooseOptional { accept: true });
            settle(&mut abandoned);
            assert_eq!(
                known(&abandoned, viewer, first),
                Card::from_name("Grizzly Bears")
            );
            assert_eq!(known(&abandoned, viewer, bench), None);
        }

        let public_reveals = game.observe(enemy).zone_reveals.len();
        wind(&mut game, viewer, island);
        let mut declined = game.clone();
        act(&mut declined, Action::ChooseOptional { accept: false });
        passes(&mut declined);
        assert_eq!(known(&declined, viewer, first), None);
        assert_eq!(declined.object_view(first).damage, 0);
        assert_eq!(declined.object_view(friendly).damage, 0);

        let accept = Action::ChooseOptional { accept: true };
        check_partial_menu(&game, &accept);
        assert_eq!(known(&game, viewer, first), None);
        act(&mut game, accept);
        assert_eq!(
            known(&game, viewer, first),
            Card::from_name("Grizzly Bears")
        );
        assert_eq!(known(&game, viewer, bench), None);
        assert_eq!(known(&game, enemy, friendly), None);
        assert_eq!(game.observe(enemy).zone_reveals.len(), public_reveals);
        passes(&mut game);
        assert_eq!(game.object_view(first).damage, 0);
        assert_eq!(game.object_view(friendly).damage, 0);

        game.begin_step(Step::End);
        game.give_priority();
        passes(&mut game);
        let new_arrival = cloak(&mut game, enemy, "Runeclaw Bear");
        assert_eq!(
            known(&game, viewer, first),
            Card::from_name("Grizzly Bears")
        );
        assert_eq!(known(&game, viewer, new_arrival), None);
    }
}

#[test]
fn the_fog_works_without_a_face_down_combatant() {
    let opt = Card::from_name("Opt").unwrap();
    let shock = Card::from_name("Shock").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &WIND), (shock, &CLOAK)]);
    let viewer = Player::P0;
    let enemy = viewer.other();
    let mut game = scenario(enemy);
    let island = put(&mut game, viewer, "Island", Zone::Battlefield);
    let bench = cloak(&mut game, enemy, "Healer's Hawk");
    let attacker = put(&mut game, enemy, "Hill Giant", Zone::Battlefield);
    declare_attack(&mut game, attacker);
    act(&mut game, Action::FinishBlockers);
    wind(&mut game, viewer, island);
    settle(&mut game);
    assert_eq!(game.state.step, Step::Blockers);
    assert_eq!(known(&game, viewer, bench), None);
    passes(&mut game);
    assert_eq!(game.state.players[viewer.index()].life, 20);
}
