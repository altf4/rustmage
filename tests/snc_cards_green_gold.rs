use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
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
    if game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        pay(game);
    }
}

fn token_ids(game: &Game, player: Player, name: &str) -> Vec<CardId> {
    game.state
        .objects
        .iter()
        .enumerate()
        .filter_map(|(id, object)| {
            if object.zone != Zone::Battlefield || object.controller != player {
                return None;
            }
            object
                .card
                .token_info()
                .filter(|token| token.subtypes == name)
                .map(|_| id as CardId)
        })
        .collect()
}

fn attacking(game: &mut Game, attacker: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
}

#[test]
fn gala_greeters_consumes_each_mode_at_trigger_announcement() {
    let owner = Player::P0;
    let mut game = scenario(owner);
    let greeters = put(&mut game, owner, "Gala Greeters", Zone::Battlefield);
    for mode in 0..3 {
        let entrant = put(&mut game, owner, "Grizzly Bears", Zone::Hand);
        cast(&mut game, entrant, None);
        pass_pair(&mut game);
        if mode > 0 {
            reject(&mut game, Action::ChooseMode { mode: 0 });
        }
        act(&mut game, Action::ChooseMode { mode });
        settle(&mut game);
    }
    assert_eq!(game.counter_count(greeters, CounterKind::PlusOne), 1);
    let [treasure] = token_ids(&game, owner, "Treasure")[..] else {
        panic!("one Treasure expected");
    };
    assert!(game.object_view(treasure).tapped);
    assert_eq!(game.state.players[owner.index()].life, 22);
    let fourth = put(&mut game, owner, "Grizzly Bears", Zone::Hand);
    cast(&mut game, fourth, None);
    settle(&mut game);
    assert_eq!(game.state.players[owner.index()].life, 22);
}

#[test]
fn jewel_thief_and_glittermonger_make_untapped_treasures_by_different_routes() {
    let owner = Player::P0;
    let mut game = scenario(owner);
    let thief = put(&mut game, owner, "Jewel Thief", Zone::Hand);
    let monger = put(&mut game, owner, "Glittermonger", Zone::Battlefield);
    cast(&mut game, thief, None);
    settle(&mut game);
    assert!(
        game.keywords(thief)
            .contains(Keywords::VIGILANCE.union(Keywords::TRAMPLE))
    );
    activate(&mut game, monger, 0);
    assert!(game.object_view(monger).tapped);
    settle(&mut game);
    let tokens = token_ids(&game, owner, "Treasure");
    assert_eq!(tokens.len(), 2);
    assert!(tokens.iter().all(|id| !game.object_view(*id).tapped));
}

#[test]
fn high_rise_sawjack_blocks_a_flyer_and_gains_only_power() {
    let attacker = Player::P0;
    let mut game = scenario(attacker);
    let flyer = put(
        &mut game,
        attacker,
        "Giada, Font of Hope",
        Zone::Battlefield,
    );
    let sawjack = put(
        &mut game,
        attacker.other(),
        "High-Rise Sawjack",
        Zone::Battlefield,
    );
    attacking(&mut game, flyer);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::Block {
            blocker: sawjack,
            attacker: flyer,
        },
    );
    act(&mut game, Action::FinishBlockers);
    settle(&mut game);
    assert_eq!(stats(&game, sawjack), (4, 3));
    assert!(game.keywords(sawjack).contains(Keywords::REACH));
}

