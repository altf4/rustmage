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

fn begin_attackers(game: &mut Game) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
}

fn attack(game: &mut Game, card: CardId) {
    begin_attackers(game);
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
}

fn finish_scry(game: &mut Game) {
    while let Some(next) = game.legal_actions().into_iter().find(|action| {
        matches!(
            action,
            Action::ArrangeLibrary {
                destination: LibraryDestination::Top,
                ..
            }
        )
    }) {
        act(game, next);
    }
    settle(game);
}

fn seed_coins(game: &mut Game, faces: &[bool]) {
    for _ in 0..128 {
        let mut rng = game.state.rng;
        if faces.iter().all(|&heads| (rng.below(2) == 1) == heads) {
            return;
        }
        game.state.rng.next();
    }
    panic!("short coin fixture missing");
}

#[test]
fn amplifire_reveals_through_the_first_creature_and_keeps_base_stats_until_next_turn() {
    let mut game = scenario(P);
    let fire = enter(&mut game, "Amplifire");
    let hit = put(&mut game, P, "Hill Giant", Zone::Library);
    let shown = put(&mut game, P, "Shock", Zone::Library);
    upkeep(&mut game);
    settle(&mut game);
    assert_eq!(
        game.stats(fire),
        Stats {
            power: 6,
            toughness: 6
        }
    );
    assert_eq!(
        game.observe(Q)
            .zone_reveals
            .iter()
            .map(|row| row.card)
            .collect::<Vec<_>>(),
        [shown, hit].map(|id| game.object_view(id).card)
    );
    assert!(game.state.players[0].library[..2].contains(&shown));
    assert!(game.state.players[0].library[..2].contains(&hit));
    game.finish_cleanup();
    assert_eq!(game.state.active, Q);
    assert_eq!(
        game.stats(fire),
        Stats {
            power: 6,
            toughness: 6
        }
    );
    game.finish_cleanup();
    assert_eq!(game.state.active, P);
    assert_eq!(
        game.stats(fire),
        Stats {
            power: 1,
            toughness: 1
        }
    );
}

#[test]
fn cavalcade_and_roustabout_keep_the_attacked_player_and_planeswalker_separate() {
    let mut game = scenario(P);
    enter(&mut game, "Cavalcade of Calamity");
    let small = put(&mut game, P, "Tin Street Dodger", Zone::Battlefield);
    let large = put(&mut game, P, "Rakdos Roustabout", Zone::Battlefield);
    let walker = put(
        &mut game,
        Q,
        "Ajani, Strength of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 4);
    let walker = game.object_ref(walker);
    let first = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    begin_attackers(&mut game);
    act(&mut game, Action::Attack { card: small });
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: large,
            defender: walker,
        },
    );
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    assert_eq!(game.state.players[1].life, 19);
    pass_pair(&mut game);
    for blocker in [first, second] {
        act(
            &mut game,
            Action::Block {
                attacker: large,
                blocker,
            },
        );
    }
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.state.stack.len(), 1);
    game.move_object(large, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.counter_count(walker.card, CounterKind::Loyalty), 3);
    assert_eq!(game.state.players[1].life, 19);
}

#[test]
fn clamor_shaman_uses_riot_haste_to_stop_only_its_chosen_opposing_blocker() {
    let mut game = scenario(P);
    let shaman = put(&mut game, P, "Clamor Shaman", Zone::Hand);
    let cannot = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let can = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    cast(&mut game, shaman, None);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseEntryRiot { counter: false });
    assert!(game.keywords(shaman).contains(Keywords::HASTE));
    attack(&mut game, shaman);
    target(&mut game, Target::Card(cannot));
    settle(&mut game);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            attacker: shaman,
            blocker: cannot,
        },
    );
    act(
        &mut game,
        Action::Block {
            attacker: shaman,
            blocker: can,
        },
    );
}

#[test]
fn dagger_caster_damages_the_opponent_and_only_their_creatures() {
    let mut game = scenario(P);
    let ally = put(&mut game, P, "Tin Street Dodger", Zone::Battlefield);
    let victim = put(&mut game, Q, "Tin Street Dodger", Zone::Battlefield);
    let survivor = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let dagger = enter(&mut game, "Dagger Caster");
    assert_eq!(
        game.stats(dagger),
        Stats {
            power: 2,
            toughness: 3
        }
    );
    assert_eq!(game.state.players[1].life, 19);
    assert_eq!(game.object_view(survivor).damage, 1);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.object_view(ally).damage, 0);
}

#[test]
fn ghor_clan_wrecker_takes_either_riot_benefit_and_retains_menace() {
    for counter in [false, true] {
        let mut game = scenario(P);
        let wrecker = put(&mut game, P, "Ghor-Clan Wrecker", Zone::Hand);
        cast(&mut game, wrecker, None);
        pass_pair(&mut game);
        act(&mut game, Action::ChooseEntryRiot { counter });
        assert_eq!(
            game.counter_count(wrecker, CounterKind::PlusOne),
            u64::from(counter)
        );
        assert_eq!(game.keywords(wrecker).contains(Keywords::HASTE), !counter);
        assert!(game.keywords(wrecker).contains(Keywords::MENACE));
    }
}

#[test]
fn immolation_shaman_punishes_opposing_equip_and_buys_menace_for_itself() {
    let mut game = scenario(Q);
    let shaman = put(&mut game, P, "Immolation Shaman", Zone::Battlefield);
    let bow = put(&mut game, Q, "Short Bow", Zone::Battlefield);
    let creature = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let forest = put(&mut game, Q, "Forest", Zone::Battlefield);
    act(&mut game, Action::TapMana { card: forest });
    assert!(game.state.stack.is_empty());
    act(&mut game, activate(bow, 0));
    target(&mut game, Target::Card(creature));
    pay_open(&mut game);
    assert_eq!(game.state.stack.last().unwrap().source.unwrap().id, shaman);
    settle(&mut game);
    assert_eq!(game.state.players[1].life, 19);
    game.state.priority = P;
    act(&mut game, activate(shaman, 0));
    pay_open(&mut game);
    settle(&mut game);
    assert!(game.keywords(shaman).contains(Keywords::MENACE));
    assert_eq!(
        game.stats(shaman),
        Stats {
            power: 4,
            toughness: 6
        }
    );
}

#[test]
fn mirror_march_creates_one_hasty_copy_per_consecutive_win_and_exiles_them() {
    let mut game = scenario(P);
    let march = enter(&mut game, "Mirror March");
    let creature = put(&mut game, P, "Hill Giant", Zone::Hand);
    seed_coins(&mut game, &[true, true, false]);
    cast(&mut game, creature, None);
    pass_pair(&mut game);
    game.move_object(march, Zone::Exile);
    settle(&mut game);
    let copies: Vec<_> = game.controlled_token_ids(P).collect();
    assert_eq!(copies.len(), 2);
    for &copy in &copies {
        assert_eq!(game.object_view(copy).card, game.object_view(creature).card);
        assert!(game.keywords(copy).contains(Keywords::HASTE));
    }
    game.begin_step(Step::End);
    game.prepare_triggers();
    settle(&mut game);
    assert!(copies.into_iter().all(|copy| !game.on_battlefield(copy)));
    assert!(game.on_battlefield(creature));
}

