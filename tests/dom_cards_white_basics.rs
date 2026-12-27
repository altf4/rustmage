//! Played Dominaria white spells, creatures and non-Equipment permanents.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

pub(super) const P: Player = Player::P0;

pub(super) fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

pub(super) fn start_activation(game: &mut Game, source: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

pub(super) fn pay_activation(
    game: &mut Game,
    source: CardId,
    ability: u16,
    target: Option<CardId>,
) {
    start_activation(game, source, ability);
    if let Some(card) = target {
        target_card(game, card);
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

pub(super) fn target_card(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
}

pub(super) fn advance_to_choice(game: &mut Game, ready: impl Fn(&Pending) -> bool) {
    for _ in 0..24 {
        if ready(&game.state.pending) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::PutTrigger { .. } | Action::FinishTargets
            )
        });
    }
    panic!("wanted choice was not reached: {:?}", game.state.pending);
}

fn token_ids(game: &Game, definition: Card, seat: Player) -> Vec<CardId> {
    game.observe(seat)
        .objects
        .into_iter()
        .filter(|object| {
            object.zone == Zone::Battlefield
                && object.controller == seat
                && object.is_token()
                && object.card == definition
        })
        .map(|object| object.id)
        .collect()
}

#[test]
fn printed_bodies_and_keywords_survive_real_casts() {
    for (name, size, keyword) in [
        (
            "Aesthir Glider",
            (2, 1),
            Keywords::FLYING.union(Keywords::CANT_BLOCK),
        ),
        ("Aven Sentry", (3, 2), Keywords::FLYING),
        ("Knight of New Benalia", (3, 1), Keywords::NONE),
        ("Mesa Unicorn", (2, 2), Keywords::LIFELINK),
        ("Pardic Wanderer", (5, 5), Keywords::TRAMPLE),
        (
            "Serra Angel",
            (4, 4),
            Keywords::FLYING.union(Keywords::VIGILANCE),
        ),
    ] {
        let mut game = scenario(P);
        let card = put(&mut game, P, name, Zone::Hand);
        cast(&mut game, card, None);
        settle(&mut game);
        assert_eq!(game.object_view(card).zone, Zone::Battlefield, "{name}");
        assert_eq!(stats(&game, card), size, "{name}");
        assert_eq!(game.keywords(card), keyword, "{name}");
        if name == "Aesthir Glider" {
            let attacker = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
            assert!(!game.can_block_pair(card, attacker));
        }
    }
}

#[test]
fn wall_prevents_destruction_until_cleanup_and_evra_exchanges_current_power() {
    let mut game = scenario(P);
    let wall = put(&mut game, P, "Amaranthine Wall", Zone::Battlefield);
    let evra = put(&mut game, P, "Evra, Halcyon Witness", Zone::Battlefield);
    let before = game.state.players[P.index()].life;
    assert!(game.keywords(wall).contains(Keywords::DEFENDER));
    assert!(game.keywords(evra).contains(Keywords::LIFELINK));
    pay_activation(&mut game, wall, 0, None);
    settle(&mut game);
    assert!(game.keywords(wall).contains(Keywords::INDESTRUCTIBLE));
    assert!(!game.object_view(wall).tapped);
    pay_activation(&mut game, evra, 0, None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 4);
    assert_eq!(stats(&game, evra), (before, 4));
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert!(!game.keywords(wall).contains(Keywords::INDESTRUCTIBLE));
    assert_eq!(stats(&game, evra), (before, 4));
}

