//! Core Set 2020 black and red selections, paid abilities and zone events.

use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn enter(game: &mut Game, card: &str) -> CardId {
    let id = put(game, P, card, Zone::Hand);
    cast(game, id, None);
    pass_pair(game);
    assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    id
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
}

fn target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
}

fn pay_when_offered(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn pay_clause(game: &mut Game, clause: CastCostClause, selected: Option<CardId>) {
    if game.legal_actions().contains(&Action::BeginOrderedCosts) {
        act(game, Action::BeginOrderedCosts);
    }
    let index = game
        .state
        .announcing
        .as_ref()
        .unwrap()
        .cast_costs
        .as_ref()
        .unwrap()
        .clauses
        .iter()
        .position(|row| !row.paid && row.clause == clause)
        .unwrap();
    act(
        game,
        Action::ChooseCastCost {
            clause: index as u16,
        },
    );
    if let Some(id) = selected {
        let object = game.object_ref(id);
        act(game, Action::ChooseAdditionalCost { object });
    } else {
        pay(game);
    }
}

#[test]
fn blightbeetle_protects_itself_from_green_and_blocks_only_opposing_growth_counters() {
    let mut game = scenario(Q);
    let beetle = put(&mut game, P, "Blightbeetle", Zone::Battlefield);
    let hostile = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let friendly = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let green = put(&mut game, Q, "Giant Growth", Zone::Hand);
    let veil = put(&mut game, Q, "Snakeskin Veil", Zone::Hand);
    let own_veil = put(&mut game, P, "Snakeskin Veil", Zone::Hand);
    assert!(game.keywords(beetle).contains(Keywords::PROTECTION_GREEN));
    let mut protection = game.clone();
    act(&mut protection, Action::AnnounceCast { card: green });
    reject(
        &mut protection,
        Action::ChooseTarget {
            target: Target::Card(beetle),
        },
    );

    cast(&mut game, veil, Some(Target::Card(hostile)));
    settle(&mut game);
    assert_eq!(game.counter_count(hostile, CounterKind::PlusOne), 0);
    assert!(game.keywords(hostile).contains(Keywords::HEXPROOF));
    act(&mut game, Action::Pass);
    cast(&mut game, own_veil, Some(Target::Card(friendly)));
    settle(&mut game);
    assert_eq!(game.counter_count(friendly, CounterKind::PlusOne), 1);
}

#[test]
fn bloodsoaked_altar_pays_all_four_costs_before_creating_its_flying_demon() {
    let mut game = scenario(P);
    let victim = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let discard = put(&mut game, P, "Forest", Zone::Hand);
    let altar = put(&mut game, P, "Bloodsoaked Altar", Zone::Battlefield);
    let mut no_discard = game.clone();
    no_discard.move_object(discard, Zone::Library);
    reject(
        &mut no_discard,
        Action::AnnounceActivate {
            card: altar,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    activate(&mut game, altar, 0);
    pay_clause(
        &mut game,
        CastCostClause::OriginDiscard(None),
        Some(discard),
    );
    pay_clause(&mut game, CastCostClause::Additional, Some(victim));
    pay_clause(&mut game, CastCostClause::Mana, None);
    assert!(game.object_view(altar).tapped);
    assert_eq!(game.state.players[P.index()].life, 18);
    for id in [victim, discard] {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
    assert!(game.controlled_token_ids(P).next().is_none());
    settle(&mut game);
    let demons: Vec<_> = game.controlled_token_ids(P).collect();
    assert_eq!(demons.len(), 1);
    let demon = demons[0];
    assert_eq!(stats(&game, demon), (5, 5));
    assert_eq!(game.object_view(demon).colors, 4);
    assert!(game.has_subtype(demon, "Demon"));
    assert!(game.keywords(demon).contains(Keywords::FLYING));
}

#[test]
fn bloodthirsty_aerialist_and_epicure_of_blood_trigger_once_per_life_gain() {
    let mut game = scenario(P);
    let bird = put(&mut game, P, "Bloodthirsty Aerialist", Zone::Battlefield);
    put(&mut game, P, "Epicure of Blood", Zone::Battlefield);
    assert!(game.keywords(bird).contains(Keywords::FLYING));
    let spell = put(&mut game, P, "Agonizing Syphon", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(Q)));
    pass_pair(&mut game);
    if matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 23);
    assert_eq!(game.state.players[Q.index()].life, 16);
    assert_eq!(game.counter_count(bird, CounterKind::PlusOne), 1);
}

#[test]
fn boneclad_necromancer_makes_a_black_zombie_only_when_the_chosen_card_is_exiled() {
    let mut game = scenario(P);
    let grave = put(&mut game, Q, "Bear Cub", Zone::Graveyard);
    let land = put(&mut game, Q, "Forest", Zone::Graveyard);
    enter(&mut game, "Boneclad Necromancer");
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    target(&mut game, Target::Card(grave));
    let mut stale = game.clone();
    stale.move_object(grave, Zone::Exile);
    stale.move_object(grave, Zone::Graveyard);
    settle(&mut stale);
    assert!(stale.controlled_token_ids(P).next().is_none());

    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.object_view(grave).zone, Zone::Graveyard);
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(game.object_view(grave).zone, Zone::Exile);
    let tokens: Vec<_> = game.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 1);
    assert_eq!(stats(&game, tokens[0]), (2, 2));
    assert_eq!(game.object_view(tokens[0]).colors, 4);
    assert!(game.has_subtype(tokens[0], "Zombie"));
}

