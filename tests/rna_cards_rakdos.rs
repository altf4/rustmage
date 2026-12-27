//! Actual Ravnica Allegiance card scenarios for black, red and Rakdos.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn upkeep(game: &mut Game) {
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
}

fn pay_open(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
}

fn enter(game: &mut Game, name: &str) -> CardId {
    let card = put(game, P, name, Zone::Hand);
    cast(game, card, None);
    settle(game);
    card
}

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn pay_spectacle(game: &mut Game, spectacle: bool) {
    if matches!(game.state.pending, Pending::SpellCost { .. }) {
        let choice = game
            .observe(P)
            .cost_choices
            .into_iter()
            .find(|choice| choice.spectacle == spectacle)
            .expect("eligible printed spell price");
        act(game, Action::ChooseSpellCost { cost: choice.index });
    }
}

fn announce_with_price(game: &mut Game, card: CardId, spectacle: bool, targets: &[Target]) {
    act(game, Action::AnnounceCast { card });
    pay_spectacle(game, spectacle);
    for &candidate in targets {
        target(game, candidate);
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay_spectacle(game, spectacle);
    pay_open(game);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().spectacle,
        spectacle
    );
}

#[test]
fn blade_juggler_draws_and_deals_one_to_its_controller_with_either_price() {
    for spectacle in [false, true] {
        let mut game = scenario(P);
        let card = put(&mut game, P, "Blade Juggler", Zone::Hand);
        game.pay_life(Q, 1);
        game.gain_life(Q, 1);
        announce_with_price(&mut game, card, spectacle, &[]);
        assert_eq!(game.state.stack.last().unwrap().mana_value(), 5);
        settle(&mut game);
        assert_eq!(
            game.stats(card),
            Stats {
                power: 3,
                toughness: 2
            }
        );
        assert_eq!(game.state.players[0].life, 19);
        assert_eq!(game.state.players[1].life, 20);
        assert_eq!(game.state.players[0].cards_drawn_this_turn, 1);
    }
}

#[test]
fn dead_revels_returns_only_surviving_exact_own_creature_card_targets() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Dead Revels", Zone::Hand);
    let lost = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let survivor = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let foreign = put(&mut game, Q, "Hill Giant", Zone::Graveyard);
    game.lose_life(Q, 1);

    let mut zero = game.clone();
    announce_with_price(&mut zero, spell, true, &[]);
    settle(&mut zero);
    assert_eq!(zero.object_view(lost).zone, Zone::Graveyard);

    act(&mut game, Action::AnnounceCast { card: spell });
    pay_spectacle(&mut game, true);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(foreign),
        },
    );
    target(&mut game, Target::Card(lost));
    target(&mut game, Target::Card(survivor));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay_open(&mut game);
    game.move_object(lost, Zone::Exile);
    game.move_object(lost, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(lost).zone, Zone::Graveyard);
    assert_eq!(game.object_view(survivor).zone, Zone::Hand);
}

#[test]
fn drill_bit_reveals_the_whole_target_hand_and_requires_a_nonland_choice() {
    let mut game = scenario(P);
    let bit = put(&mut game, P, "Drill Bit", Zone::Hand);
    let land = put(&mut game, Q, "Forest", Zone::Hand);
    let card = put(&mut game, Q, "Hill Giant", Zone::Hand);
    game.lose_life(Q, 1);
    announce_with_price(&mut game, bit, true, &[Target::Player(Q)]);
    pass_pair(&mut game);
    for id in [land, card] {
        assert!(
            game.observe(P)
                .objects
                .iter()
                .any(|seen| seen.reference == game.object_ref(id))
        );
    }
    let action = |game: &Game, id| Action::ChooseRevealedDiscard {
        object: game.object_ref(id),
    };
    let forbidden = action(&game, land);
    let chosen = action(&game, card);
    reject(&mut game, forbidden);
    act(&mut game, chosen);
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Hand);
    assert_eq!(game.object_view(card).zone, Zone::Graveyard);
}

#[test]
fn hackrobat_can_buy_deathtouch_and_adjust_its_stats_independently() {
    let mut game = scenario(P);
    let card = put(&mut game, P, "Hackrobat", Zone::Hand);
    game.lose_life(Q, 1);
    announce_with_price(&mut game, card, true, &[]);
    settle(&mut game);
    act(&mut game, activate(card, 0));
    pay_open(&mut game);
    settle(&mut game);
    assert!(game.keywords(card).contains(Keywords::DEATHTOUCH));
    assert_eq!(
        game.stats(card),
        Stats {
            power: 2,
            toughness: 3
        }
    );
    act(&mut game, activate(card, 1));
    pay_open(&mut game);
    settle(&mut game);
    assert_eq!(
        game.stats(card),
        Stats {
            power: 4,
            toughness: 1
        }
    );
    game.finish_cleanup();
    assert_eq!(
        game.stats(card),
        Stats {
            power: 2,
            toughness: 3
        }
    );
    assert!(!game.keywords(card).contains(Keywords::DEATHTOUCH));
}

