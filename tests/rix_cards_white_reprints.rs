//! Rivals printings backed by existing canonical card identities.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn the_rivals_vigilant_bodies_and_defender_treasure_use_canonical_rules() {
    let player = Player::P0;
    let mut game = scenario(player);
    let sentinel = put(&mut game, player, "Sun Sentinel", Zone::Battlefield);
    let wall = put(&mut game, player, "Gleaming Barrier", Zone::Battlefield);
    let zetalpa = put(&mut game, player, "Zetalpa, Primal Dawn", Zone::Battlefield);
    let traits = Keywords::FLYING
        .union(Keywords::DOUBLE_STRIKE)
        .union(Keywords::VIGILANCE)
        .union(Keywords::TRAMPLE)
        .union(Keywords::INDESTRUCTIBLE);
    assert!(game.object_view(zetalpa).keywords.contains(traits));
    assert_eq!(
        game.stats(zetalpa),
        Stats {
            power: 4,
            toughness: 8
        }
    );
    assert!(game.object_view(wall).keywords.contains(Keywords::DEFENDER));
    let murder = put(&mut game, player, "Murder", Zone::Hand);
    cast(&mut game, murder, Some(Target::Card(wall)));
    settle(&mut game);
    let treasure = game.controlled_token_ids(player).next().unwrap();
    assert_eq!(
        game.object_view(treasure).card,
        Card::from_catalogue_id(5302)
    );
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    pass_pair(&mut game);
    act(&mut game, Action::Attack { card: sentinel });
    act(&mut game, Action::FinishAttackers);
    assert!(!game.object_view(sentinel).tapped);
}

#[test]
fn bonds_prevent_an_attack_and_moment_changes_the_target_and_controller_life() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let target = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let bonds = put(&mut game, player, "Luminous Bonds", Zone::Hand);
    let boost = put(&mut game, player, "Moment of Triumph", Zone::Hand);
    cast(&mut game, boost, Some(Target::Card(target)));
    settle(&mut game);
    assert_eq!(game.stats(target), Stats::from(4));
    assert_eq!(game.observe(player).players[player.index()].life, 22);
    cast(&mut game, bonds, Some(Target::Card(target)));
    settle(&mut game);
    assert_eq!(
        game.object_view(bonds).attached_to,
        Some(game.object_ref(target))
    );
    game.state.active = opponent;
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    pass_pair(&mut game);
    reject(&mut game, Action::Attack { card: target });
}

#[test]
fn travelers_amulet_searches_for_a_real_basic_and_reveals_the_result() {
    let player = Player::P0;
    let mut game = scenario(player);
    let amulet = put(&mut game, player, "Traveler's Amulet", Zone::Battlefield);
    let target = put(&mut game, player, "Plains", Zone::Library);
    let land = put(&mut game, player, "Zhalfirin Void", Zone::Library);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: amulet,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut game);
    assert_eq!(game.object_view(amulet).zone, Zone::Graveyard);
    pass_pair(&mut game);
    reject(&mut game, Action::ChooseSearch { card: land });
    act(&mut game, Action::ChooseSearch { card: target });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.object_view(target).zone, Zone::Hand);
    assert!(
        game.observe(player.other())
            .known_hand
            .contains(&game.object_ref(target))
    );
}