#[test]
fn dread_presence_chooses_a_mode_for_a_nonbasic_swamp() {
    let mut game = scenario(P);
    put(&mut game, P, "Dread Presence", Zone::Battlefield);
    let swamp = put(&mut game, P, "Witch's Cottage", Zone::Hand);
    act(&mut game, Action::PlayLand { card: swamp });
    assert!(game.has_subtype(swamp, "Swamp"));

    let mut draw = game.clone();
    act(&mut draw, Action::ChooseMode { mode: 0 });
    settle(&mut draw);
    assert_eq!(draw.state.players[P.index()].life, 19);
    assert_eq!(draw.state.players[P.index()].cards_drawn_this_turn, 1);

    act(&mut game, Action::ChooseMode { mode: 1 });
    target(&mut game, Target::Player(Q));
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 18);
    assert_eq!(game.state.players[P.index()].life, 22);
}

#[test]
fn embodiment_of_agonies_distinguishes_mana_symbols_and_counts_a_printed_zero() {
    let mut game = scenario(P);
    for name in ["Opt", "Unsummon", "Shock", "Tormod's Crypt", "Forest"] {
        put(&mut game, P, name, Zone::Graveyard);
    }
    put(&mut game, Q, "Island", Zone::Graveyard);
    let embodiment = enter(&mut game, "Embodiment of Agonies");
    assert_eq!(game.counter_count(embodiment, CounterKind::PlusOne), 3);
    assert_eq!(stats(&game, embodiment), (3, 3));
    assert!(
        game.keywords(embodiment)
            .contains(Keywords::FLYING.union(Keywords::DEATHTOUCH))
    );
}

#[test]
fn fathom_fleet_cutthroat_can_destroy_only_a_damaged_opposing_creature() {
    let mut game = scenario(P);
    let damaged = put(&mut game, Q, "Shivan Dragon", Zone::Battlefield);
    let healthy = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let ally = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    for id in [damaged, ally] {
        let shock = put(&mut game, P, "Shock", Zone::Hand);
        cast(&mut game, shock, Some(Target::Card(id)));
        settle(&mut game);
    }
    enter(&mut game, "Fathom Fleet Cutthroat");
    for id in [healthy, ally] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    target(&mut game, Target::Card(damaged));
    settle(&mut game);
    assert_eq!(game.object_view(damaged).zone, Zone::Graveyard);
}

#[test]
fn gorging_vulture_counts_two_creatures_milled_to_public_exile() {
    let mut game = scenario(P);
    put(&mut game, Q, "Leyline of the Void", Zone::Battlefield);
    let top = ["Bear Cub", "Island", "Shock", "Hill Giant"]
        .map(|name| put(&mut game, P, name, Zone::Library));
    let bird = enter(&mut game, "Gorging Vulture");
    assert!(game.keywords(bird).contains(Keywords::FLYING));
    settle(&mut game);
    assert!(
        top.into_iter()
            .all(|id| game.object_view(id).zone == Zone::Exile)
    );
    assert_eq!(game.state.players[P.index()].life, 22);
}

#[test]
fn gruesome_scourger_counts_itself_and_may_damage_its_own_planeswalker() {
    let mut game = scenario(P);
    let walker = put(
        &mut game,
        P,
        "Kaito, Cunning Infiltrator",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 4);
    put(&mut game, P, "Bear Cub", Zone::Battlefield);
    enter(&mut game, "Gruesome Scourger");
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    let mut opposing_player = game.clone();
    target(&mut opposing_player, Target::Player(Q));
    settle(&mut opposing_player);
    assert_eq!(opposing_player.state.players[Q.index()].life, 18);
    target(&mut game, Target::Card(walker));
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 2);
}