#[test]
fn noxious_groodion_destroys_a_bigger_combat_blocker_with_deathtouch() {
    let mut game = scenario(P);
    let groodion = put(&mut game, P, "Noxious Groodion", Zone::Battlefield);
    let blocker = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    attack(&mut game, groodion);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::Block {
            attacker: groodion,
            blocker,
        },
    );
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
}

#[test]
fn plague_wight_shrinks_both_creatures_once_after_the_wight_leaves() {
    let mut game = scenario(P);
    let wight = put(&mut game, P, "Plague Wight", Zone::Battlefield);
    let first = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    attack(&mut game, wight);
    pass_pair(&mut game);
    for blocker in [first, second] {
        act(
            &mut game,
            Action::Block {
                attacker: wight,
                blocker,
            },
        );
    }
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.state.stack.len(), 1);
    game.move_object(wight, Zone::Exile);
    settle(&mut game);
    assert_eq!(
        game.stats(first),
        Stats {
            power: 1,
            toughness: 1
        }
    );
    assert_eq!(
        game.stats(second),
        Stats {
            power: 2,
            toughness: 2
        }
    );
}

#[test]
fn ragefire_deals_three_only_to_a_creature() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Ragefire", Zone::Hand);
    let victim = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let walker = put(
        &mut game,
        Q,
        "Ajani, Strength of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 4);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(walker),
        },
    );
    target(&mut game, Target::Card(victim));
    pay_open(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.state.players[1].life, 20);
}

#[test]
fn rakdos_the_showstopper_skips_devils_and_changelings_and_destroys_tails() {
    let mut game = scenario(P);
    let first = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let devil = put(&mut game, Q, "Mayhem Devil", Zone::Battlefield);
    let changeling = put(&mut game, Q, "Realmwalker", Zone::Battlefield);
    seed_coins(&mut game, &[false, true]);
    let rakdos = enter(&mut game, "Rakdos, the Showstopper");
    assert!(
        game.keywords(rakdos)
            .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
    );
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    for survivor in [second, devil, changeling, rakdos] {
        assert!(game.on_battlefield(survivor));
    }
}

#[test]
fn rubble_reading_destroys_a_basic_land_then_scries_two() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Rubble Reading", Zone::Hand);
    let forest = put(&mut game, Q, "Forest", Zone::Battlefield);
    let bottom = put(&mut game, P, "Shock", Zone::Library);
    let top = put(&mut game, P, "Island", Zone::Library);
    cast(&mut game, spell, Some(Target::Card(forest)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(forest).zone, Zone::Graveyard);
    for card in [bottom, top] {
        assert!(game.legal_actions().iter().any(|action| matches!(action,
            Action::ArrangeLibrary { card: candidate, .. } if *candidate == card)));
    }
    finish_scry(&mut game);
}

#[test]
fn rumbling_ruin_uses_total_counters_at_resolution_and_live_blocker_power() {
    let mut game = scenario(P);
    let attacker = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    game.add_counter(attacker, CounterKind::PlusOne, 2);
    let legal = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    enter(&mut game, "Rumbling Ruin");
    let late = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    game.add_counter(attacker, CounterKind::PlusOne, 2);
    attack(&mut game, attacker);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            attacker,
            blocker: late,
        },
    );
    act(
        &mut game,
        Action::Block {
            attacker,
            blocker: legal,
        },
    );
}

#[test]
fn spire_mangler_has_flash_and_can_target_itself_but_not_an_opposing_flier() {
    let mut game = scenario(P);
    game.state.active = Q;
    game.state.step = Step::Upkeep;
    let card = put(&mut game, P, "Spire Mangler", Zone::Hand);
    let opponent = put(&mut game, Q, "Serra Angel", Zone::Battlefield);
    cast(&mut game, card, None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opponent),
        },
    );
    target(&mut game, Target::Card(card));
    settle(&mut game);
    assert!(game.keywords(card).contains(Keywords::FLYING));
    assert_eq!(
        game.stats(card),
        Stats {
            power: 4,
            toughness: 1
        }
    );
}

#[test]
fn storm_strike_grants_first_strike_and_power_before_scrying() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Storm Strike", Zone::Hand);
    let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    cast(&mut game, spell, Some(Target::Card(bear)));
    pass_pair(&mut game);
    assert!(game.keywords(bear).contains(Keywords::FIRST_STRIKE));
    assert_eq!(
        game.stats(bear),
        Stats {
            power: 3,
            toughness: 2
        }
    );
    assert!(
        game.legal_actions()
            .iter()
            .any(|a| matches!(a, Action::ArrangeLibrary { .. }))
    );
    finish_scry(&mut game);
}

#[test]
fn thirsting_shade_pumps_and_gains_life_equal_to_its_combat_damage() {
    let mut game = scenario(P);
    let shade = put(&mut game, P, "Thirsting Shade", Zone::Battlefield);
    act(&mut game, activate(shade, 0));
    pay_open(&mut game);
    settle(&mut game);
    assert_eq!(
        game.stats(shade),
        Stats {
            power: 2,
            toughness: 2
        }
    );
    attack(&mut game, shade);
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    assert_eq!(
        (game.state.players[0].life, game.state.players[1].life),
        (22, 18)
    );
}

#[test]
fn tin_street_dodger_can_be_blocked_only_by_a_creature_with_defender() {
    let mut game = scenario(P);
    let dodger = enter(&mut game, "Tin Street Dodger");
    let wall = put(&mut game, Q, "Wall of Runes", Zone::Battlefield);
    let bear = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    act(&mut game, activate(dodger, 0));
    pay_open(&mut game);
    settle(&mut game);
    attack(&mut game, dodger);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            attacker: dodger,
            blocker: bear,
        },
    );
    act(
        &mut game,
        Action::Block {
            attacker: dodger,
            blocker: wall,
        },
    );
}

#[test]
fn carrion_imp_targets_first_then_offers_exile_and_life() {
    for accept in [false, true] {
        let mut game = scenario(P);
        let imp = put(&mut game, P, "Carrion Imp", Zone::Hand);
        let creature = put(&mut game, Q, "Bear Cub", Zone::Graveyard);
        let noncreature = put(&mut game, P, "Shock", Zone::Graveyard);
        cast(&mut game, imp, None);
        pass_pair(&mut game);
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(noncreature),
            },
        );
        target(&mut game, Target::Card(creature));
        pass_pair(&mut game);
        act(&mut game, Action::ChooseOptional { accept });
        settle(&mut game);
        assert!(game.keywords(imp).contains(Keywords::FLYING));
        assert_eq!(game.state.players[0].life, 20 + 2 * i128::from(accept));
        assert_eq!(
            game.object_view(creature).zone,
            if accept { Zone::Exile } else { Zone::Graveyard }
        );
    }
}

