//! Graveyard spell permissions with an exact, route-dependent redirection.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const GRANT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GrantInstantSorceryFromAnyGraveyardThisTurn],
    ),
    ..CardRules::EMPTY
};
const BOUNCE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
        &[Instruction::ReturnSpellToHand],
    ),
    ..CardRules::EMPTY
};

fn grant(game: &mut Game, player: Player) -> u64 {
    let source = put(game, player, "Shock", Zone::Hand);
    cast(game, source, None);
    settle(game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    let view = game.observe(player);
    let [permission] = view.paid_graveyard_cast_permissions.as_slice() else {
        panic!("expected one resolution grant");
    };
    assert!(permission.instant_sorcery_any_graveyard);
    assert_eq!(permission.player, player);
    permission.id
}

fn paid(game: &Game, card: CardId, permission: u64, face: CastFace) -> Action {
    Action::AnnounceGraveyardPaid {
        object: game.object_ref(card),
        permission,
        face,
        method: CastMethod::Normal,
        flash_surcharge: false,
    }
}

fn pay_strike(game: &mut Game, target: Player) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Player(target),
        },
    );
    pay(game);
}

#[test]
fn paid_graveyard_spell_permission_reads_both_graveyards_and_follows_normal_timing() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Shock").unwrap(), &GRANT)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let sorcery = put(&mut game, player, "Divination", Zone::Graveyard);
        let strike = put(&mut game, opponent, "Lightning Strike", Zone::Graveyard);
        let adventure = put(&mut game, opponent, "Questing Druid", Zone::Graveyard);
        let creature = put(&mut game, player, "Bear Cub", Zone::Graveyard);
        let land = put(&mut game, opponent, "Forest", Zone::Graveyard);
        let permission = grant(&mut game, player);

        for card in [creature, land, adventure] {
            let action = paid(&game, card, permission, CastFace::Normal);
            reject(&mut game, action);
        }
        let adventure_action = paid(&game, adventure, permission, CastFace::Adventure);
        assert!(game.legal_actions().contains(&adventure_action));

        let strike_action = paid(&game, strike, permission, CastFace::Normal);
        let sorcery_action = paid(&game, sorcery, permission, CastFace::Normal);
        let mut response = game.clone();
        response.state.step = Step::End;
        reject(&mut response, sorcery_action.clone());
        assert!(response.legal_actions().contains(&strike_action));
        act(&mut response, Action::Pass);
        reject(&mut response, strike_action.clone());

        game.state.players[player.index()].mana = [0; 6];
        reject(&mut game, strike_action.clone());
        game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 1];
        act(&mut game, strike_action);
        pay_strike(&mut game, opponent);
        let receipt = game.state.stack.last().unwrap().cast.unwrap();
        assert_eq!(
            (receipt.caster, receipt.origin, receipt.method),
            (player, Zone::Graveyard, CastMethod::Normal)
        );
        assert_eq!(receipt.payment, [0, 0, 0, 1, 0, 1]);
        settle(&mut game);
        assert_eq!(game.object_view(strike).zone, Zone::Exile);
        assert_eq!(game.object_view(strike).owner, opponent);
        assert_eq!(game.state.players[opponent.index()].life, 17);

        game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 2];
        act(&mut game, sorcery_action);
        pay(&mut game);
        assert_eq!(
            game.state.stack.last().unwrap().cast.unwrap().payment,
            [0, 1, 0, 0, 0, 2]
        );
        settle(&mut game);
        assert_eq!(game.object_view(sorcery).zone, Zone::Exile);

        game.state.step = Step::End;
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert!(
            game.observe(player)
                .paid_graveyard_cast_permissions
                .is_empty()
        );
        game.state.priority = player;
        game.state.players[player.index()].mana = [8; 6];
        reject(&mut game, adventure_action);
    }
}

#[test]
fn only_the_exact_paid_route_redirects_a_spell_even_after_control_changes() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Shock").unwrap(), &GRANT),
        (Card::from_name("Opt").unwrap(), &BOUNCE),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let strike = put(&mut game, player, "Lightning Strike", Zone::Graveyard);
    let counter = put(&mut game, opponent, "Cancel", Zone::Hand);
    let bounce = put(&mut game, opponent, "Opt", Zone::Hand);
    let old = game.object_ref(strike);
    game.grant_graveyard_permission(player, old, GraveyardCastKind::Cast);
    let permission = grant(&mut game, player);
    let action = paid(&game, strike, permission, CastFace::Normal);
    let saved = game.snapshot();

    let mut ordinary = game.clone();
    cast(&mut ordinary, strike, Some(Target::Player(opponent)));
    settle(&mut ordinary);
    assert_eq!(ordinary.object_view(strike).zone, Zone::Graveyard);
    assert_ne!(ordinary.object_ref(strike), old);
    reject(&mut ordinary, action.clone());
    assert!(ordinary.legal_actions().contains(&paid(
        &ordinary,
        strike,
        permission,
        CastFace::Normal
    )));

    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    pay_strike(&mut game, opponent);
    let spell = game.object_ref(strike);
    assert!(game.stack_graveyard_exile(spell));
    game.change_controller(spell, opponent);
    assert_eq!(game.state.stack.last().unwrap().controller, opponent);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().caster,
        player
    );
    act(&mut game, Action::Pass);
    for (response, destination) in [(counter, Zone::Exile), (bounce, Zone::Hand)] {
        let mut branch = game.clone();
        cast(&mut branch, response, Some(Target::Spell(strike)));
        settle(&mut branch);
        assert_eq!(branch.object_view(strike).zone, destination);
        assert_eq!(branch.object_view(strike).owner, player);
        assert!(!branch.stack_graveyard_exile(spell));
        assert_eq!(branch.object_view(response).zone, Zone::Graveyard);
    }
}
