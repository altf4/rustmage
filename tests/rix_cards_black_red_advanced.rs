//! Rivals shared mechanics wired through the printed black and red spells.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn cast_named(game: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let card = put(game, P, name, Zone::Hand);
    cast(game, card, target);
    card
}

fn select_target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn activate(game: &mut Game, id: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card: id,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
}

fn choose_paid_discard(game: &mut Game, card: CardId) {
    // Money, object selection, and any explicit cost clause all retain
    // their existing action boundaries.
    for _ in 0..5 {
        if game.state.pending == Pending::Priority {
            return;
        }
        let exact = game.object_ref(card);
        choose(game, |action| {
            matches!(
                action,
                Action::PayCosts { .. } | Action::ChooseCastCost { .. }
            ) || matches!(action, Action::ChooseAdditionalCost { object } if *object == exact)
        });
    }
    panic!("could not complete the mandatory discard cost");
}

fn choose_exile_offer(game: &mut Game, card: CardId) {
    let exact = game.object_ref(card);
    let allowance = game
        .observe(P)
        .paid_exile_allowances
        .iter()
        .find(|entry| entry.objects.contains(&exact))
        .unwrap()
        .id;
    act(
        game,
        Action::AnnounceExileAllowance {
            object: exact,
            allowance,
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
    pay(game);
}

#[test]
fn blood_sun_draws_and_suppresses_only_land_nonmana_abilities() {
    let mut game = scenario(P);
    let forest = put(&mut game, P, "Forest", Zone::Battlefield);
    let gate = put(&mut game, P, "Gateway Plaza", Zone::Hand);
    let field = put(&mut game, P, "Field of Ruin", Zone::Battlefield);
    put(&mut game, Q, "Field of Ruin", Zone::Battlefield);
    let sun = cast_named(&mut game, "Blood Sun", None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    act(&mut game, Action::PlayLand { card: gate });
    assert!(!game.object_view(gate).tapped);
    assert!(game.state.stack.is_empty());
    act(&mut game, Action::TapMana { card: forest });
    let destroy = Action::AnnounceActivate {
        card: field,
        ability: 1,
        counter_payment: Counters::default(),
    };
    reject(&mut game, destroy.clone());
    game.move_object(sun, Zone::Graveyard);
    assert!(game.legal_actions().contains(&destroy));
}

#[test]
fn surtland_style_costs_distinguish_revealed_pirates_and_vampires() {
    for (name, valid, wrong, subtype, mana, extra) in [
        (
            "Daring Buccaneer",
            "Brazen Freebooter",
            "Vampire Champion",
            "Pirate",
            [0, 0, 0, 1, 0, 0],
            2,
        ),
        (
            "Sadistic Skymarcher",
            "Vampire Champion",
            "Brazen Freebooter",
            "Vampire",
            [0, 0, 1, 0, 0, 2],
            1,
        ),
    ] {
        let mut game = scenario(P);
        let spell = put(&mut game, P, name, Zone::Hand);
        let outsider = put(&mut game, P, wrong, Zone::Hand);
        game.state.players[P.index()].mana = mana;
        reject(&mut game, Action::AnnounceCast { card: spell });
        let mut paid = game.clone();
        let mut extra_mana = mana;
        extra_mana[5] += extra;
        paid.state.players[P.index()].mana = extra_mana;
        act(&mut paid, Action::AnnounceCast { card: spell });
        act(&mut paid, Action::ChooseCastBehold { pay: false });
        act(
            &mut paid,
            Action::PayCosts {
                payment: extra_mana,
            },
        );
        settle(&mut paid);
        assert!(paid.observe(Q).known_hand.is_empty());
        assert_eq!(paid.object_view(spell).zone, Zone::Battlefield);

        let native = put(&mut game, P, valid, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseCastBehold { pay: true });
        pay(&mut game);
        let clause = game
            .state
            .announcing
            .as_ref()
            .unwrap()
            .cast_costs
            .as_ref()
            .unwrap()
            .clauses
            .iter()
            .position(|row| row.clause == CastCostClause::RevealHandSubtype(subtype))
            .unwrap();
        act(
            &mut game,
            Action::ChooseCastCost {
                clause: clause as u16,
            },
        );
        let outside = game.object_ref(outsider);
        reject(&mut game, Action::ChooseBeholdCost { object: outside });
        let reveal = game.object_ref(native);
        act(&mut game, Action::ChooseBeholdCost { object: reveal });
        settle(&mut game);
        assert_eq!(game.observe(Q).known_hand, [reveal]);
        assert_eq!(stats(&game, spell), (2, 2));
        if subtype == "Vampire" {
            assert!(
                game.keywords(spell)
                    .contains(Keywords::FLYING.union(Keywords::LIFELINK))
            );
        }
    }
}

#[test]
fn dead_mans_chest_exiles_from_the_creatures_owner_and_keeps_the_link() {
    let mut game = scenario(P);
    let victim = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let library_land = put(&mut game, Q, "Forest", Zone::Library);
    let library_spell = put(&mut game, Q, "Divination", Zone::Library);
    let caster_top = *game.state.players[P.index()].library.last().unwrap();
    let chest = cast_named(&mut game, "Dead Man's Chest", Some(Target::Card(victim)));
    settle(&mut game);
    cast_named(&mut game, "Impale", Some(Target::Card(victim)));
    settle(&mut game);
    assert_eq!(game.object_view(chest).zone, Zone::Graveyard);
    assert_eq!(game.object_view(library_land).zone, Zone::Exile);
    assert_eq!(game.object_view(library_spell).zone, Zone::Exile);
    assert_eq!(game.object_view(caster_top).zone, Zone::Library);
    assert!(game.observe(P).exile_permissions.iter().any(|permission| {
        permission.player == P
            && permission.object == game.object_ref(library_spell)
            && permission.expiry == ExilePlayExpiry::WhileExiled
            && permission.cast_only
            && permission.spend_any_mana
    }));
    reject(&mut game, Action::PlayLand { card: library_land });
    game.state.players[P.index()].mana = [0, 0, 0, 3, 0, 0];
    act(
        &mut game,
        Action::AnnounceExile {
            card: library_spell,
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(library_spell).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
}

#[test]
fn dire_fleet_daredevil_casts_off_color_and_exiles_the_used_spell() {
    let mut game = scenario(P);
    let owned = put(&mut game, P, "Divination", Zone::Graveyard);
    let borrowed = put(&mut game, Q, "Divination", Zone::Graveyard);
    let rogue = cast_named(&mut game, "Dire Fleet Daredevil", None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(owned),
        },
    );
    select_target(&mut game, Target::Card(borrowed));
    settle(&mut game);
    assert!(game.keywords(rogue).contains(Keywords::FIRST_STRIKE));
    let exiled = game.object_ref(borrowed);
    game.state.players[P.index()].mana = [0, 0, 0, 3, 0, 0];
    choose_exile_offer(&mut game, borrowed);
    assert!(
        game.state
            .stack
            .last()
            .unwrap()
            .cast
            .unwrap()
            .exile_on_graveyard
    );
    settle(&mut game);
    assert_eq!(game.object_view(borrowed).zone, Zone::Exile);
    assert_ne!(game.object_ref(borrowed), exiled);
    assert!(game.observe(P).paid_exile_allowances.is_empty());
}

#[test]
fn forerunner_of_the_coalition_tutors_then_drains_for_another_pirate() {
    let mut game = scenario(P);
    let chosen = put(&mut game, P, "Brazen Freebooter", Zone::Library);
    put(&mut game, P, "Forest", Zone::Library);
    cast_named(&mut game, "Forerunner of the Coalition", None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    act(&mut game, Action::ChooseSearch { card: chosen });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].library.last(), Some(&chosen));
    assert_eq!(game.state.players[Q.index()].life, 20);
    cast_named(&mut game, "Brazen Freebooter", None);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    // The creature and its two triggered abilities may place the ordering choice
    // after it resolves.
    pass_pair(&mut game);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 19);
}

#[test]
fn form_of_the_dinosaur_sets_life_then_captures_the_recipients_power() {
    let mut game = scenario(P);
    game.state.players[P.index()].life = 9;
    let own = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    cast_named(&mut game, "Form of the Dinosaur", None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 15);
    assert_eq!(game.state.players[P.index()].life_gained_this_turn, 6);
    game.begin_step(Step::Upkeep);
    game.give_priority();
    game.prepare_triggers();
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    select_target(&mut game, Target::Card(enemy));
    game.state.objects[enemy as usize].growth.power += 1;
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].life, 11);
}