#[test]
fn black_afterlife_creatures_create_the_printed_spirits_only_on_death() {
    for (name, amount) in [
        ("Debtors' Transport", 2),
        ("Orzhov Enforcer", 1),
        ("Orzhov Racketeers", 2),
    ] {
        let mut game = scenario(P);
        let source = enter(&mut game, name);
        if name == "Orzhov Enforcer" {
            assert!(game.keywords(source).contains(Keywords::DEATHTOUCH));
        }
        let mut exiled = game.clone();
        exiled.move_object(source, Zone::Exile);
        assert_eq!(exiled.controlled_token_ids(P).count(), 0);
        game.move_object(source, Zone::Graveyard);
        game.prepare_triggers();
        settle(&mut game);
        let mut made = 0;
        for id in game.controlled_token_ids(P) {
            let spirit = game.object_view(id);
            assert_eq!((spirit.power, spirit.toughness, spirit.colors), (1, 1, 5));
            assert!(spirit.has_subtype("Spirit"));
            assert!(spirit.keywords.contains(Keywords::FLYING));
            made += 1;
        }
        assert_eq!(made, amount);
    }
}

#[test]
fn orzhov_racketeers_makes_the_combat_damaged_player_discard() {
    let mut game = scenario(P);
    let attacker = put(&mut game, P, "Orzhov Racketeers", Zone::Battlefield);
    let card = put(&mut game, Q, "Forest", Zone::Hand);
    let other = put(&mut game, Q, "Island", Zone::Hand);
    attack(&mut game, attacker);
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    assert_eq!(game.state.players[1].life, 17);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(Q));
    act(&mut game, Action::Discard { card });
    settle(&mut game);
    assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    assert_eq!(game.object_view(other).zone, Zone::Hand);
}

#[test]
fn deface_modes_distinguish_artifacts_from_creatures_with_defender() {
    for mode in [0, 1] {
        let mut game = scenario(P);
        let spell = put(&mut game, P, "Deface", Zone::Hand);
        let artifact = put(&mut game, Q, "Short Bow", Zone::Battlefield);
        let wall = put(&mut game, Q, "Wall of Runes", Zone::Battlefield);
        let ordinary = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseMode { mode });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(ordinary),
            },
        );
        let victim = if mode == 0 { artifact } else { wall };
        target(&mut game, Target::Card(victim));
        pay_open(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    }
}

#[test]
fn footlight_fiend_can_be_paid_for_either_way_and_deals_damage_when_it_dies() {
    for mana in [[0, 0, 1, 0, 0, 0], [0, 0, 0, 1, 0, 0]] {
        let mut game = scenario(P);
        game.state.players[0].mana = mana;
        let fiend = enter(&mut game, "Footlight Fiend");
        game.move_object(fiend, Zone::Graveyard);
        game.prepare_triggers();
        target(&mut game, Target::Player(Q));
        settle(&mut game);
        assert_eq!(game.state.players[1].life, 19);
    }
}

#[test]
fn gates_ablaze_counts_only_the_controllers_gates_and_hits_both_creature_boards() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Gates Ablaze", Zone::Hand);
    put(&mut game, P, "Rakdos Guildgate", Zone::Battlefield);
    let second = put(&mut game, P, "Azorius Guildgate", Zone::Battlefield);
    put(&mut game, Q, "Rakdos Guildgate", Zone::Battlefield);
    let own = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let other = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    cast(&mut game, spell, None);
    let mut fewer = game.clone();
    fewer.move_object(second, Zone::Exile);
    settle(&mut fewer);
    assert_eq!(
        (
            fewer.object_view(own).damage,
            fewer.object_view(other).damage
        ),
        (1, 1)
    );
    settle(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Graveyard);
    assert_eq!(game.object_view(other).zone, Zone::Graveyard);
}

#[test]
fn get_the_point_still_scries_after_attempting_to_destroy_an_indestructible_target() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Get the Point", Zone::Hand);
    let target_card = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    game.grant_keyword_effects(
        &[target_card],
        game.object_ref(target_card),
        Keywords::INDESTRUCTIBLE,
    );
    cast(&mut game, spell, Some(Target::Card(target_card)));
    pass_pair(&mut game);
    assert!(game.on_battlefield(target_card));
    assert!(
        game.legal_actions()
            .iter()
            .any(|a| matches!(a, Action::ArrangeLibrary { .. }))
    );
    finish_scry(&mut game);
}

#[test]
fn goblin_gathering_counts_only_same_named_cards_in_its_controllers_graveyard() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Goblin Gathering", Zone::Hand);
    let earlier = put(&mut game, P, "Goblin Gathering", Zone::Graveyard);
    put(&mut game, P, "Goblin Gathering", Zone::Graveyard);
    put(&mut game, Q, "Goblin Gathering", Zone::Graveyard);
    cast(&mut game, spell, None);
    game.move_object(earlier, Zone::Exile);
    settle(&mut game);
    let ids: Vec<_> = game.controlled_token_ids(P).collect();
    assert_eq!(ids.len(), 3);
    for id in ids {
        let goblin = game.object_view(id);
        assert_eq!((goblin.power, goblin.toughness, goblin.colors), (1, 1, 8));
        assert!(goblin.has_subtype("Goblin"));
    }
}

#[test]
fn grotesque_demise_rechecks_the_targets_live_power() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Grotesque Demise", Zone::Hand);
    let borderline = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let oversized = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(oversized),
        },
    );
    target(&mut game, Target::Card(borderline));
    pay_open(&mut game);
    let mut grow = game.clone();
    grow.add_counter(borderline, CounterKind::PlusOne, 1);
    settle(&mut grow);
    assert!(grow.on_battlefield(borderline));
    settle(&mut game);
    assert_eq!(game.object_view(borderline).zone, Zone::Exile);
}

#[test]
fn ill_gotten_inheritance_drains_at_upkeep_and_pays_its_source_as_an_activation_cost() {
    let mut game = scenario(P);
    let card = enter(&mut game, "Ill-Gotten Inheritance");
    upkeep(&mut game);
    settle(&mut game);
    assert_eq!(
        (game.state.players[0].life, game.state.players[1].life),
        (21, 19)
    );
    act(&mut game, activate(card, 0));
    target(&mut game, Target::Player(Q));
    pay_open(&mut game);
    assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(
        (game.state.players[0].life, game.state.players[1].life),
        (25, 15)
    );
}