#[test]
fn luxurious_libation_reads_x_and_creates_a_citizen_only_if_it_resolves() {
    let owner = Player::P0;
    let mut game = scenario(owner);
    let creature = put(&mut game, owner, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, owner, "Luxurious Libation", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    if game.legal_actions().contains(&Action::ChooseX { value: 3 }) {
        act(&mut game, Action::ChooseX { value: 3 });
        target(&mut game, creature);
    } else {
        target(&mut game, creature);
        act(&mut game, Action::ChooseX { value: 3 });
    }
    pay(&mut game);
    let mut fail = game.clone();
    fail.move_object(creature, Zone::Exile);
    settle(&mut fail);
    assert!(token_ids(&fail, owner, "Citizen").is_empty());
    settle(&mut game);
    assert_eq!(stats(&game, creature), (5, 5));
    assert_eq!(token_ids(&game, owner, "Citizen").len(), 1);
}

#[test]
fn most_wanted_pays_its_aura_controller_when_an_opponents_creature_dies() {
    let owner = Player::P0;
    let mut game = scenario(owner);
    let victim = put(&mut game, owner.other(), "Grizzly Bears", Zone::Battlefield);
    let wanted = put(&mut game, owner, "Most Wanted", Zone::Hand);
    game.state.active = owner.other();
    cast(&mut game, wanted, Some(Target::Card(victim)));
    settle(&mut game);
    assert_eq!(stats(&game, victim), (4, 3));
    act(&mut game, Action::Pass);
    let kill = put(&mut game, owner, "Murder", Zone::Hand);
    cast(&mut game, kill, Some(Target::Card(victim)));
    settle(&mut game);
    assert_eq!(game.object_view(wanted).zone, Zone::Graveyard);
    assert_eq!(token_ids(&game, owner, "Treasure").len(), 2);
    assert!(token_ids(&game, owner.other(), "Treasure").is_empty());
}

#[test]
fn prizefight_pairs_controllers_and_makes_treasure_after_one_target_leaves() {
    let owner = Player::P0;
    let mut game = scenario(owner);
    let friend = put(&mut game, owner, "Hill Giant", Zone::Battlefield);
    let rival = put(&mut game, owner.other(), "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, owner, "Prizefight", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(rival),
        },
    );
    target(&mut game, friend);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(friend),
        },
    );
    target(&mut game, rival);
    pay(&mut game);
    let mut partial = game.clone();
    partial.move_object(rival, Zone::Exile);
    settle(&mut partial);
    assert_eq!(partial.object_view(friend).damage, 0);
    assert_eq!(token_ids(&partial, owner, "Treasure").len(), 1);
    settle(&mut game);
    assert_eq!(game.object_view(friend).damage, 2);
    assert_eq!(game.object_view(rival).zone, Zone::Graveyard);
    assert_eq!(token_ids(&game, owner, "Treasure").len(), 1);
}

#[test]
fn pummeler_loses_trample_when_its_shield_is_spent_and_voice_changes_base_stats() {
    let owner = Player::P0;
    let mut game = scenario(owner);
    let pummeler = put(&mut game, owner, "Rhox Pummeler", Zone::Hand);
    let voice = put(&mut game, owner, "Voice of the Vermin", Zone::Hand);
    for card in [pummeler, voice] {
        cast(&mut game, card, None);
        settle(&mut game);
        assert_eq!(game.counter_count(card, CounterKind::Shield), 1);
    }
    assert!(game.keywords(pummeler).contains(Keywords::TRAMPLE));
    let removal = put(&mut game, owner, "Murder", Zone::Hand);
    cast(&mut game, removal, Some(Target::Card(pummeler)));
    settle(&mut game);
    assert_eq!(game.counter_count(pummeler, CounterKind::Shield), 0);
    assert_eq!(game.object_view(pummeler).zone, Zone::Battlefield);
    assert!(!game.keywords(pummeler).contains(Keywords::TRAMPLE));
    game.state.objects[voice as usize].summoning_sick = false;
    game.add_counter(pummeler, CounterKind::PlusOne, 1);
    attacking(&mut game, voice);
    target(&mut game, pummeler);
    settle(&mut game);
    assert_eq!(stats(&game, pummeler), (5, 5));
}