#[test]
fn marshal_excludes_itself_and_honor_guard_counts_only_controlled_legendary_creatures() {
    let mut game = scenario(P);
    let honor = put(&mut game, P, "Benalish Honor Guard", Zone::Battlefield);
    let marshal = put(&mut game, P, "Benalish Marshal", Zone::Battlefield);
    let enemy = put(
        &mut game,
        P.other(),
        "Baird, Steward of Argive",
        Zone::Battlefield,
    );
    put(&mut game, P, "Boseiju, Who Endures", Zone::Battlefield);
    assert_eq!(stats(&game, marshal), (3, 3));
    assert_eq!(stats(&game, honor), (3, 3));
    assert_eq!(stats(&game, enemy), (2, 4));
    let one = put(&mut game, P, "Kwende, Pride of Femeref", Zone::Battlefield);
    let two = put(&mut game, P, "Traxos, Scourge of Kroog", Zone::Battlefield);
    assert_eq!(stats(&game, honor), (5, 3));
    game.move_object(one, Zone::Graveyard);
    assert_eq!(stats(&game, honor), (4, 3));
    game.move_object(marshal, Zone::Graveyard);
    assert_eq!(stats(&game, honor), (3, 2));
    game.move_object(two, Zone::Graveyard);
    assert_eq!(stats(&game, honor), (2, 2));
}

#[test]
fn charge_and_adamant_will_only_modify_the_resolving_creature_cohorts() {
    let mut game = scenario(P);
    let ours = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let charge = put(&mut game, P, "Charge", Zone::Hand);
    let will = put(&mut game, P, "Adamant Will", Zone::Hand);
    cast(&mut game, charge, None);
    settle(&mut game);
    let late = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(stats(&game, ours), (3, 3));
    assert_eq!(stats(&game, enemy), (2, 2));
    assert_eq!(stats(&game, late), (2, 2));
    cast(&mut game, will, Some(Target::Card(ours)));
    settle(&mut game);
    assert_eq!(stats(&game, ours), (5, 5));
    assert!(game.keywords(ours).contains(Keywords::INDESTRUCTIBLE));
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert_eq!(stats(&game, ours), (2, 2));
    assert!(!game.keywords(ours).contains(Keywords::INDESTRUCTIBLE));
}

#[test]
fn blessed_light_exiles_its_union_and_seal_away_tracks_the_tapped_creature() {
    for target_name in ["Grizzly Bears", "Leyline of the Void"] {
        let mut game = scenario(P);
        let light = put(&mut game, P, "Blessed Light", Zone::Hand);
        let target = put(&mut game, P.other(), target_name, Zone::Battlefield);
        cast(&mut game, light, Some(Target::Card(target)));
        settle(&mut game);
        assert_eq!(game.object_view(target).zone, Zone::Exile);
    }
    let mut game = scenario(P.other());
    let seal = put(&mut game, P, "Seal Away", Zone::Hand);
    let target = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let untapped = put(&mut game, P.other(), "Bear Cub", Zone::Battlefield);
    game.state.objects[target as usize].tapped = true;
    act(&mut game, Action::Pass);
    cast(&mut game, seal, None);
    advance_to_choice(&mut game, |pending| {
        matches!(pending, Pending::Targets { .. })
    });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(untapped),
        },
    );
    target_card(&mut game, target);
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Exile);
    game.move_object(seal, Zone::Graveyard);
    assert_eq!(game.object_view(target).zone, Zone::Battlefield);
    assert!(!game.object_view(target).tapped);
}