#[test]
fn judith_boosts_other_controlled_creatures_and_triggers_for_each_nontoken_death() {
    let mut game = scenario(P);
    let judith = enter(&mut game, "Judith, the Scourge Diva");
    let ally = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let token =
        game.create_token_batch_capture(P, Card::from_catalogue_id(5324), 1, false, None, true)[0];
    assert_eq!(
        (
            game.stats(judith).power,
            game.stats(ally).power,
            game.stats(enemy).power
        ),
        (2, 3, 2)
    );
    let sources = game.death_trigger_sources();
    let events = game.move_objects_raw(&[judith, ally, token.card], Zone::Graveyard);
    game.finish_zone_events(&events, &sources);
    game.prepare_triggers();
    loop {
        if matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut game, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
        } else if game.legal_actions().contains(&Action::ChooseTarget {
            target: Target::Player(Q),
        }) {
            target(&mut game, Target::Player(Q));
        } else {
            break;
        }
    }
    assert_eq!(game.state.stack.len(), 2);
    settle(&mut game);
    assert_eq!(game.state.players[1].life, 18);
}

#[test]
fn rakdos_firewheeler_can_omit_its_creature_target_and_keep_the_opponent_target() {
    for choose_creature in [false, true] {
        let mut game = scenario(P);
        let card = put(&mut game, P, "Rakdos Firewheeler", Zone::Hand);
        let creature = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
        cast(&mut game, card, None);
        pass_pair(&mut game);
        target(&mut game, Target::Player(Q));
        if choose_creature {
            target(&mut game, Target::Card(creature));
        }
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        settle(&mut game);
        assert_eq!(game.state.players[1].life, 18);
        assert_eq!(game.on_battlefield(creature), !choose_creature);
    }
}

#[test]
fn rakdos_locket_produces_both_colors_and_uses_a_mixed_hybrid_draw_payment() {
    let mut game = scenario(P);
    let locket = enter(&mut game, "Rakdos Locket");
    let mut available = game
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::ActivateMana {
                card, production, ..
            } if card == locket => Some(production),
            _ => None,
        })
        .collect::<Vec<_>>();
    available.sort();
    assert_eq!(available, [[0, 0, 0, 1, 0, 0], [0, 0, 1, 0, 0, 0]]);
    game.state.players[0].mana = [0, 0, 2, 2, 0, 0];
    act(&mut game, activate(locket, 1));
    if matches!(game.state.pending, Pending::ActivationCost { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::ChooseActivationCost { .. })
        });
    }
    pay_open(&mut game);
    assert_eq!(game.object_view(locket).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 2);
}

#[test]
fn rakdos_trumpeter_pumps_power_without_changing_toughness_or_menace() {
    let mut game = scenario(P);
    let card = enter(&mut game, "Rakdos Trumpeter");
    act(&mut game, activate(card, 0));
    pay_open(&mut game);
    settle(&mut game);
    assert_eq!(
        game.stats(card),
        Stats {
            power: 3,
            toughness: 3
        }
    );
    assert!(game.keywords(card).contains(Keywords::MENACE));
}

#[test]
fn scorchmark_exiles_its_exact_creature_if_it_dies_later_in_the_turn() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Scorchmark", Zone::Hand);
    let victim = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    cast(&mut game, spell, Some(Target::Card(victim)));
    settle(&mut game);
    assert_eq!(game.object_view(victim).damage, 2);
    let finisher = put(&mut game, P, "Shock", Zone::Hand);
    cast(&mut game, finisher, Some(Target::Card(victim)));
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Exile);
}

#[test]
fn the_haunt_makes_the_defending_player_discard_and_counts_the_actual_arrival() {
    let mut game = scenario(P);
    let haunt = put(&mut game, P, "The Haunt of Hightower", Zone::Battlefield);
    let first = put(&mut game, Q, "Shock", Zone::Hand);
    let other = put(&mut game, Q, "Forest", Zone::Hand);
    attack(&mut game, haunt);
    pass_pair(&mut game);
    act(&mut game, Action::Discard { card: first });
    settle(&mut game);
    assert_eq!(game.object_view(other).zone, Zone::Hand);
    assert_eq!(game.counter_count(haunt, CounterKind::PlusOne), 1);
    assert!(
        game.keywords(haunt)
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
}

#[test]
fn vindictive_vampire_sees_another_creatures_death_even_if_it_dies_at_the_same_time() {
    let mut game = scenario(P);
    let vampire = enter(&mut game, "Vindictive Vampire");
    let other = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let rival = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let sources = game.death_trigger_sources();
    let events = game.move_objects_raw(&[vampire, other, rival], Zone::Graveyard);
    game.finish_zone_events(&events, &sources);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    assert_eq!(
        (game.state.players[0].life, game.state.players[1].life),
        (21, 19)
    );
}

fn split_action(card: CardId, half: SplitHalf) -> Action {
    Action::AnnounceSplit {
        card,
        half,
        method: CastMethod::Normal,
        flash_surcharge: false,
    }
}

fn begin_split(game: &mut Game, card: CardId, half: SplitHalf) {
    act(game, split_action(card, half));
    if matches!(game.state.pending, Pending::SpellCost { .. }) {
        choose(game, |action| {
            matches!(action, Action::ChooseSpellCost { .. })
        });
    }
}

fn optional_target_done(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

#[test]
fn bankrupt_in_blood_spends_two_distinct_controlled_creatures_before_drawing() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Bankrupt in Blood", Zone::Hand);
    let first = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let announce = Action::AnnounceCast { card: spell };
    reject(&mut game, announce.clone());
    let second = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let a = game.object_ref(first);
    let b = game.object_ref(second);
    act(&mut game, announce);
    if game.legal_actions().contains(&Action::BeginOrderedCosts) {
        act(&mut game, Action::BeginOrderedCosts);
    }
    let choose_clause = |game: &mut Game, kind| {
        let clause = game
            .observe(P)
            .cast_costs
            .unwrap()
            .clauses
            .iter()
            .position(|cost| cost.clause == kind && !cost.paid)
            .unwrap() as u16;
        act(game, Action::ChooseCastCost { clause });
    };
    if !game
        .legal_actions()
        .contains(&Action::ChooseAdditionalCost { object: a })
    {
        choose_clause(&mut game, CastCostClause::Additional);
    }
    act(&mut game, Action::ChooseAdditionalCost { object: a });
    reject(&mut game, Action::ChooseAdditionalCost { object: a });
    act(&mut game, Action::ChooseAdditionalCost { object: b });
    if !matches!(
        game.state.pending,
        Pending::PayCosts { .. } | Pending::Priority
    ) {
        choose_clause(&mut game, CastCostClause::Mana);
    }
    pay_open(&mut game);
    for sacrificed in [first, second] {
        assert_eq!(game.object_view(sacrificed).zone, Zone::Graveyard);
    }
    settle(&mut game);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 3);
}

