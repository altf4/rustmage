//! The city's blessing on Rivals permanents and their independent abilities.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const PLAYER: Player = Player::P0;

fn forests(game: &mut Game, count: usize) {
    for _ in 0..count {
        put(game, PLAYER, "Forest", Zone::Battlefield);
    }
}

fn blessed(game: &Game) -> bool {
    let blessed = game.observe(PLAYER).players[PLAYER.index()].citys_blessing;
    assert_eq!(
        blessed,
        game.observe(PLAYER.other()).players[PLAYER.index()].citys_blessing,
    );
    blessed
}

#[test]
fn arch_of_orazca_draws_only_after_the_tenth_permanent() {
    let mut game = scenario(PLAYER);
    forests(&mut game, 8);
    let arch = put(&mut game, PLAYER, "Arch of Orazca", Zone::Hand);
    let tenth = put(&mut game, PLAYER, "Bear Cub", Zone::Hand);
    let destroy = put(&mut game, PLAYER, "Murder", Zone::Hand);
    let drawn = put(&mut game, PLAYER, "Forest", Zone::Library);
    act(&mut game, Action::PlayLand { card: arch });
    let draw = Action::AnnounceActivate {
        card: arch,
        ability: 1,
        counter_payment: Counters::default(),
    };
    assert!(!blessed(&game));
    reject(&mut game, draw.clone());
    let mut mana_branch = game.clone();
    mana_branch.state.players[PLAYER.index()].mana = [0; 6];
    choose(
        &mut mana_branch,
        |action| matches!(action, Action::ActivateMana { card, production: [0, 0, 0, 0, 0, 1], .. } if *card == arch),
    );
    assert_eq!(mana_branch.state.players[PLAYER.index()].mana[5], 1);

    cast(&mut game, tenth, None);
    settle(&mut game);
    assert!(blessed(&game));
    assert!(game.legal_actions().contains(&draw));
    cast(&mut game, destroy, Some(Target::Card(tenth)));
    settle(&mut game);
    assert_eq!(game.object_view(tenth).zone, Zone::Graveyard);
    act(&mut game, draw);
    pay(&mut game);
    assert!(game.object_view(arch).tapped);
    settle(&mut game);
    assert_eq!(game.object_view(drawn).zone, Zone::Hand);
    assert!(blessed(&game));
}

fn saprolings(game: &Game, controller: Player) -> Vec<CardId> {
    game.observe(controller)
        .objects
        .iter()
        .filter(|object| {
            object.zone == Zone::Battlefield
                && object.controller == controller
                && object.has_subtype("Saproling")
                && object.is_token()
        })
        .map(|object| object.id)
        .collect()
}

#[test]
fn tendershoot_dryad_grows_its_own_saprolings_on_either_upkeep() {
    let mut game = scenario(PLAYER);
    forests(&mut game, 8);
    let dryad = put(&mut game, PLAYER, "Tendershoot Dryad", Zone::Hand);
    let destroy = put(&mut game, PLAYER, "Murder", Zone::Hand);
    let enemy_spell = put(&mut game, PLAYER.other(), "Spore Swarm", Zone::Hand);
    cast(&mut game, dryad, None);
    settle(&mut game);
    assert!(!blessed(&game));
    act(&mut game, Action::Pass);
    cast(&mut game, enemy_spell, None);
    settle(&mut game);

    game.begin_step(Step::Upkeep);
    game.give_priority();
    game.prepare_triggers();
    settle(&mut game);
    assert!(blessed(&game));
    let own = saprolings(&game, PLAYER);
    assert_eq!(own.len(), 1);
    assert_eq!(stats(&game, own[0]), (3, 3));
    let opposing = saprolings(&game, PLAYER.other());
    assert_eq!(opposing.len(), 3);
    assert!(opposing.iter().all(|&token| stats(&game, token) == (1, 1)));

    game.state.active = PLAYER.other();
    game.begin_step(Step::Upkeep);
    game.give_priority();
    game.prepare_triggers();
    settle(&mut game);
    let own = saprolings(&game, PLAYER);
    assert_eq!(own.len(), 2);
    assert!(own.iter().all(|&token| stats(&game, token) == (3, 3)));
    if game.actor() != Some(PLAYER) {
        act(&mut game, Action::Pass);
    }
    cast(&mut game, destroy, Some(Target::Card(dryad)));
    settle(&mut game);
    assert!(own.iter().all(|&token| stats(&game, token) == (1, 1)));
    assert!(blessed(&game));
}

fn combat_menu(game: &mut Game, pending: Pending) {
    for _ in 0..12 {
        if game.state.pending == pending {
            return;
        }
        act(game, Action::Pass);
    }
    panic!("combat did not reach {pending:?}");
}

fn begin_combat(game: &mut Game) {
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    combat_menu(game, Pending::Attackers);
}

fn block_menu(game: &mut Game, enemy: CardId) {
    game.state.active = PLAYER.other();
    begin_combat(game);
    act(game, Action::Attack { card: enemy });
    act(game, Action::FinishAttackers);
    combat_menu(game, Pending::Blockers);
}

#[test]
fn swordtooth_allows_extra_lands_while_its_combat_waits_for_blessing() {
    let mut game = scenario(PLAYER);
    forests(&mut game, 6);
    let dinosaur = put(&mut game, PLAYER, "Wayward Swordtooth", Zone::Battlefield);
    let enemy = put(&mut game, PLAYER.other(), "Bear Cub", Zone::Battlefield);
    let tenth = put(&mut game, PLAYER, "Bear Cub", Zone::Hand);
    let first = put(&mut game, PLAYER, "Forest", Zone::Hand);
    let second = put(&mut game, PLAYER, "Mountain", Zone::Hand);
    let third = put(&mut game, PLAYER, "Island", Zone::Hand);
    act(&mut game, Action::PlayLand { card: first });
    act(&mut game, Action::PlayLand { card: second });
    reject(&mut game, Action::PlayLand { card: third });
    assert!(!blessed(&game));

    let attack = Action::Attack { card: dinosaur };
    let block = Action::Block {
        blocker: dinosaur,
        attacker: enemy,
    };
    let mut attacking = game.clone();
    begin_combat(&mut attacking);
    reject(&mut attacking, attack.clone());
    let mut defending = game.clone();
    block_menu(&mut defending, enemy);
    reject(&mut defending, block.clone());

    cast(&mut game, tenth, None);
    settle(&mut game);
    assert!(blessed(&game));
    let mut attacking = game.clone();
    begin_combat(&mut attacking);
    act(&mut attacking, attack);
    block_menu(&mut game, enemy);
    act(&mut game, block);
}