#[test]
fn candle_pays_its_tap_and_sacrifice_and_icy_taps_an_exact_land() {
    let mut game = scenario(P);
    let candle = put(&mut game, P, "Bloodtallow Candle", Zone::Battlefield);
    let icy = put(&mut game, P, "Icy Manipulator", Zone::Battlefield);
    let creature = put(&mut game, P.other(), "Hill Giant", Zone::Battlefield);
    let land = put(&mut game, P.other(), "Forest", Zone::Battlefield);
    pay_activation(&mut game, candle, 0, Some(creature));
    assert_eq!(game.object_view(candle).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    pay_activation(&mut game, icy, 0, Some(land));
    assert!(game.object_view(icy).tapped);
    settle(&mut game);
    assert!(game.object_view(land).tapped);
}

#[test]
fn cavalry_and_actual_kicker_put_the_printed_tokens_onto_the_battlefield() {
    for kick in [false, true] {
        let mut game = scenario(P);
        let knights = put(&mut game, P, "Call the Cavalry", Zone::Hand);
        let sergeant = put(&mut game, P, "Sergeant-at-Arms", Zone::Hand);
        cast(&mut game, knights, None);
        settle(&mut game);
        let team = token_ids(&game, Card::from_catalogue_id(5259), P);
        assert_eq!(team.len(), 2);
        for knight in team {
            assert_eq!(stats(&game, knight), (2, 2));
            assert!(game.keywords(knight).contains(Keywords::VIGILANCE));
        }
        act(&mut game, Action::AnnounceCast { card: sergeant });
        choose(
            &mut game,
            |action| matches!(action, Action::ChooseKicker { pay } if *pay == kick),
        );
        pay(&mut game);
        settle(&mut game);
        let team = token_ids(&game, Card::from_catalogue_id(5318), P);
        assert_eq!(team.len(), if kick { 2 } else { 0 });
        for soldier in team {
            assert_eq!(stats(&game, soldier), (1, 1));
        }
    }
}

#[test]
fn sparring_construct_targets_a_controlled_creature_after_dying() {
    let mut game = scenario(P.other());
    let construct = put(&mut game, P, "Sparring Construct", Zone::Battlefield);
    let ours = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let shock = put(&mut game, P.other(), "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(construct)));
    advance_to_choice(&mut game, |pending| {
        matches!(pending, Pending::Targets { .. })
    });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    target_card(&mut game, ours);
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert_eq!(game.object_view(construct).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(ours, CounterKind::PlusOne), 1);
}

#[test]
fn voltaic_servant_untaps_an_opposing_artifact_and_damping_sphere_counts_casts() {
    let mut game = scenario(P);
    let sphere = put(&mut game, P, "Damping Sphere", Zone::Hand);
    let servant = put(&mut game, P, "Voltaic Servant", Zone::Battlefield);
    let artifact = put(&mut game, P.other(), "Gilded Lotus", Zone::Battlefield);
    game.state.objects[artifact as usize].tapped = true;
    let prior = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    let next = put(&mut game, P, "Shock", Zone::Hand);
    cast(&mut game, prior, None);
    settle(&mut game);
    cast(&mut game, sphere, None);
    settle(&mut game);
    assert_eq!(game.spell_generic_tax(P, next, Card::Shock), 2);
    assert_eq!(game.spell_generic_tax(P.other(), next, Card::Shock), 0);
    assert_eq!(stats(&game, servant), (1, 3));
    game.begin_step(Step::End);
    game.prepare_triggers();
    advance_to_choice(&mut game, |pending| {
        matches!(pending, Pending::Targets { .. })
    });
    target_card(&mut game, artifact);
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert!(!game.object_view(artifact).tapped);
}

#[test]
fn urza_blast_exiles_only_nonlegendary_nonlands_after_a_real_legal_cast() {
    let mut game = scenario(P);
    let blast = put(&mut game, P, "Urza's Ruinous Blast", Zone::Hand);
    let own_land = put(&mut game, P, "Boseiju, Who Endures", Zone::Battlefield);
    let forest = put(&mut game, P.other(), "Forest", Zone::Battlefield);
    let artifact = put(&mut game, P.other(), "Icy Manipulator", Zone::Battlefield);
    let creature = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let saga = put(
        &mut game,
        P.other(),
        "History of Benalia",
        Zone::Battlefield,
    );
    reject(&mut game, Action::AnnounceCast { card: blast });
    let legend = put(&mut game, P, "Kwende, Pride of Femeref", Zone::Battlefield);
    cast(&mut game, blast, None);
    settle(&mut game);
    for object in [artifact, creature, saga] {
        assert_eq!(game.object_view(object).zone, Zone::Exile);
    }
    for object in [own_land, forest, legend] {
        assert_eq!(game.object_view(object).zone, Zone::Battlefield);
    }
}