#[test]
fn bedeck_and_bedazzle_use_distinct_costs_and_keep_independent_targets() {
    let mut small = scenario(P);
    let spell = put(&mut small, P, "Bedeck // Bedazzle", Zone::Hand);
    assert_eq!(small.object_view(spell).card.fixed_mana_value(), 8);
    let victim = put(&mut small, Q, "Colossal Dreadmaw", Zone::Battlefield);
    small.state.players[0].mana = [0, 0, 1, 1, 0, 0];
    begin_split(&mut small, spell, SplitHalf::Left);
    target(&mut small, Target::Card(victim));
    pay_open(&mut small);
    assert_eq!(small.state.stack.last().unwrap().mana_value(), 2);
    settle(&mut small);
    assert_eq!(
        small.stats(victim),
        Stats {
            power: 9,
            toughness: 3
        }
    );

    let mut large = scenario(P);
    let spell = put(&mut large, P, "Bedeck // Bedazzle", Zone::Hand);
    let basic = put(&mut large, Q, "Forest", Zone::Battlefield);
    let nonbasic = put(&mut large, Q, "Rakdos Guildgate", Zone::Battlefield);
    begin_split(&mut large, spell, SplitHalf::Right);
    reject(
        &mut large,
        Action::ChooseTarget {
            target: Target::Card(basic),
        },
    );
    target(&mut large, Target::Card(nonbasic));
    target(&mut large, Target::Player(Q));
    pay_open(&mut large);
    let mut disappeared = large.clone();
    disappeared.move_object(nonbasic, Zone::Exile);
    settle(&mut disappeared);
    assert_eq!(disappeared.state.players[1].life, 18);
    settle(&mut large);
    assert_eq!(large.object_view(nonbasic).zone, Zone::Graveyard);
    assert_eq!(large.state.players[1].life, 18);
}

#[test]
fn carnival_damages_its_permanent_and_controller_and_carnage_discards_two() {
    let mut game = scenario(P);
    let one = put(&mut game, P, "Carnival // Carnage", Zone::Hand);
    let victim = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let first = put(&mut game, Q, "Forest", Zone::Hand);
    let second = put(&mut game, Q, "Island", Zone::Hand);
    let other = put(&mut game, Q, "Mountain", Zone::Hand);
    begin_split(&mut game, one, SplitHalf::Left);
    target(&mut game, Target::Card(victim));
    pay_open(&mut game);
    let mut unchanged = game.clone();
    settle(&mut unchanged);
    assert_eq!(unchanged.object_view(victim).damage, 1);
    assert_eq!(unchanged.state.players[0].life, 20);
    assert_eq!(unchanged.state.players[1].life, 19);
    game.change_controller(game.object_ref(victim), P);
    settle(&mut game);
    assert_eq!(game.object_view(victim).damage, 1);
    assert_eq!(game.state.players[0].life, 19);
    assert_eq!(game.state.players[1].life, 20);

    let two = put(&mut game, P, "Carnival // Carnage", Zone::Hand);
    begin_split(&mut game, two, SplitHalf::Right);
    target(&mut game, Target::Player(Q));
    pay_open(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.state.players[1].life, 17);
    act(&mut game, Action::Discard { card: first });
    act(&mut game, Action::Discard { card: second });
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
    assert_eq!(game.object_view(other).zone, Zone::Hand);
}

#[test]
fn bloodmist_infiltrator_can_sacrifice_only_another_creature_to_become_unblockable() {
    let mut game = scenario(P);
    let attacker = put(&mut game, P, "Bloodmist Infiltrator", Zone::Battlefield);
    let donor = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let blocker = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    attack(&mut game, attacker);
    pass_pair(&mut game);
    let self_cost = Action::Sacrifice {
        object: game.object_ref(attacker),
    };
    let donor_cost = Action::Sacrifice {
        object: game.object_ref(donor),
    };
    reject(&mut game, self_cost);
    act(&mut game, donor_cost);
    settle(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.object_view(donor).zone, Zone::Graveyard);
    reject(&mut game, Action::Block { attacker, blocker });
}

#[test]
fn burning_tree_vandal_can_choose_riot_haste_and_discard_to_draw_on_attack() {
    let mut game = scenario(P);
    let vandal = put(&mut game, P, "Burning-Tree Vandal", Zone::Hand);
    let discard = put(&mut game, P, "Forest", Zone::Hand);
    let other = put(&mut game, P, "Island", Zone::Hand);
    cast(&mut game, vandal, None);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseEntryRiot { counter: false });
    attack(&mut game, vandal);
    pass_pair(&mut game);
    assert!(game.observe(Q).effect_choice.is_none());
    let checkpoint = game.snapshot();
    act(&mut game, Action::DeclineEffectPayment);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 0);
    assert_eq!(game.object_view(discard).zone, Zone::Hand);
    game.restore(&checkpoint).unwrap();
    act(&mut game, Action::Discard { card: discard });
    settle(&mut game);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.object_view(other).zone, Zone::Hand);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 1);
}

#[test]
fn clear_the_stage_keeps_its_optional_graveyard_target_until_the_power_check() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Clear the Stage", Zone::Hand);
    let own = put(&mut game, P, "Colossal Dreadmaw", Zone::Battlefield);
    let victim = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let grave = put(&mut game, P, "Hill Giant", Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card: spell });
    target(&mut game, Target::Card(victim));
    target(&mut game, Target::Card(grave));
    optional_target_done(&mut game);
    pay_open(&mut game);

    let mut no_longer_large = game.clone();
    no_longer_large.move_object(own, Zone::Exile);
    settle(&mut no_longer_large);
    assert_eq!(no_longer_large.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(no_longer_large.object_view(grave).zone, Zone::Graveyard);

    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.object_view(grave).zone, Zone::Hand);
}

#[test]
fn consign_to_the_pit_deals_damage_to_the_legal_creatures_controller_even_if_it_survives() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Consign to the Pit", Zone::Hand);
    let victim = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    game.grant_keyword_effects(&[victim], game.object_ref(victim), Keywords::INDESTRUCTIBLE);
    cast(&mut game, spell, Some(Target::Card(victim)));
    game.change_controller(game.object_ref(victim), Q);
    settle(&mut game);
    assert_eq!(game.state.players[0].life, 20);
    assert_eq!(game.state.players[1].life, 18);
    assert!(game.on_battlefield(victim));
}

