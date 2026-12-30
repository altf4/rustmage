//! Land and spell choices spend a common allowance only when the play commits.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const PLAY_TWO: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(3),
                result: LibraryExile::Remember,
            },
            Instruction::GrantLimitedExilePlays {
                limit: 2,
                next_turn: true,
                life_instead_of_mana: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};

const PLAY_ONE_WITH_LIFE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Each,
                amount: AmountValue::Fixed(1),
                result: LibraryExile::Remember,
            },
            Instruction::GrantLimitedExilePlays {
                limit: 1,
                next_turn: false,
                life_instead_of_mana: true,
            },
        ],
    ),
    ..CardRules::EMPTY
};

fn spell_action(game: &Game, object: CardId, allowance: u64) -> Action {
    Action::AnnounceExileAllowance {
        object: game.object_ref(object),
        allowance,
        face: CastFace::Normal,
        flash_surcharge: false,
    }
}

fn land_action(game: &Game, object: CardId, allowance: u64) -> Action {
    Action::PlayExileAllowanceLand {
        object: game.object_ref(object),
        allowance,
    }
}

#[test]
fn two_ordinary_plays_share_the_limit_and_an_uncommitted_cast_reserves_neither() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &PLAY_TWO)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let land = put(&mut game, player, "Mountain", Zone::Library);
    let first = put(&mut game, player, "Hill Giant", Zone::Library);
    let second = put(&mut game, player, "Bear Cub", Zone::Library);
    let grant = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, grant, None);
    settle(&mut game);
    let row = game.observe(player).paid_exile_allowances.remove(0);
    assert_eq!(row.remaining, 2);
    assert_eq!(row.expiry, ExilePlayExpiry::EndOfNextTurn);
    let land_play = land_action(&game, land, row.id);
    let first_play = spell_action(&game, first, row.id);
    let second_play = spell_action(&game, second, row.id);

    let mut stale = game.clone();
    stale.move_object(second, Zone::Hand);
    stale.move_object(second, Zone::Exile);
    reject(&mut stale, second_play.clone());
    let stale_object = spell_action(&stale, second, row.id);
    reject(&mut stale, stale_object);

    let mut cast_both = game.clone();
    for action in [first_play.clone(), second_play.clone()] {
        act(&mut cast_both, action);
        pay(&mut cast_both);
        settle(&mut cast_both);
    }
    reject(&mut cast_both, land_play.clone());
    assert!(cast_both.observe(player).paid_exile_allowances.is_empty());

    // A possible opponent-controlled return enables the casting rollback checkpoint.
    let linker = put(&mut game, player, "Banishing Light", Zone::Battlefield);
    let linked = put(&mut game, player.other(), "Grizzly Bears", Zone::Exile);
    game.state.exile_links.push(ExileLink {
        source: game.object_ref(linker),
        exiled: game.object_ref(linked),
        return_zone: Zone::Battlefield,
        ability_origin: None,
    });
    act(&mut game, first_play.clone());
    assert!(game.state.cast_rollback.is_some());
    game.finish_cast_rollback(false);
    assert_eq!(game.observe(player).paid_exile_allowances[0].remaining, 2);
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &land_play)
        .unwrap();
    game.apply_index(player, revision, index).unwrap();
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert_eq!(
        game.observe(player.other()).paid_exile_allowances[0].remaining,
        1
    );
    act(&mut game, first_play);
    pay(&mut game);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().mana_spent(),
        4
    );
    settle(&mut game);
    reject(&mut game, second_play);
}

#[test]
fn life_paid_cohort_accepts_one_foreign_spell_or_one_land_and_expires_at_cleanup() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &PLAY_ONE_WITH_LIFE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let land = put(&mut game, player, "Island", Zone::Library);
    let spell = put(&mut game, player.other(), "Hill Giant", Zone::Library);
    let grant = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, grant, None);
    settle(&mut game);
    game.state.players[player.index()].mana = [0; 6];
    let row = game.observe(player.other()).paid_exile_allowances.remove(0);
    assert!(row.life_instead_of_mana);
    assert_eq!(row.remaining, 1);
    assert_eq!(row.objects.len(), 2);
    let land_play = land_action(&game, land, row.id);
    let spell_play = spell_action(&game, spell, row.id);
    reject(&mut game, Action::AnnounceExile { card: spell });
    let mut short = game.clone();
    short.state.players[player.index()].life = 3;
    reject(&mut short, spell_play.clone());
    assert_eq!(short.observe(player).paid_exile_allowances[0], row);
    act(&mut short, land_play.clone());
    assert_eq!(short.state.players[player.index()].life, 3);
    assert!(short.observe(player).paid_exile_allowances.is_empty());

    let mut expired = game.clone();
    expired.finish_cleanup();
    assert!(expired.observe(player).paid_exile_allowances.is_empty());

    act(&mut game, spell_play);
    assert_eq!(
        game.observe(player).announcing_exile_allowance,
        Some(row.id)
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    let life_cost = game
        .state
        .announcing
        .as_ref()
        .unwrap()
        .cast_costs
        .as_ref()
        .unwrap()
        .clauses
        .iter()
        .position(|clause| clause.clause == CastCostClause::AlternativeLife(4) && !clause.paid)
        .unwrap();
    act(
        &mut game,
        Action::ChooseCastCost {
            clause: life_cost.try_into().unwrap(),
        },
    );
    assert_eq!(game.state.players[player.index()].life, 16);
    assert!(game.observe(player).paid_exile_allowances.is_empty());
    let cast = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(cast.method, CastMethod::ExileLife);
    assert_eq!(cast.mana_spent(), 0);
    settle(&mut game);
    assert_eq!(game.object_view(spell).controller, player);
    assert_eq!(game.object_view(spell).owner, player.other());
    reject(&mut game, land_play);
}