#[test]
fn golden_demise_freezes_its_blessed_or_global_creature_cohort() {
    for blessed in [false, true] {
        let mut game = scenario(P);
        let own = put(&mut game, P, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        if blessed {
            for _ in 0..9 {
                put(&mut game, P, "Forest", Zone::Battlefield);
            }
        }
        cast_named(&mut game, "Golden Demise", None);
        settle(&mut game);
        assert_eq!(game.observe(Q).players[P.index()].citys_blessing, blessed);
        assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
        assert_eq!(
            game.object_view(own).zone,
            if blessed {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        let late = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
        assert_eq!(stats(&game, late), (2, 2));
    }
}

#[test]
fn masterminds_acquisition_can_choose_a_private_card_or_a_reserve_card() {
    let mut game = scenario(P);
    let chosen = put(&mut game, P, "Bear Cub", Zone::Library);
    let spell = put(&mut game, P, "Mastermind's Acquisition", Zone::Hand);
    let wish = Card::Island;
    let reserve = Game::new_with_outside(
        Config {
            decks: [vec![Card::Forest; 7], vec![Card::Forest; 7]],
            seed: 21,
            starting_player: P,
            deck_rules: DeckRules::Freeform,
        },
        OutsideGameConfig {
            mode: OutsideGameMode::CasualCollection,
            pools: [vec![wish], vec![]],
        },
    )
    .unwrap();
    game.state.outside_game = reserve.state.outside_game;
    let mut outside = game.clone();
    for (branch, mode) in [(&mut game, 0), (&mut outside, 1)] {
        act(branch, Action::AnnounceCast { card: spell });
        act(branch, Action::ChooseMode { mode });
        pay(branch);
        pass_pair(branch);
    }
    act(&mut game, Action::ChooseSearch { card: chosen });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.object_view(chosen).zone, Zone::Hand);
    assert!(game.observe(Q).known_hand.is_empty());

    act(&mut outside, Action::ChooseOutsideCard { index: 0 });
    settle(&mut outside);
    assert_eq!(outside.hand_count(P), 1);
    assert!(
        outside
            .state
            .objects
            .iter()
            .any(|object| object.card == wish && object.zone == Zone::Hand)
    );
}

#[test]
fn mausoleum_harpy_triggers_only_for_other_own_deaths_with_the_blessing() {
    let mut game = scenario(P);
    let first = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let harpy = cast_named(&mut game, "Mausoleum Harpy", None);
    settle(&mut game);
    game.move_object(first, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(stats(&game, harpy), (3, 3));
    for _ in 0..8 {
        put(&mut game, P, "Forest", Zone::Battlefield);
    }
    let tenth = put(&mut game, P, "Forest", Zone::Hand);
    act(&mut game, Action::PlayLand { card: tenth });
    let enemy = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let friendly = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    game.move_object(enemy, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(stats(&game, harpy), (3, 3));
    game.move_object(friendly, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(stats(&game, harpy), (4, 4));
}

#[test]
fn oathsworn_vampire_recasts_tapped_after_gross_life_gain() {
    let mut game = scenario(P);
    let vampire = put(&mut game, P, "Oathsworn Vampire", Zone::Graveyard);
    let action = Action::AnnounceCast { card: vampire };
    reject(&mut game, action.clone());
    let host = put(&mut game, Q, "Canal Monitor", Zone::Battlefield);
    cast_named(&mut game, "Moment of Craving", Some(Target::Card(host)));
    settle(&mut game);
    cast_named(&mut game, "Dusk Legion Zealot", None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life_gained_this_turn, 2);
    cast(&mut game, vampire, None);
    settle(&mut game);
    assert_eq!(game.object_view(vampire).zone, Zone::Battlefield);
    assert!(game.object_view(vampire).tapped);
}

#[test]
fn pirates_pillage_pays_for_an_exact_discard_and_makes_two_treasures() {
    for name in ["Pirate's Pillage", "Big Score", "Unexpected Windfall"] {
        let mut game = scenario(P);
        let spell = put(&mut game, P, name, Zone::Hand);
        reject(&mut game, Action::AnnounceCast { card: spell });
        let discard = put(&mut game, P, "Forest", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        choose_paid_discard(&mut game, discard);
        assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
        assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 0);
        settle(&mut game);
        assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
        assert_eq!(
            game.state
                .objects
                .iter()
                .filter(|object| {
                    object.card == Card::from_catalogue_id(5302) && object.zone == Zone::Battlefield
                })
                .count(),
            2
        );
    }
}

#[test]
fn tomb_robber_discards_then_explores_into_its_library() {
    let mut game = scenario(P);
    let robber = cast_named(&mut game, "Tomb Robber", None);
    settle(&mut game);
    reject(
        &mut game,
        Action::AnnounceActivate {
            card: robber,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let discarded = put(&mut game, P, "Forest", Zone::Hand);
    let revealed = put(&mut game, P, "Bear Cub", Zone::Library);
    activate(&mut game, robber);
    choose_paid_discard(&mut game, discarded);
    pass_pair(&mut game);
    let object = game.object_ref(revealed);
    act(
        &mut game,
        Action::ChooseExplore {
            object,
            graveyard: true,
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(discarded).zone, Zone::Graveyard);
    assert_eq!(game.object_view(revealed).zone, Zone::Graveyard);
    assert_eq!(stats(&game, robber), (2, 2));
    assert!(game.keywords(robber).contains(Keywords::MENACE));
}

#[test]
fn vonas_hunger_lets_the_opponent_choose_one_or_half_rounded_up() {
    for blessed in [false, true] {
        let mut game = scenario(P);
        if blessed {
            for _ in 0..10 {
                put(&mut game, P, "Forest", Zone::Battlefield);
            }
        }
        let creatures: Vec<_> = (0..5)
            .map(|_| put(&mut game, Q, "Bear Cub", Zone::Battlefield))
            .collect();
        let land = put(&mut game, Q, "Forest", Zone::Battlefield);
        cast_named(&mut game, "Vona's Hunger", None);
        pass_pair(&mut game);
        assert_eq!(game.actor(), Some(Q));
        let land_ref = game.object_ref(land);
        reject(&mut game, Action::Sacrifice { object: land_ref });
        let number = if blessed { 3 } else { 1 };
        for &card in &creatures[..number] {
            let object = game.object_ref(card);
            act(&mut game, Action::Sacrifice { object });
        }
        settle(&mut game);
        assert!(
            creatures[..number]
                .iter()
                .all(|&card| game.object_view(card).zone == Zone::Graveyard)
        );
        assert!(
            creatures[number..]
                .iter()
                .all(|&card| game.object_view(card).zone == Zone::Battlefield)
        );
    }
}

#[test]
fn vonas_hunger_keeps_its_single_sacrifice_when_the_deputy_returns_an_ascender() {
    let mut game = scenario(Q);
    let charger = put(&mut game, P, "Dusk Charger", Zone::Battlefield);
    for _ in 0..8 {
        put(&mut game, P, "Forest", Zone::Battlefield);
    }
    let creatures: Vec<_> = (0..4)
        .map(|_| put(&mut game, Q, "Bear Cub", Zone::Battlefield))
        .collect();
    let deputy = put(&mut game, Q, "Deputy of Detention", Zone::Hand);
    cast(&mut game, deputy, None);
    pass_pair(&mut game);
    select_target(&mut game, Target::Card(charger));
    settle(&mut game);
    assert_eq!(game.object_view(charger).zone, Zone::Exile);

    act(&mut game, Action::Pass);
    cast_named(
        &mut game,
        "Fungal Infection",
        Some(Target::Card(creatures[0])),
    );
    settle(&mut game);
    assert_eq!(game.controlled_token_ids(P).count(), 1);
    assert!(!game.observe(P).players[P.index()].citys_blessing);

    act(&mut game, Action::Pass);
    cast_named(&mut game, "Vona's Hunger", None);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(Q));
    assert!(!game.observe(P).players[P.index()].citys_blessing);
    let object = game.object_ref(deputy);
    act(&mut game, Action::Sacrifice { object });

    assert_eq!(game.object_view(deputy).zone, Zone::Graveyard);
    assert_eq!(game.object_view(charger).zone, Zone::Battlefield);
    assert!(game.observe(P).players[P.index()].citys_blessing);
    assert_eq!(game.state.pending, Pending::Priority);
    assert!(
        creatures
            .iter()
            .all(|&card| game.object_view(card).zone == Zone::Battlefield)
    );
}