#[test]
fn cult_guildmage_can_make_a_player_discard_only_as_a_sorcery_and_ping_off_turn() {
    let mut game = scenario(P);
    let mage = put(&mut game, P, "Cult Guildmage", Zone::Battlefield);
    let card = put(&mut game, Q, "Forest", Zone::Hand);
    let other = put(&mut game, Q, "Island", Zone::Hand);
    let mut off_turn = game.clone();
    off_turn.state.active = Q;
    reject(&mut off_turn, activate(mage, 0));
    act(&mut off_turn, activate(mage, 1));
    target(&mut off_turn, Target::Player(Q));
    pay_open(&mut off_turn);
    settle(&mut off_turn);
    assert_eq!(off_turn.state.players[1].life, 19);
    act(&mut game, activate(mage, 0));
    target(&mut game, Target::Player(Q));
    pay_open(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::Discard { card });
    settle(&mut game);
    assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    assert_eq!(game.object_view(other).zone, Zone::Hand);
    assert!(game.object_view(mage).tapped);
}

#[test]
fn fireblade_artist_can_pay_itself_before_choosing_the_reflexive_damage_target() {
    let mut game = scenario(P);
    let artist = put(&mut game, P, "Fireblade Artist", Zone::Battlefield);
    assert!(game.keywords(artist).contains(Keywords::HASTE));
    upkeep(&mut game);
    pass_pair(&mut game);
    let object = game.object_ref(artist);
    act(&mut game, Action::Sacrifice { object });
    assert_eq!(game.object_view(artist).zone, Zone::Graveyard);
    target(&mut game, Target::Player(Q));
    settle(&mut game);
    assert_eq!(game.state.players[1].life, 18);
}

#[test]
fn pestilent_spirit_grants_its_controllers_spell_deathtouch_only_while_present() {
    let mut game = scenario(P);
    let spirit = enter(&mut game, "Pestilent Spirit");
    let spell = put(&mut game, P, "Shock", Zone::Hand);
    let victim = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    assert!(
        game.keywords(spirit)
            .contains(Keywords::MENACE.union(Keywords::DEATHTOUCH))
    );
    cast(&mut game, spell, Some(Target::Card(victim)));
    let mut without = game.clone();
    without.move_object(spirit, Zone::Exile);
    settle(&mut without);
    assert!(without.on_battlefield(victim));
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
}

#[test]
fn spear_spewer_uses_the_stack_and_damages_both_players() {
    let mut game = scenario(P);
    let spewer = put(&mut game, P, "Spear Spewer", Zone::Battlefield);
    assert!(game.keywords(spewer).contains(Keywords::DEFENDER));
    act(&mut game, activate(spewer, 0));
    pay_open(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    assert!(game.object_view(spewer).tapped);
    assert_eq!(
        (game.state.players[0].life, game.state.players[1].life),
        (19, 19)
    );
}

#[test]
fn smelt_ward_ignus_sacrifices_itself_to_steal_untap_and_hasten_a_small_creature() {
    let mut game = scenario(P);
    let ignus = put(&mut game, P, "Smelt-Ward Ignus", Zone::Battlefield);
    let victim = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let large = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    game.state.objects[victim as usize].tapped = true;
    act(&mut game, activate(ignus, 0));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(large),
        },
    );
    target(&mut game, Target::Card(victim));
    pay_open(&mut game);
    assert_eq!(game.object_view(ignus).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(victim).controller, P);
    assert!(!game.object_view(victim).tapped);
    assert!(game.keywords(victim).contains(Keywords::HASTE));
    game.finish_cleanup();
    assert_eq!(game.object_view(victim).controller, Q);
}

#[test]
fn undercity_scavenger_sacrifices_another_creature_then_adds_two_counters_and_scries() {
    let mut game = scenario(P);
    let donor = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let scavenger = put(&mut game, P, "Undercity Scavenger", Zone::Hand);
    cast(&mut game, scavenger, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let invalid = game.object_ref(scavenger);
    let valid = game.object_ref(donor);
    reject(&mut game, Action::Sacrifice { object: invalid });
    act(&mut game, Action::Sacrifice { object: valid });
    assert_eq!(game.counter_count(scavenger, CounterKind::PlusOne), 2);
    assert!(
        game.legal_actions()
            .iter()
            .any(|action| matches!(action, Action::ArrangeLibrary { .. }))
    );
    finish_scry(&mut game);
}

#[test]
fn undercitys_embrace_checks_power_after_the_opponents_sacrifice() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Undercity's Embrace", Zone::Hand);
    put(&mut game, P, "Colossal Dreadmaw", Zone::Battlefield);
    let donor = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    cast(&mut game, spell, Some(Target::Player(Q)));
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(Q));
    let object = game.object_ref(donor);
    act(&mut game, Action::Sacrifice { object });
    settle(&mut game);
    assert_eq!(game.object_view(donor).zone, Zone::Graveyard);
    assert_eq!(game.state.players[0].life, 24);
}

fn zombie_count(game: &Game, player: Player) -> usize {
    game.controlled_token_ids(player)
        .filter(|&card| game.object_view(card).card == Card::from_catalogue_id(5258))
        .count()
}

#[test]
fn awaken_the_erstwhile_counts_replaced_discards_by_their_own_players() {
    let mut game = scenario(P);
    put(&mut game, P, "Rest in Peace", Zone::Battlefield);
    let own_discard = put(&mut game, P, "Mountain", Zone::Hand);
    let opposing_discards = [
        put(&mut game, Q, "Swamp", Zone::Hand),
        put(&mut game, Q, "Bear Cub", Zone::Hand),
    ];
    let spell = put(&mut game, P, "Awaken the Erstwhile", Zone::Hand);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    act(&mut game, Action::Discard { card: own_discard });
    assert_eq!(game.actor(), Some(Q));
    for card in opposing_discards {
        assert_eq!(game.object_view(own_discard).zone, Zone::Hand);
        assert!(game.observe(Q).objects.iter().all(|o| o.id != own_discard));
        act(&mut game, Action::Discard { card });
    }
    settle(&mut game);
    for card in [own_discard, opposing_discards[0], opposing_discards[1]] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
    }
    assert_eq!((zombie_count(&game, P), zombie_count(&game, Q)), (1, 2));
}