#[test]
fn light_up_the_stage_grants_exact_land_and_spell_plays_through_the_next_turn() {
    let mut game = scenario(P);
    let stage = put(&mut game, P, "Light Up the Stage", Zone::Hand);
    let shock = put(&mut game, P, "Shock", Zone::Library);
    let land = put(&mut game, P, "Mountain", Zone::Library);
    game.lose_life(Q, 1);
    announce_with_price(&mut game, stage, true, &[]);
    settle(&mut game);
    for card in [land, shock] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
        assert!(
            game.observe(Q)
                .objects
                .iter()
                .any(|view| view.reference == game.object_ref(card))
        );
    }
    let expected = game.observe(P).exile_permissions;
    assert_eq!(expected.len(), 2);
    game.finish_cleanup();
    game.state.active = Q;
    game.begin_turn();
    game.state.active = P;
    game.state.priority = P;
    game.begin_turn();
    game.begin_step(Step::Main1);
    let play = Action::PlayLand { card: land };
    assert!(game.legal_actions().contains(&play));
    act(&mut game, play);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    game.finish_cleanup();
    game.state.active = P;
    game.state.priority = P;
    game.begin_step(Step::Main1);
    reject(&mut game, Action::AnnounceExile { card: shock });
    assert_eq!(game.object_view(shock).zone, Zone::Exile);
}

#[test]
fn rafter_demon_has_a_dearer_optional_price_and_only_that_price_causes_discard() {
    for spectacle in [false, true] {
        let mut game = scenario(P);
        let demon = put(&mut game, P, "Rafter Demon", Zone::Hand);
        let victim = put(&mut game, Q, "Forest", Zone::Hand);
        let other = put(&mut game, Q, "Island", Zone::Hand);
        game.lose_life(Q, 1);
        announce_with_price(&mut game, demon, spectacle, &[]);
        pass_pair(&mut game);
        if spectacle {
            assert_eq!(game.state.stack.len(), 1);
            pass_pair(&mut game);
            act(&mut game, Action::Discard { card: victim });
        }
        settle(&mut game);
        assert_eq!(
            game.object_view(victim).zone,
            if spectacle {
                Zone::Graveyard
            } else {
                Zone::Hand
            }
        );
        assert_eq!(game.object_view(other).zone, Zone::Hand);
    }
}

#[test]
fn rix_maadi_reveler_has_an_independent_ordinary_and_spectacle_entry_branch() {
    for spectacle in [false, true] {
        let mut game = scenario(P);
        let card = put(&mut game, P, "Rix Maadi Reveler", Zone::Hand);
        let discard = put(&mut game, P, "Forest", Zone::Hand);
        let other = put(&mut game, P, "Island", Zone::Hand);
        game.lose_life(Q, 1);
        announce_with_price(&mut game, card, spectacle, &[]);
        pass_pair(&mut game);
        pass_pair(&mut game);
        act(&mut game, Action::Discard { card: discard });
        if spectacle {
            act(&mut game, Action::Discard { card: other });
        }
        settle(&mut game);
        assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
        assert_eq!(
            game.object_view(other).zone,
            if spectacle {
                Zone::Graveyard
            } else {
                Zone::Hand
            }
        );
        assert_eq!(
            game.state.players[0].cards_drawn_this_turn,
            if spectacle { 3 } else { 1 }
        );
    }
}

#[test]
fn skewer_the_critics_keeps_its_sorcery_timing_and_mana_value_after_spectacle() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Skewer the Critics", Zone::Hand);
    game.state.players[0].mana = [0, 0, 0, 1, 0, 0];
    reject(&mut game, Action::AnnounceCast { card: spell });
    game.lose_life(Q, 1);
    game.state.step = Step::Upkeep;
    reject(&mut game, Action::AnnounceCast { card: spell });
    game.state.step = Step::Main1;
    announce_with_price(&mut game, spell, true, &[Target::Player(Q)]);
    assert_eq!(game.state.stack.last().unwrap().mana_value(), 3);
    settle(&mut game);
    assert_eq!(game.state.players[1].life, 16);
}

#[test]
fn spawn_of_mayhem_damages_both_players_before_checking_its_controllers_life() {
    let mut game = scenario(P);
    let card = put(&mut game, P, "Spawn of Mayhem", Zone::Hand);
    game.lose_life(Q, 1);
    announce_with_price(&mut game, card, true, &[]);
    settle(&mut game);
    assert!(
        game.keywords(card)
            .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
    );
    game.state.players[0].life = 11;
    upkeep(&mut game);
    settle(&mut game);
    assert_eq!(
        (game.state.players[0].life, game.state.players[1].life),
        (10, 18)
    );
    assert_eq!(game.counter_count(card, CounterKind::PlusOne), 1);
}