#[test]
fn riveteers_decoy_must_be_blocked_and_the_blitz_route_draws_at_end_step() {
    let owner = Player::P0;
    let mut game = scenario(owner);
    let decoy = put(&mut game, owner, "Riveteers Decoy", Zone::Hand);
    let blocker = put(&mut game, owner.other(), "Aegis Turtle", Zone::Battlefield);
    let object = game.object_ref(decoy);
    act(&mut game, Action::AnnounceBlitz { object });
    pay(&mut game);
    settle(&mut game);
    assert!(game.keywords(decoy).contains(Keywords::HASTE));
    attacking(&mut game, decoy);
    pass_pair(&mut game);
    reject(&mut game, Action::FinishBlockers);
    act(
        &mut game,
        Action::Block {
            blocker,
            attacker: decoy,
        },
    );
    act(&mut game, Action::FinishBlockers);
    for _ in 0..24 {
        if game.object_view(decoy).zone == Zone::Graveyard
            && game.state.players[owner.index()].cards_drawn_this_turn == 1
        {
            return;
        }
        choose(&mut game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("the end-step sacrifice should draw a card");
}

#[test]
fn social_climber_and_venom_connoisseur_only_see_your_other_entrants() {
    let owner = Player::P0;
    let mut game = scenario(owner);
    let climber = put(&mut game, owner, "Social Climber", Zone::Battlefield);
    let venom = put(&mut game, owner, "Venom Connoisseur", Zone::Battlefield);
    let other = put(&mut game, owner.other(), "Aegis Turtle", Zone::Battlefield);
    for number in 1..=2 {
        let entrant = put(&mut game, owner, "Grizzly Bears", Zone::Hand);
        cast(&mut game, entrant, None);
        for _ in 0..12 {
            if game.state.stack.is_empty() && game.state.pending == Pending::Priority {
                break;
            }
            choose(&mut game, |a| {
                matches!(a, Action::Pass | Action::PutTrigger { .. })
            });
        }
        assert_eq!(game.state.players[owner.index()].life, 20 + number);
        assert!(game.keywords(venom).contains(Keywords::DEATHTOUCH));
        assert_eq!(
            game.keywords(climber).contains(Keywords::DEATHTOUCH),
            number == 2
        );
        assert!(!game.keywords(other).contains(Keywords::DEATHTOUCH));
    }
}

#[test]
fn take_to_the_streets_stacks_bonuses_only_for_friendly_citizens() {
    let owner = Player::P0;
    let mut game = scenario(owner);
    let citizen = put(&mut game, owner, "Civil Servant", Zone::Battlefield);
    let bear = put(&mut game, owner, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, owner.other(), "Civil Servant", Zone::Battlefield);
    let spell = put(&mut game, owner, "Take to the Streets", Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(stats(&game, citizen), (5, 6));
    assert!(game.keywords(citizen).contains(Keywords::VIGILANCE));
    assert_eq!(stats(&game, bear), (4, 4));
    assert!(!game.keywords(bear).contains(Keywords::VIGILANCE));
    assert_eq!(stats(&game, enemy), (2, 3));
}

#[test]
fn titan_can_shield_the_rhino_created_by_its_other_mode() {
    let owner = Player::P0;
    let mut game = scenario(owner);
    let titan = put(&mut game, owner, "Titan of Industry", Zone::Hand);
    cast(&mut game, titan, None);
    pass_pair(&mut game);
    reject(&mut game, Action::ChooseMode { mode: 0 });
    act(&mut game, Action::ChooseMode { mode: 5 });
    pass_pair(&mut game);
    let [rhino] = token_ids(&game, owner, "Rhino Warrior")[..] else {
        panic!("Titan's third mode creates the Rhino before the shield choice");
    };
    let object = game.object_ref(rhino);
    act(&mut game, Action::ChooseEffectObject { object });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert_eq!(game.counter_count(rhino, CounterKind::Shield), 1);
    assert!(
        game.keywords(titan)
            .contains(Keywords::REACH.union(Keywords::TRAMPLE))
    );
}

#[test]
fn topiary_stomper_fetches_a_tapped_basic_and_attacks_at_exactly_seven_lands() {
    let owner = Player::P0;
    let mut game = scenario(owner);
    for _ in 0..5 {
        put(&mut game, owner, "Forest", Zone::Battlefield);
    }
    let basic = put(&mut game, owner, "Island", Zone::Library);
    let nonbasic = put(&mut game, owner, "Jetmir's Garden", Zone::Library);
    let stomper = put(&mut game, owner, "Topiary Stomper", Zone::Hand);
    cast(&mut game, stomper, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    reject(&mut game, Action::ChooseSearch { card: nonbasic });
    act(&mut game, Action::ChooseSearch { card: basic });
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(basic).zone, Zone::Battlefield);
    assert!(game.object_view(basic).tapped);
    game.state.objects[stomper as usize].summoning_sick = false;
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    reject(&mut game, Action::Attack { card: stomper });
    put(&mut game, owner, "Forest", Zone::Battlefield);
    act(&mut game, Action::Attack { card: stomper });
    act(&mut game, Action::FinishAttackers);
    assert!(!game.object_view(stomper).tapped);
}

#[test]
fn vivien_has_three_loyalty_payments_and_searches_from_the_sacrificed_card() {
    let owner = Player::P0;
    let mut game = scenario(owner);
    let vivien = put(&mut game, owner, "Vivien on the Hunt", Zone::Hand);
    let donor = put(&mut game, owner, "Civil Servant", Zone::Battlefield);
    let found = put(&mut game, owner, "Witty Roastmaster", Zone::Library);
    let land = put(&mut game, owner, "Forest", Zone::Library);
    cast(&mut game, vivien, None);
    settle(&mut game);
    assert_eq!(game.counter_count(vivien, CounterKind::Loyalty), 4);
    let mut search = game.clone();
    activate(&mut search, vivien, 0);
    pass_pair(&mut search);
    let object = search.object_ref(donor);
    act(&mut search, Action::Sacrifice { object });
    reject(&mut search, Action::ChooseSearch { card: land });
    act(&mut search, Action::ChooseSearch { card: found });
    act(&mut search, Action::FinishSearch);
    assert_eq!(search.object_view(found).zone, Zone::Battlefield);
    assert_eq!(search.counter_count(vivien, CounterKind::Loyalty), 6);
    reject(
        &mut search,
        Action::AnnounceActivate {
            card: vivien,
            ability: 2,
            counter_payment: Counters::default(),
        },
    );

    let mut mill = game.clone();
    activate(&mut mill, vivien, 1);
    pass_pair(&mut mill);
    let object = mill.object_ref(land);
    reject(&mut mill, Action::SelectMilled { object });
    let object = mill.object_ref(found);
    act(&mut mill, Action::SelectMilled { object });
    act(&mut mill, Action::FinishMilledSelection);
    assert_eq!(mill.object_view(found).zone, Zone::Hand);
    assert_eq!(mill.object_view(land).zone, Zone::Graveyard);
    assert_eq!(mill.counter_count(vivien, CounterKind::Loyalty), 5);

    activate(&mut game, vivien, 2);
    settle(&mut game);
    assert_eq!(token_ids(&game, owner, "Rhino Warrior").len(), 1);
    assert_eq!(game.counter_count(vivien, CounterKind::Loyalty), 3);
}

#[test]
fn warm_welcome_privately_looks_and_always_creates_a_citizen() {
    let owner = Player::P0;
    let mut game = scenario(owner);
    let creature = put(&mut game, owner, "Jewel Thief", Zone::Library);
    let land = put(&mut game, owner, "Forest", Zone::Library);
    let welcome = put(&mut game, owner, "Warm Welcome", Zone::Hand);
    cast(&mut game, welcome, None);
    pass_pair(&mut game);
    assert!(game.observe(owner).library_selection.is_some());
    assert!(game.observe(owner.other()).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: land });
    let mut declined = game.clone();
    act(&mut declined, Action::FinishLibrarySelection);
    settle(&mut declined);
    assert_eq!(declined.object_view(creature).zone, Zone::Library);
    assert_eq!(token_ids(&declined, owner, "Citizen").len(), 1);
    act(&mut game, Action::SelectLibrary { card: creature });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Hand);
    assert_eq!(token_ids(&game, owner, "Citizen").len(), 1);
}

#[test]
fn workshop_warchief_makes_a_rhino_on_both_routes_and_only_blitz_draws() {
    let owner = Player::P0;
    let mut initial = scenario(owner);
    let warchief = put(&mut initial, owner, "Workshop Warchief", Zone::Hand);
    let murder = put(&mut initial, owner, "Murder", Zone::Hand);
    for blitz in [false, true] {
        let mut game = initial.clone();
        if blitz {
            let object = game.object_ref(warchief);
            act(&mut game, Action::AnnounceBlitz { object });
            pay(&mut game);
        } else {
            cast(&mut game, warchief, None);
        }
        settle(&mut game);
        assert!(game.keywords(warchief).contains(Keywords::TRAMPLE));
        assert_eq!(game.keywords(warchief).contains(Keywords::HASTE), blitz);
        assert_eq!(game.state.players[owner.index()].life, 23);
        cast(&mut game, murder, Some(Target::Card(warchief)));
        for _ in 0..16 {
            if game.state.stack.is_empty() && game.state.pending == Pending::Priority {
                break;
            }
            choose(&mut game, |a| {
                matches!(a, Action::Pass | Action::PutTrigger { .. })
            });
        }
        assert_eq!(token_ids(&game, owner, "Rhino Warrior").len(), 1);
        assert_eq!(
            game.state.players[owner.index()].cards_drawn_this_turn,
            u64::from(blitz)
        );
    }
}

#[test]
fn falco_and_girder_goons_combine_a_library_counter_with_printed_blitz() {
    let player = Player::P0;
    let mut game = scenario(player);
    let falco = put(&mut game, player, "Falco Spara, Pactweaver", Zone::Hand);
    let goons = put(&mut game, player, "Girder Goons", Zone::Library);
    cast(&mut game, falco, None);
    settle(&mut game);
    let source = game.object_ref(falco);
    let object = game.object_ref(goons);
    let permission = LibraryTopCastPermission {
        source,
        definition: Card::from_name("Falco Spara, Pactweaver").unwrap(),
        ability: 1,
        copy_origin: None,
    };
    game.state.players[player.index()].mana = [0, 0, 1, 0, 0, 3];
    reject(
        &mut game,
        Action::AnnounceLibraryTop {
            object,
            face: CastFace::Normal,
            method: CastMethod::Normal,
            flash_surcharge: false,
            permission,
        },
    );
    act(
        &mut game,
        Action::AnnounceLibraryTop {
            object,
            face: CastFace::Normal,
            method: CastMethod::Blitz,
            flash_surcharge: false,
            permission,
        },
    );
    act(&mut game, Action::BeginOrderedCosts);
    for wanted in [CastCostClause::OriginCounters(1), CastCostClause::Mana] {
        let clause = game
            .observe(player)
            .cast_costs
            .unwrap()
            .clauses
            .iter()
            .position(|row| !row.paid && row.clause == wanted)
            .unwrap() as u16;
        act(&mut game, Action::ChooseCastCost { clause });
        if wanted == CastCostClause::Mana {
            pay(&mut game);
        } else {
            act(
                &mut game,
                Action::ChooseCreatureCounterCost {
                    object: source,
                    counter: CounterKind::Shield,
                },
            );
        }
    }
    assert_eq!(game.counter_count(falco, CounterKind::Shield), 0);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().method,
        CastMethod::Blitz
    );
    settle(&mut game);
    assert!(game.keywords(goons).contains(Keywords::HASTE));
    assert!(
        game.observe(player)
            .delayed_sacrifices
            .iter()
            .any(|batch| batch.tokens.contains(&game.object_ref(goons)))
    );
}