#[test]
fn captive_audience_enters_under_the_opponent_and_uses_each_mode_once() {
    let mut game = scenario(P);
    let audience = enter(&mut game, "Captive Audience");
    let discard = put(&mut game, Q, "Swamp", Zone::Hand);
    assert_eq!(game.object_view(audience).controller, Q);
    assert_eq!(game.object_view(audience).owner, P);
    upkeep(&mut game);
    assert!(game.state.stack.is_empty());
    assert!(
        !game
            .legal_actions()
            .contains(&Action::ChooseMode { mode: 0 })
    );

    game.state.active = Q;
    game.state.priority = Q;
    for mode in 0..3 {
        upkeep(&mut game);
        if !game.legal_actions().contains(&Action::ChooseMode { mode }) {
            choose(&mut game, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
        }
        assert_eq!(game.actor(), Some(Q));
        for used in 0..mode {
            reject(&mut game, Action::ChooseMode { mode: used });
        }
        act(&mut game, Action::ChooseMode { mode });
        if mode == 1 {
            pass_pair(&mut game);
            assert_eq!(game.actor(), Some(Q));
            act(&mut game, Action::Discard { card: discard });
        }
        settle(&mut game);
    }
    assert_eq!(game.state.players[1].life, 4);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!((zombie_count(&game, P), zombie_count(&game, Q)), (5, 0));
    upkeep(&mut game);
    assert!(game.state.stack.is_empty());
    assert!(
        !game
            .legal_actions()
            .iter()
            .any(|action| matches!(action, Action::ChooseMode { .. }))
    );
}

#[test]
fn cry_of_the_carnarium_exiles_creature_deaths_on_both_sides_only_this_turn() {
    let mut game = scenario(P);
    let old = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let previous_death = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    game.move_object(previous_death, Zone::Graveyard);
    let current_death = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let survivor = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, P, "Cry of the Carnarium", Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.object_view(old).zone, Zone::Graveyard);
    assert_eq!(game.object_view(previous_death).zone, Zone::Exile);
    assert_eq!(game.object_view(current_death).zone, Zone::Exile);
    assert_eq!(game.stats(survivor).toughness, 1);
    game.move_object(survivor, Zone::Graveyard);
    assert_eq!(game.object_view(survivor).zone, Zone::Exile);

    game.finish_cleanup();
    let future = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    game.move_object(future, Zone::Graveyard);
    assert_eq!(game.object_view(future).zone, Zone::Graveyard);
}

#[test]
fn electrodominance_uses_paid_x_for_damage_and_the_private_free_cast_limit() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Electrodominance", Zone::Hand);
    let cheap = put(&mut game, P, "Bear Cub", Zone::Hand);
    let expensive = put(&mut game, P, "Hill Giant", Zone::Hand);
    game.state.players[0].mana = [0, 0, 0, 2, 0, 2];
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseX { value: 2 });
    target(&mut game, Target::Player(Q));
    pay_open(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.state.players[1].life, 18);
    assert!(game.observe(Q).resolution_free_casts.is_none());
    let free = |card| Action::CastFreeDuringResolution {
        object: game.object_ref(card),
        face: CastFace::Normal,
    };
    let expensive_cast = free(expensive);
    let cheap_cast = free(cheap);
    reject(&mut game, expensive_cast);
    act(&mut game, cheap_cast);
    pay_open(&mut game);
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert_eq!(game.object_view(cheap).zone, Zone::Battlefield);
    assert_eq!(game.state.players[0].mana, [0; 6]);
}