#[test]
fn spikewheel_acrobat_casts_for_spectacle_only_after_opposing_gross_life_loss() {
    let mut game = scenario(P);
    let card = put(&mut game, P, "Spikewheel Acrobat", Zone::Hand);
    game.state.players[0].mana = [0, 0, 0, 3, 0, 0];
    game.lose_life(P, 1);
    reject(&mut game, Action::AnnounceCast { card });
    game.pay_life(Q, 1);
    game.gain_life(Q, 1);
    announce_with_price(&mut game, card, true, &[]);
    assert_eq!(game.state.stack.last().unwrap().mana_value(), 4);
    settle(&mut game);
    assert_eq!(
        game.stats(card),
        Stats {
            power: 5,
            toughness: 2
        }
    );
}

#[test]
fn catacomb_crocodile_and_feral_maaka_cast_as_their_printed_vanilla_creatures() {
    let mut game = scenario(P);
    for (name, subtype, power, toughness) in [
        ("Catacomb Crocodile", "Crocodile", 3, 7),
        ("Feral Maaka", "Cat", 2, 2),
    ] {
        let card = enter(&mut game, name);
        assert_eq!(game.stats(card), Stats { power, toughness });
        assert!(game.has_subtype(card, subtype));
        assert!(!game.object_view(card).card.has_rules_abilities());
    }
}

#[test]
fn gutterbones_enters_tapped_and_can_return_only_during_its_controllers_turn() {
    let mut game = scenario(P);
    let bones = enter(&mut game, "Gutterbones");
    assert!(game.object_view(bones).tapped);
    game.move_object(bones, Zone::Graveyard);
    let return_bones = activate(bones, 0);
    reject(&mut game, return_bones.clone());
    game.pay_life(Q, 1);
    game.gain_life(Q, 1);
    game.state.active = Q;
    reject(&mut game, return_bones.clone());
    game.state.active = P;
    game.state.step = Step::Upkeep;
    act(&mut game, return_bones);
    pay_open(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(bones).zone, Zone::Hand);
}

#[test]
fn font_of_agonies_spends_exact_blood_counters_only_from_committed_life_payment() {
    let mut game = scenario(P);
    let font = enter(&mut game, "Font of Agonies");
    let crypt = put(&mut game, P, "Blood Crypt", Zone::Hand);
    let victim = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    game.lose_life(P, 1);
    assert!(game.state.stack.is_empty());
    act(&mut game, Action::PlayLand { card: crypt });
    act(&mut game, Action::ChooseEntryLife { pay: true });
    settle(&mut game);
    assert_eq!(game.counter_count(font, CounterKind::Blood), 2);
    let remove_four = Action::AnnounceActivate {
        card: font,
        ability: 0,
        counter_payment: Counters::of(CounterKind::Blood, 4),
    };
    reject(&mut game, remove_four.clone());
    game.pay_life(P, 3);
    game.prepare_triggers();
    settle(&mut game);
    act(&mut game, remove_four);
    target(&mut game, Target::Card(victim));
    pay_open(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(font, CounterKind::Blood), 1);
}

#[test]
fn theater_of_horrors_links_its_upkeep_exile_and_its_activation_unlocks_play() {
    let mut game = scenario(P);
    let theater = enter(&mut game, "Theater of Horrors");
    let shock = put(&mut game, P, "Shock", Zone::Library);
    upkeep(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(shock).zone, Zone::Exile);
    reject(&mut game, Action::AnnounceExile { card: shock });
    act(&mut game, activate(theater, 0));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    target(&mut game, Target::Player(Q));
    pay_open(&mut game);
    settle(&mut game);
    let mut blinked = game.clone();
    blinked.move_object(theater, Zone::Exile);
    blinked.move_object(theater, Zone::Battlefield);
    reject(&mut blinked, Action::AnnounceExile { card: shock });
    act(&mut game, Action::AnnounceExile { card: shock });
    target(&mut game, Target::Player(Q));
    pay_open(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[1].life, 17);
    assert_eq!(game.object_view(shock).zone, Zone::Graveyard);
}

#[test]
fn bedevil_can_destroy_artifacts_creatures_and_planeswalkers() {
    for name in ["Short Bow", "Hill Giant", "Ajani, Strength of the Pride"] {
        let mut game = scenario(P);
        let removal = put(&mut game, P, "Bedevil", Zone::Hand);
        let victim = put(&mut game, Q, name, Zone::Battlefield);
        if name == "Ajani, Strength of the Pride" {
            game.add_counter(victim, CounterKind::Loyalty, 4);
        }
        let land = put(&mut game, Q, "Forest", Zone::Battlefield);
        act(&mut game, Action::AnnounceCast { card: removal });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(land),
            },
        );
        target(&mut game, Target::Card(victim));
        pay_open(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    }
}