#[test]
fn evolving_door_can_cast_the_found_card_for_blitz_during_its_resolution() {
    let player = Player::P0;
    let mut game = scenario(player);
    let door = put(&mut game, player, "Evolving Door", Zone::Battlefield);
    let donor = put(&mut game, player, "Chrome Cat", Zone::Battlefield);
    let goons = put(&mut game, player, "Girder Goons", Zone::Library);
    game.state.players[player.index()].mana = [0, 0, 1, 0, 0, 4];
    activate(&mut game, door, 0);
    let object = game.object_ref(donor);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseSearch { card: goons });
    act(&mut game, Action::FinishSearch);
    let object = game.object_ref(goons);
    reject(
        &mut game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    act(&mut game, Action::AnnounceBlitz { object });
    pay(&mut game);
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().method,
        CastMethod::Blitz
    );
    settle(&mut game);
    assert!(game.keywords(goons).contains(Keywords::HASTE));
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}

#[test]
fn meeting_of_the_five_can_fund_ziatoras_envoy_blitz_from_its_exile_cohort() {
    let player = Player::P0;
    let mut game = scenario(player);
    let meeting = put(&mut game, player, "Meeting of the Five", Zone::Hand);
    let envoy = put(&mut game, player, "Ziatora's Envoy", Zone::Library);
    let goons = put(&mut game, player, "Girder Goons", Zone::Library);
    let outside = put(&mut game, player, "Ziatora's Envoy", Zone::Exile);
    game.state.players[player.index()].mana = [1, 1, 1, 1, 1, 3];
    cast(&mut game, meeting, None);
    settle(&mut game);
    assert_eq!(game.object_view(envoy).zone, Zone::Exile);
    assert_eq!(game.object_view(goons).zone, Zone::Exile);
    for card in [goons, outside] {
        let object = game.object_ref(card);
        reject(&mut game, Action::AnnounceBlitz { object });
    }
    let object = game.object_ref(envoy);
    act(&mut game, Action::AnnounceBlitz { object });
    pay(&mut game);
    assert_eq!(
        game.state.players[player.index()].mana.iter().sum::<u32>(),
        5
    );
    settle(&mut game);
    assert!(game.keywords(envoy).contains(Keywords::HASTE));
    assert_eq!(game.object_view(envoy).zone, Zone::Battlefield);
}