#[test]
fn flames_of_the_raze_boar_checks_current_power_and_spares_its_first_recipient() {
    for enabled in [true, false] {
        let mut game = scenario(P);
        let own = put(&mut game, P, "Colossal Dreadmaw", Zone::Battlefield);
        let victim = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
        let nearby = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
        let spell = put(&mut game, P, "Flames of the Raze-Boar", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(own),
            },
        );
        target(&mut game, Target::Card(victim));
        pay_open(&mut game);
        if !enabled {
            game.move_object(own, Zone::Exile);
        }
        settle(&mut game);
        assert_eq!(game.object_view(victim).zone, Zone::Battlefield);
        assert_eq!(game.object_view(victim).damage, 4);
        assert_eq!(game.object_view(own).damage, 0);
        assert_eq!(
            game.object_view(nearby).zone,
            if enabled {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
    }
}

#[test]
fn macabre_mockery_boosts_and_sacrifices_only_the_exact_opposing_graveyard_creature() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let opposing = put(&mut game, Q, "Bear Cub", Zone::Graveyard);
    let spell = put(&mut game, P, "Macabre Mockery", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    target(&mut game, Target::Card(opposing));
    pay_open(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(opposing).controller, P);
    assert_eq!(game.object_view(opposing).owner, Q);
    assert_eq!(game.stats(opposing).power, 4);
    assert!(game.keywords(opposing).contains(Keywords::HASTE));

    let mut reincarnated = game.clone();
    reincarnated.move_object(opposing, Zone::Exile);
    reincarnated.move_object(opposing, Zone::Battlefield);
    for branch in [&mut game, &mut reincarnated] {
        branch.begin_step(Step::End);
        branch.prepare_triggers();
        settle(branch);
    }
    assert_eq!(game.object_view(opposing).zone, Zone::Graveyard);
    assert_eq!(reincarnated.object_view(opposing).zone, Zone::Battlefield);
    assert_eq!(reincarnated.stats(opposing).power, 2);
    assert!(!reincarnated.keywords(opposing).contains(Keywords::HASTE));
}

#[test]
fn priest_of_forgotten_gods_sacrifices_other_creatures_and_uses_the_stack_with_no_targets() {
    for target_opponent in [false, true] {
        let mut game = scenario(P);
        let priest = put(&mut game, P, "Priest of Forgotten Gods", Zone::Battlefield);
        let first = put(&mut game, P, "Bear Cub", Zone::Battlefield);
        let second = put(&mut game, P, "Hill Giant", Zone::Battlefield);
        let enemy = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
        game.state.players[0].mana = [0; 6];
        act(&mut game, activate(priest, 0));
        if target_opponent {
            target(&mut game, Target::Player(Q));
        }
        optional_target_done(&mut game);
        let source = game.object_ref(priest);
        let first_ref = game.object_ref(first);
        let second_ref = game.object_ref(second);
        reject(&mut game, Action::ChooseAdditionalCost { object: source });
        act(
            &mut game,
            Action::ChooseAdditionalCost { object: first_ref },
        );
        reject(
            &mut game,
            Action::ChooseAdditionalCost { object: first_ref },
        );
        act(
            &mut game,
            Action::ChooseAdditionalCost { object: second_ref },
        );
        pay_open(&mut game);
        assert!(game.object_view(priest).tapped);
        for paid in [first, second] {
            assert_eq!(game.object_view(paid).zone, Zone::Graveyard);
        }
        assert_eq!(game.state.players[0].mana, [0; 6]);
        assert_eq!(game.state.stack.len(), 1);
        pass_pair(&mut game);
        let victim = game.object_ref(enemy);
        if game
            .legal_actions()
            .contains(&Action::Sacrifice { object: victim })
        {
            act(&mut game, Action::Sacrifice { object: victim });
        }
        settle(&mut game);
        assert_eq!(game.state.players[0].mana, [0, 0, 2, 0, 0, 0]);
        assert_eq!(game.state.players[0].cards_drawn_this_turn, 1);
        assert_eq!(
            game.state.players[1].life,
            if target_opponent { 18 } else { 20 }
        );
        assert_eq!(
            game.object_view(enemy).zone,
            if target_opponent {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
    }
}

#[test]
fn skarrgan_hellkite_needs_a_counter_and_divides_damage_between_its_targets() {
    for counter in [false, true] {
        let mut game = scenario(P);
        let hellkite = put(&mut game, P, "Skarrgan Hellkite", Zone::Hand);
        let victim = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
        cast(&mut game, hellkite, None);
        pass_pair(&mut game);
        act(&mut game, Action::ChooseEntryRiot { counter });
        assert!(game.keywords(hellkite).contains(Keywords::FLYING));
        assert_eq!(game.keywords(hellkite).contains(Keywords::HASTE), !counter);
        assert_eq!(
            game.counter_count(hellkite, CounterKind::PlusOne),
            u64::from(counter)
        );
        if !counter {
            reject(&mut game, activate(hellkite, 0));
            continue;
        }
        act(&mut game, activate(hellkite, 0));
        target(&mut game, Target::Card(victim));
        target(&mut game, Target::Player(Q));
        while game
            .legal_actions()
            .contains(&Action::AllocateTargetAmount { amount: 1 })
        {
            act(&mut game, Action::AllocateTargetAmount { amount: 1 });
        }
        pay_open(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(victim).damage, 1);
        assert_eq!(game.state.players[1].life, 19);
    }
}

#[test]
fn rna_act_of_treason_and_rubblebelt_recluse_use_the_canonical_combat_rules() {
    let mut game = scenario(P);
    let act_of_treason = put(&mut game, P, "Act of Treason", Zone::Hand);
    let recluse = put(&mut game, Q, "Rubblebelt Recluse", Zone::Battlefield);
    assert_eq!(
        game.object_view(act_of_treason).card,
        Card::from_catalogue_id(10650)
    );
    assert_eq!(
        game.object_view(recluse).card,
        Card::from_catalogue_id(10838)
    );
    game.state.objects[recluse as usize].tapped = true;

    cast(&mut game, act_of_treason, Some(Target::Card(recluse)));
    settle(&mut game);
    assert_eq!(game.object_view(recluse).controller, P);
    assert!(!game.object_view(recluse).tapped);
    assert!(game.keywords(recluse).contains(Keywords::HASTE));
    assert_eq!(
        game.stats(recluse),
        Stats {
            power: 6,
            toughness: 5
        }
    );

    let mut next = game.clone();
    next.finish_cleanup();
    assert_eq!(next.object_view(recluse).controller, Q);
    assert!(!next.keywords(recluse).contains(Keywords::HASTE));

    begin_attackers(&mut game);
    reject(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Attack { card: recluse });
    act(&mut game, Action::FinishAttackers);
}

#[test]
fn rna_burn_bright_and_bladebrand_use_the_canonical_temporary_creature_effects() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let other_own = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let burn = put(&mut game, P, "Burn Bright", Zone::Hand);
    let blade = put(&mut game, P, "Bladebrand", Zone::Hand);
    assert_eq!(game.object_view(burn).card, Card::from_catalogue_id(9723));
    assert_eq!(game.object_view(blade).card, Card::from_catalogue_id(8224));

    cast(&mut game, burn, None);
    settle(&mut game);
    assert_eq!(
        game.stats(own),
        Stats {
            power: 4,
            toughness: 2
        }
    );
    assert_eq!(
        game.stats(other_own),
        Stats {
            power: 5,
            toughness: 3
        }
    );
    assert_eq!(game.stats(enemy).power, 2);

    cast(&mut game, blade, Some(Target::Card(enemy)));
    settle(&mut game);
    assert!(game.keywords(enemy).contains(Keywords::DEATHTOUCH));
    assert!(!game.keywords(own).contains(Keywords::DEATHTOUCH));
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 1);

    game.finish_cleanup();
    assert_eq!(game.stats(own).power, 2);
    assert!(!game.keywords(enemy).contains(Keywords::DEATHTOUCH));
}

#[test]
fn rna_rakdos_basics_guildgate_and_blood_crypt_use_canonical_entry_and_mana() {
    const BLACK: Mana = [0, 0, 1, 0, 0, 0];
    const RED: Mana = [0, 0, 0, 1, 0, 0];
    for (name, catalogue, production) in [("Swamp", 2, BLACK), ("Mountain", 3, RED)] {
        let mut game = scenario(P);
        game.state.players[0].mana = [0; 6];
        let basic = put(&mut game, P, name, Zone::Hand);
        assert_eq!(
            game.object_view(basic).card,
            Card::from_catalogue_id(catalogue)
        );
        act(&mut game, Action::PlayLand { card: basic });
        assert!(!game.object_view(basic).tapped);
        act(&mut game, Action::TapMana { card: basic });
        assert_eq!(game.state.players[0].mana, production);
    }

    let mut gate_game = scenario(P);
    gate_game.state.players[0].mana = [0; 6];
    let gate = put(&mut gate_game, P, "Rakdos Guildgate", Zone::Hand);
    assert_eq!(
        gate_game.object_view(gate).card,
        Card::from_catalogue_id(3350)
    );
    act(&mut gate_game, Action::PlayLand { card: gate });
    assert!(gate_game.has_subtype(gate, "Gate"));
    assert!(gate_game.object_view(gate).tapped);
    gate_game.state.objects[gate as usize].tapped = false;
    for production in [BLACK, RED] {
        let mut branch = gate_game.clone();
        choose(
            &mut branch,
            |action| matches!(action, Action::ActivateMana { card, production: output, .. } if *card == gate && *output == production),
        );
        assert_eq!(branch.state.players[0].mana, production);
    }

    let mut crypt_game = scenario(P);
    crypt_game.state.players[0].mana = [0; 6];
    let crypt = put(&mut crypt_game, P, "Blood Crypt", Zone::Hand);
    assert_eq!(
        crypt_game.object_view(crypt).card,
        Card::from_catalogue_id(452)
    );
    act(&mut crypt_game, Action::PlayLand { card: crypt });
    let mut declined = crypt_game.clone();
    act(&mut declined, Action::ChooseEntryLife { pay: false });
    assert!(declined.object_view(crypt).tapped);
    assert_eq!(declined.state.players[0].life, 20);

    act(&mut crypt_game, Action::ChooseEntryLife { pay: true });
    assert!(!crypt_game.object_view(crypt).tapped);
    assert_eq!(crypt_game.state.players[0].life, 18);
    for subtype in ["Swamp", "Mountain"] {
        assert!(crypt_game.has_subtype(crypt, subtype));
    }
    let mut black = crypt_game.clone();
    act(&mut black, Action::TapMana { card: crypt });
    assert_eq!(black.state.players[0].mana, BLACK);
    let grantor = crypt_game.object_ref(crypt);
    act(
        &mut crypt_game,
        Action::TapGrantedMana {
            card: crypt,
            grantor,
            production: RED,
        },
    );
    assert_eq!(crypt_game.state.players[0].mana, RED);
}
