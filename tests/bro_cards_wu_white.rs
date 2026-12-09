//! Named white-card scenarios for The Brothers' War.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn cast_named(game: &mut Game, p: Player, name: &str, target: Option<Target>) -> CardId {
    let id = put(game, p, name, Zone::Hand);
    cast(game, id, target);
    id
}
fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}
fn select(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
}
fn tokens(game: &Game, card: Card) -> Vec<CardId> {
    game.state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| o.zone == Zone::Battlefield && o.is_token() && o.card == card)
        .map(|(i, _)| i as CardId)
        .collect()
}
fn activate(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    pay(game);
}

#[test]
fn named_soldiers_enter_as_artifacts_and_supply_distinct_tap_costs() {
    let p = Player::P0;
    let mut game = scenario(p);
    let observer = put(&mut game, p, "Phalanx Vanguard", Zone::Battlefield);
    cast_named(&mut game, p, "Mass Production", None);
    pass_pair(&mut game);
    while let Some(order) = game
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::PutTrigger { .. }))
    {
        act(&mut game, order);
    }
    settle(&mut game);
    let soldiers = tokens(&game, Card::from_catalogue_id(6973));
    assert_eq!(soldiers.len(), 4);
    assert_eq!(stats(&game, observer), (6, 2));
    assert!(
        game.object_view(observer)
            .keywords
            .contains(Keywords::VIGILANCE)
    );
    let land = put(&mut game, p, "Forest", Zone::Battlefield);
    let elite = put(&mut game, p, "Warlord's Elite", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: elite });
    if matches!(game.state.pending, Pending::CastCosts { .. }) {
        let clause = game
            .observe(p)
            .cast_costs
            .unwrap()
            .clauses
            .iter()
            .position(|c| c.clause == CastCostClause::Additional && !c.paid)
            .unwrap();
        act(
            &mut game,
            Action::ChooseCastCost {
                clause: clause as u16,
            },
        );
    }
    let soldier = game.object_ref(soldiers[0]);
    act(&mut game, Action::ChooseAdditionalCost { object: soldier });
    reject(&mut game, Action::ChooseAdditionalCost { object: soldier });
    let land = game.object_ref(land);
    act(&mut game, Action::ChooseAdditionalCost { object: land });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert!(game.object_view(soldiers[0]).tapped && game.object_view(land.card).tapped);
    assert_eq!(stats(&game, elite), (4, 4));
}

#[test]
fn cavalry_and_paratrooper_improve_their_own_team() {
    let p = Player::P1;
    let mut game = scenario(p);
    let ally = put(&mut game, p, "Yotian Medic", Zone::Battlefield);
    let foe = put(&mut game, p.other(), "Yotian Medic", Zone::Battlefield);
    let cavalry = cast_named(&mut game, p, "Aeronaut Cavalry", None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(foe),
        },
    );
    select(&mut game, Target::Card(ally));
    settle(&mut game);
    assert_eq!(stats(&game, ally), (2, 5));
    assert!(game.object_view(ally).keywords.contains(Keywords::LIFELINK));
    assert!(
        game.object_view(cavalry)
            .keywords
            .contains(Keywords::FLYING)
    );
    let paratrooper = put(&mut game, p, "Ambush Paratrooper", Zone::Battlefield);
    activate(&mut game, paratrooper, 0);
    settle(&mut game);
    assert_eq!(stats(&game, ally), (3, 6));
    assert_eq!(stats(&game, foe), (1, 4));
    assert!(
        game.object_view(paratrooper)
            .keywords
            .contains(Keywords::FLASH.union(Keywords::FLYING))
    );
}

#[test]
fn prospector_counts_other_creatures_and_engineer_dies_into_a_tapped_powerstone() {
    let p = Player::P0;
    let mut game = scenario(p);
    let engineer = put(&mut game, p, "Powerstone Engineer", Zone::Battlefield);
    put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    cast_named(&mut game, p, "Great Desert Prospector", None);
    settle(&mut game);
    let stone = Card::from_catalogue_id(6972);
    assert_eq!(tokens(&game, stone).len(), 2);
    game.move_object(engineer, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    let stones = tokens(&game, stone);
    assert_eq!(stones.len(), 3);
    assert!(stones.iter().all(|&id| game.object_view(id).tapped));
}

#[test]
fn architect_and_lorans_escape_grant_temporary_abilities_to_a_chosen_creature() {
    let p = Player::P0;
    let mut game = scenario(p);
    let architect = put(&mut game, p, "Thopter Architect", Zone::Battlefield);
    let other = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    cast_named(&mut game, p, "Swiftfoot Boots", None);
    pass_pair(&mut game);
    select(&mut game, Target::Card(other));
    settle(&mut game);
    assert!(game.object_view(other).keywords.contains(Keywords::FLYING));
    cast_named(
        &mut game,
        p,
        "Loran's Escape",
        Some(Target::Card(architect)),
    );
    pass_pair(&mut game);
    assert!(game.observe(p.other()).library_choice.is_none());
    choose(&mut game, |a| {
        matches!(
            a,
            Action::ArrangeLibrary {
                destination: LibraryDestination::Top,
                ..
            }
        )
    });
    settle(&mut game);
    assert!(
        game.object_view(architect)
            .keywords
            .contains(Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE))
    );
    game.finish_cleanup();
    assert!(!game.object_view(other).keywords.contains(Keywords::FLYING));
    assert!(
        !game
            .object_view(architect)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
}