#[test]
fn knight_of_the_ebon_legion_counts_four_loss_for_one_player_and_has_a_paid_temporary_buff() {
    let mut start = scenario(P);
    let knight = put(
        &mut start,
        P,
        "Knight of the Ebon Legion",
        Zone::Battlefield,
    );
    let first = put(&mut start, P, "Shock", Zone::Hand);
    let second = put(&mut start, P, "Shock", Zone::Hand);
    for (other, expected) in [(P, 0), (Q, 1)] {
        let mut game = start.clone();
        activate(&mut game, knight, 0);
        pay_when_offered(&mut game);
        settle(&mut game);
        assert_eq!(stats(&game, knight), (4, 5));
        assert!(game.keywords(knight).contains(Keywords::DEATHTOUCH));
        for (spell, victim) in [(first, Q), (second, other)] {
            cast(&mut game, spell, Some(Target::Player(victim)));
            settle(&mut game);
        }
        game.begin_step(Step::End);
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(game.counter_count(knight, CounterKind::PlusOne), expected);
    }
}

#[test]
fn marauding_raptor_reduces_creature_costs_and_only_grows_after_dinosaur_damage() {
    let mut game = scenario(P);
    let raptor = put(&mut game, P, "Marauding Raptor", Zone::Battlefield);
    let dinosaur = put(&mut game, P, "Pugnacious Hammerskull", Zone::Hand);
    let ordinary = put(&mut game, P, "Bear Cub", Zone::Hand);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 1, 1];
    let mut non_dinosaur = game.clone();
    cast(&mut non_dinosaur, ordinary, None);
    settle(&mut non_dinosaur);
    assert_eq!(non_dinosaur.object_view(ordinary).zone, Zone::Graveyard);
    assert_eq!(stats(&non_dinosaur, raptor), (2, 3));

    cast(&mut game, dinosaur, None);
    settle(&mut game);
    assert_eq!(game.object_view(dinosaur).damage, 2);
    assert_eq!(stats(&game, raptor), (4, 3));
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn sorin_imperious_bloodlord_wires_vampire_growth_reflexive_damage_and_private_deployment() {
    let mut game = scenario(P);
    let vampire = put(&mut game, P, "Blood Burglar", Zone::Battlefield);
    let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let hand_vampire = put(&mut game, P, "Blood Burglar", Zone::Hand);
    let hand_bear = put(&mut game, P, "Bear Cub", Zone::Hand);
    let sorin = enter(&mut game, "Sorin, Imperious Bloodlord");
    assert_eq!(game.counter_count(sorin, CounterKind::Loyalty), 4);
    for (id, counters) in [(vampire, 1), (bear, 0)] {
        let mut branch = game.clone();
        activate(&mut branch, sorin, 0);
        target(&mut branch, Target::Card(id));
        pay_when_offered(&mut branch);
        settle(&mut branch);
        assert!(
            branch
                .keywords(id)
                .contains(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
        );
        assert_eq!(branch.counter_count(id, CounterKind::PlusOne), counters);
    }

    let mut sacrifice = game.clone();
    activate(&mut sacrifice, sorin, 1);
    pay_when_offered(&mut sacrifice);
    pass_pair(&mut sacrifice);
    assert_eq!(sacrifice.state.pending, Pending::EffectChoice { player: P });
    let forbidden = sacrifice.object_ref(bear);
    reject(&mut sacrifice, Action::Sacrifice { object: forbidden });
    let chosen = sacrifice.object_ref(vampire);
    act(&mut sacrifice, Action::Sacrifice { object: chosen });
    assert_eq!(sacrifice.object_view(vampire).zone, Zone::Graveyard);
    target(&mut sacrifice, Target::Player(Q));
    settle(&mut sacrifice);
    assert_eq!(sacrifice.state.players[P.index()].life, 23);
    assert_eq!(sacrifice.state.players[Q.index()].life, 17);

    activate(&mut game, sorin, 2);
    pay_when_offered(&mut game);
    pass_pair(&mut game);
    assert!(game.observe(Q).effect_choice.is_none());
    let forbidden = game.object_ref(hand_bear);
    reject(&mut game, Action::PutHandPermanent { object: forbidden });
    let chosen = game.object_ref(hand_vampire);
    act(&mut game, Action::PutHandPermanent { object: chosen });
    settle(&mut game);
    assert_eq!(game.object_view(hand_vampire).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(sorin, CounterKind::Loyalty), 1);
}
