use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn advance_until(game: &mut Game, ready: impl Fn(&Game) -> bool) {
    for _ in 0..64 {
        if ready(game) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("expected action missing at {:?}", game.state.step);
}

fn cast_permanent(game: &mut Game, player: Player, name: &str) -> CardId {
    let card = put(game, player, name, Zone::Hand);
    cast(game, card, None);
    settle(game);
    assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    card
}

fn select_target(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn damage(game: &Game, source: CardId, target: Target, amount: i128, combat: bool) -> DamageEvent {
    DamageEvent {
        source: game.damage_source(source),
        target,
        amount,
        combat,
        preventable: true,
    }
}

fn activation(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

#[test]
fn coppercoat_vanguard_boosts_and_protects_other_humans() {
    let owner = Player::P0;
    let attacker = owner.other();
    let mut game = scenario(owner);
    let human = put(&mut game, owner, "Cathar Commando", Zone::Battlefield);
    let bear = put(&mut game, owner, "Bear Cub", Zone::Battlefield);
    let vanguard = cast_permanent(&mut game, owner, "Coppercoat Vanguard");
    assert_eq!(stats(&game, human), (4, 1));
    assert_eq!(stats(&game, bear), (2, 2));
    assert_eq!(stats(&game, vanguard), (2, 2));

    act(&mut game, Action::Pass);
    let shock = put(&mut game, attacker, "Shock", Zone::Hand);
    let mut self_targeted = game.clone();
    cast(&mut self_targeted, shock, Some(Target::Card(vanguard)));
    assert_eq!(self_targeted.state.stack.len(), 1);
    settle(&mut self_targeted);
    assert_eq!(self_targeted.object_view(vanguard).zone, Zone::Graveyard);
    assert_eq!(stats(&self_targeted, human), (3, 1));

    cast(&mut game, shock, Some(Target::Card(human)));
    assert_eq!(game.state.stack.len(), 2);
    pass_pair(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    settle(&mut declined);
    assert_eq!(declined.object_view(human).zone, Zone::Battlefield);
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 1],
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(human).zone, Zone::Graveyard);
}

#[test]
fn deification_and_spark_rupture_apply_to_current_planeswalkers() {
    let owner = Player::P0;
    let opponent = owner.other();
    let mut game = scenario(owner);
    let ajani = cast_permanent(&mut game, owner, "Ajani, Caller of the Pride");
    let enemy_ajani = put(
        &mut game,
        opponent,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.set_counters(enemy_ajani, Counters::of(CounterKind::Loyalty, 4));
    let blocker = put(&mut game, owner, "Bear Cub", Zone::Battlefield);
    let hawk = put(&mut game, opponent, "Healer's Hawk", Zone::Battlefield);
    let protection = put(&mut game, owner, "Deification", Zone::Hand);
    cast(&mut game, protection, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::PlaneswalkerType(
                PlaneswalkerType::from_name("Ajani").unwrap(),
            ),
        },
    );
    settle(&mut game);
    assert!(game.keywords(ajani).contains(Keywords::HEXPROOF));
    assert!(!game.keywords(enemy_ajani).contains(Keywords::HEXPROOF));

    let damage = damage(&game, hawk, Target::Card(ajani), 5, true);
    game.apply_damage_batch(&[damage]);
    game.state_based_actions();
    assert_eq!(game.counter_count(ajani, CounterKind::Loyalty), 1);
    assert_eq!(game.state.players[opponent.index()].life, 25);
    let mut no_creature = game.clone();
    no_creature.move_object(blocker, Zone::Graveyard);
    no_creature.apply_damage_batch(&[damage]);
    no_creature.state_based_actions();
    assert_eq!(no_creature.object_view(ajani).zone, Zone::Graveyard);

    let top = *game.state.players[owner.index()].library.last().unwrap();
    let spark = cast_permanent(&mut game, owner, "Spark Rupture");
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    let converted = game.object_view(ajani);
    assert_eq!(converted.kinds, 1);
    assert!(!converted.has_subtype("Ajani"));
    assert!(!converted.printed_abilities_available());
    assert!(!game.keywords(ajani).contains(Keywords::HEXPROOF));
    assert_eq!(stats(&game, ajani), (1, 1));
    assert_eq!(stats(&game, enemy_ajani), (4, 4));

    let chandra = cast_permanent(&mut game, owner, "Chandra, Flameshaper");
    let loyalty = game.counter_count(chandra, CounterKind::Loyalty);
    assert!(loyalty > 1);
    let expected = i128::from(loyalty);
    assert_eq!(stats(&game, chandra), (expected, expected));
    game.apply_damage_batch(&[DamageEvent {
        target: Target::Card(chandra),
        amount: 1,
        ..damage
    }]);
    assert_eq!(game.object_view(chandra).damage, 1);
    assert_eq!(game.counter_count(chandra, CounterKind::Loyalty), loyalty);
    game.move_object(spark, Zone::Graveyard);
    assert!(game.object_view(chandra).has_subtype("Chandra"));
    assert!(game.object_view(chandra).printed_abilities_available());
    assert!(game.keywords(ajani).contains(Keywords::HEXPROOF));
}

#[test]
fn harnessed_snubhorn_recovers_an_artifact_or_enchantment_after_combat_damage() {
    let owner = Player::P0;
    let mut game = scenario(owner);
    let artifact = put(&mut game, owner, "Goldvein Pick", Zone::Graveyard);
    let enchantment = put(&mut game, owner, "Doubling Season", Zone::Graveyard);
    let creature = put(&mut game, owner, "Bear Cub", Zone::Graveyard);
    let opposed = put(&mut game, owner.other(), "Goldvein Pick", Zone::Graveyard);
    let snubhorn = cast_permanent(&mut game, owner, "Harnessed Snubhorn");
    game.state.objects[snubhorn as usize].summoning_sick = false;
    let attack = Action::Attack { card: snubhorn };
    advance_until(&mut game, |g| g.legal_actions().contains(&attack));
    act(&mut game, attack);
    act(&mut game, Action::FinishAttackers);
    assert!(!game.object_view(snubhorn).tapped);
    advance_until(&mut game, |g| {
        matches!(g.state.pending, Pending::Targets { .. })
    });

    for wrong in [creature, opposed] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(wrong),
            },
        );
    }
    for card in [artifact, enchantment] {
        let mut branch = game.clone();
        select_target(&mut branch, card);
        settle(&mut branch);
        assert_eq!(branch.object_view(card).zone, Zone::Battlefield);
        assert_eq!(branch.state.players[owner.other().index()].life, 18);
    }
}

#[test]
fn metropolis_reformer_protects_its_controller_and_gains_life_from_lethal_damage() {
    let owner = Player::P0;
    let opponent = owner.other();
    let mut game = scenario(owner);
    let reformer = cast_permanent(&mut game, owner, "Metropolis Reformer");
    let keywords = game.keywords(reformer);
    assert!(keywords.contains(Keywords::FLYING));
    assert!(keywords.contains(Keywords::VIGILANCE));

    act(&mut game, Action::Pass);
    let strike = put(&mut game, opponent, "Lightning Strike", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: strike });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(owner),
        },
    );
    select_target(&mut game, reformer);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(reformer).zone, Zone::Graveyard);
    assert_eq!(game.state.players[owner.index()].life, 23);
}

#[test]
fn tazri_uses_the_creatures_colors_and_returns_only_qualifying_milled_cards() {
    let owner = Player::P0;
    let mut game = scenario(owner);
    let sailor = put(&mut game, owner, "Spectral Sailor", Zone::Battlefield);
    let bear = put(&mut game, owner, "Bear Cub", Zone::Battlefield);
    let tazri = cast_permanent(&mut game, owner, "Tazri, Stalwart Survivor");
    game.state.objects[tazri as usize].summoning_sick = false;
    let grantor = game.object_ref(tazri);
    let blue = [0, 1, 0, 0, 0, 0];
    assert!(!game.legal_actions().contains(&Action::TapGrantedMana {
        card: bear,
        grantor,
        production: [0, 0, 0, 0, 1, 0],
    }));
    assert!(!game.legal_actions().contains(&Action::TapGrantedMana {
        card: sailor,
        grantor,
        production: [1, 0, 0, 0, 0, 0],
    }));
    let old_graveyard = put(&mut game, owner, "Spectral Sailor", Zone::Graveyard);
    let returned = [
        put(&mut game, owner, "Cathar Commando", Zone::Library),
        put(&mut game, owner, "Spectral Sailor", Zone::Library),
    ];
    let milled = [
        put(&mut game, owner, "Forest", Zone::Library),
        put(&mut game, owner, "Bear Cub", Zone::Library),
        put(&mut game, owner, "Llanowar Elves", Zone::Library),
    ];

    game.state.players[owner.index()].mana = [1, 0, 1, 1, 1, 0];
    act(&mut game, activation(tazri));
    act(
        &mut game,
        Action::TapGrantedMana {
            card: sailor,
            grantor,
            production: blue,
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(sailor).tapped);
    assert!(game.object_view(tazri).tapped);
    for card in returned {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
    }
    for card in milled.into_iter().chain([old_graveyard]) {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
}

#[test]
fn filter_out_returns_noncreature_nonland_permanents_on_both_sides() {
    let owner = Player::P0;
    let opponent = owner.other();
    let mut game = scenario(owner);
    let walker = put(
        &mut game,
        opponent,
        "Chandra, Flameshaper",
        Zone::Battlefield,
    );
    game.set_counters(walker, Counters::of(CounterKind::Loyalty, 6));
    let bounced = [
        put(&mut game, owner, "Candy Trail", Zone::Battlefield),
        put(&mut game, opponent, "Candy Trail", Zone::Battlefield),
        put(&mut game, owner, "Doubling Season", Zone::Battlefield),
        walker,
    ];
    let remaining = [
        put(&mut game, owner, "Forest", Zone::Battlefield),
        put(&mut game, opponent, "Bear Cub", Zone::Battlefield),
        put(
            &mut game,
            opponent,
            "Gold-Forged Thopteryx",
            Zone::Battlefield,
        ),
    ];
    let filter = put(&mut game, owner, "Filter Out", Zone::Hand);
    cast(&mut game, filter, None);
    settle(&mut game);
    for card in bounced {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
    }
    for card in remaining {
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    }
}

#[test]
fn tolarian_contempt_marks_opponents_and_the_targets_owner_chooses_its_position() {
    let owner = Player::P0;
    let opponent = owner.other();
    let mut game = scenario(owner);
    let controlled = put(&mut game, owner, "Bear Cub", Zone::Battlefield);
    let stolen = put(&mut game, owner, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let reference = game.object_ref(stolen);
    game.change_controller(reference, opponent);
    cast_permanent(&mut game, owner, "Tolarian Contempt");
    assert_eq!(game.counter_count(controlled, CounterKind::Rejection), 0);
    assert_eq!(game.counter_count(stolen, CounterKind::Rejection), 1);
    assert_eq!(game.counter_count(enemy, CounterKind::Rejection), 1);

    advance_until(&mut game, |g| {
        matches!(g.state.pending, Pending::Targets { .. })
    });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(controlled),
        },
    );
    let mut skip = game.clone();
    act(&mut skip, Action::FinishTargets);
    settle(&mut skip);
    assert_eq!(skip.object_view(stolen).zone, Zone::Battlefield);
    select_target(&mut game, stolen);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(owner));
    for destination in [LibraryDestination::Top, LibraryDestination::Bottom] {
        let mut branch = game.clone();
        act(
            &mut branch,
            Action::ChooseLibraryDestination {
                object: reference,
                destination,
            },
        );
        let library = &branch.state.players[owner.index()].library;
        assert_eq!(
            match destination {
                LibraryDestination::Top => library.last(),
                LibraryDestination::Bottom => library.first(),
                _ => unreachable!(),
            },
            Some(&stolen)
        );
        assert_eq!(branch.object_view(stolen).zone, Zone::Library);
        assert_eq!(branch.object_view(enemy).zone, Zone::Battlefield);
    }
}

#[test]
fn training_grounds_discounts_the_generic_part_with_a_one_mana_floor() {
    let owner = Player::P0;
    let mut game = scenario(owner);
    let sailor = put(&mut game, owner, "Spectral Sailor", Zone::Battlefield);
    let mascot = put(&mut game, owner, "Three Tree Mascot", Zone::Battlefield);
    let trail = put(&mut game, owner, "Candy Trail", Zone::Battlefield);
    let before = game.state.players[owner.index()].cards_drawn_this_turn;
    cast_permanent(&mut game, owner, "Training Grounds");

    game.state.players[owner.index()].mana = [0, 1, 0, 0, 0, 0];
    assert!(!game.legal_actions().contains(&activation(sailor)));
    assert!(!game.legal_actions().contains(&activation(trail)));
    game.state.players[owner.index()].mana = [0, 1, 0, 0, 0, 1];
    act(&mut game, activation(sailor));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[owner.index()].mana, [0; 6]);
    assert_eq!(
        game.state.players[owner.index()].cards_drawn_this_turn,
        before + 1
    );
    assert!(!game.legal_actions().iter().any(
        |action| matches!(action, Action::ActivateMana { card, .. } | Action::AnnounceMana { card, .. } if *card == mascot)
    ));
}

#[test]
fn vesuvan_drifter_privately_looks_then_optionally_reveals_and_copies() {
    let owner = Player::P0;
    let mut game = scenario(owner);
    let top = put(&mut game, owner, "Sanguine Syphoner", Zone::Library);
    let drifter = cast_permanent(&mut game, owner, "Vesuvan Drifter");
    let visible = |game: &Game, viewer| {
        game.observe(viewer).known_library_top[owner.index()]
            .as_ref()
            .map(|card| card.object)
    };
    assert!(game.keywords(drifter).contains(Keywords::FLYING));
    assert_eq!(visible(&game, owner), Some(game.object_ref(top)));
    assert_eq!(visible(&game, owner.other()), None);
    game.set_counters(drifter, Counters::of(CounterKind::PlusOne, 1));
    let accept = Action::ChooseOptional { accept: true };
    advance_until(&mut game, |g| g.legal_actions().contains(&accept));
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(visible(&decline, owner.other()), None);
    assert_eq!(decline.object_view(drifter).name(), "Vesuvan Drifter");

    act(&mut game, accept.clone());
    settle(&mut game);
    assert_eq!(
        game.visible_library_top(owner.other(), owner),
        Some(game.object_ref(top))
    );
    let seen = game.observe(owner.other()).known_library_top[owner.index()].unwrap();
    assert_eq!(
        (seen.object, seen.card),
        (RevealedLibraryCard::FACE_ONLY, game.object_view(top).card)
    );
    assert_eq!(game.object_view(drifter).name(), "Sanguine Syphoner");
    assert!(!game.can_look_library_top(owner));
    assert_eq!(stats(&game, drifter), (2, 4));
    assert!(game.keywords(drifter).contains(Keywords::FLYING));
    assert_eq!(game.object_view(top).zone, Zone::Library);

    advance_until(&mut game, |g| {
        g.state.active == owner.other() && g.state.step == Step::Main1
    });
    assert_eq!(game.object_view(drifter).name(), "Vesuvan Drifter");
    let noncreature = put(&mut game, owner, "Forest", Zone::Library);
    advance_until(&mut game, |g| g.legal_actions().contains(&accept));
    assert_eq!(game.actor(), Some(owner));
    act(&mut game, accept);
    settle(&mut game);
    assert_eq!(
        game.visible_library_top(owner.other(), owner),
        Some(game.object_ref(noncreature))
    );
    let seen = game.observe(owner.other()).known_library_top[owner.index()].unwrap();
    assert_eq!(
        (seen.object, seen.card),
        (RevealedLibraryCard::FACE_ONLY, Card::Forest)
    );
    assert_eq!(game.object_view(drifter).name(), "Vesuvan Drifter");
}

#[test]
fn ayaras_oathsworn_searches_privately_only_on_placing_its_fourth_counter() {
    let owner = Player::P0;
    let opponent = owner.other();
    let mut game = scenario(owner);
    let forest = put(&mut game, owner, "Forest", Zone::Battlefield);
    let sworn = cast_permanent(&mut game, owner, "Ayara's Oathsworn");
    assert!(game.keywords(sworn).contains(Keywords::MENACE));
    game.set_counters(sworn, Counters::of(CounterKind::PlusOne, 3));
    let picked = *game.state.players[owner.index()].library.last().unwrap();
    game.state.objects[sworn as usize].summoning_sick = false;
    let attack = Action::Attack { card: sworn };
    advance_until(&mut game, |g| g.legal_actions().contains(&attack));
    act(&mut game, attack);
    act(&mut game, Action::FinishAttackers);
    advance_until(&mut game, |g| {
        g.state.step == Step::CombatDamage && !g.state.stack.is_empty()
    });

    let mut capped = game.clone();
    let veil = put(&mut capped, owner, "Snakeskin Veil", Zone::Hand);
    act(&mut capped, Action::TapMana { card: forest });
    cast(&mut capped, veil, Some(Target::Card(sworn)));
    settle(&mut capped);
    assert_eq!(capped.counter_count(sworn, CounterKind::PlusOne), 4);
    assert_eq!(capped.object_view(picked).zone, Zone::Library);

    let choice = Action::ChooseSearch { card: picked };
    advance_until(&mut game, |g| g.legal_actions().contains(&choice));
    assert_eq!(game.counter_count(sworn, CounterKind::PlusOne), 4);
    assert!(game.observe(owner).search_choice.is_some());
    assert!(game.observe(opponent).search_choice.is_none());
    act(&mut game, choice);
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(game.object_view(picked).zone, Zone::Hand);
    assert!(
        !game
            .observe(opponent)
            .known_hand
            .contains(&game.object_ref(picked))
    );
}

#[test]
fn blot_out_lets_opponent_choose_a_tied_maximum_even_with_hexproof() {
    let owner = Player::P0;
    let opponent = owner.other();
    let mut game = scenario(owner);
    let sphinx = put(
        &mut game,
        opponent,
        "Sphinx of the Final Word",
        Zone::Battlefield,
    );
    let walker = put(
        &mut game,
        opponent,
        "Chandra, Flameshaper",
        Zone::Battlefield,
    );
    game.set_counters(walker, Counters::of(CounterKind::Loyalty, 6));
    let lesser = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let blot = put(&mut game, owner, "Blot Out", Zone::Hand);
    assert!(game.keywords(sphinx).contains(Keywords::HEXPROOF));
    cast(&mut game, blot, Some(Target::Player(opponent)));
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(opponent));
    let choice = |g: &Game, card| Action::Sacrifice {
        object: g.object_ref(card),
    };
    let reject_lesser = choice(&game, lesser);
    reject(&mut game, reject_lesser);
    for (exiled, remained) in [(sphinx, walker), (walker, sphinx)] {
        let mut branch = game.clone();
        let select = choice(&branch, exiled);
        act(&mut branch, select);
        settle(&mut branch);
        assert_eq!(branch.object_view(exiled).zone, Zone::Exile);
        assert_eq!(branch.object_view(remained).zone, Zone::Battlefield);
    }
}

#[test]
fn death_rattle_oni_casts_at_instant_speed_and_destroys_other_damaged_creatures() {
    let opponent = Player::P1;
    let owner = opponent.other();
    let mut game = scenario(opponent);
    let first = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, owner, "Bear Cub", Zone::Battlefield);
    let damaged = put(&mut game, opponent, "Sanguine Syphoner", Zone::Battlefield);
    let clean = put(&mut game, opponent, "Sanguine Syphoner", Zone::Battlefield);
    let colossus = put(&mut game, opponent, "Darksteel Colossus", Zone::Battlefield);
    let damage_batch = [
        damage(&game, clean, Target::Card(first), 2, false),
        damage(&game, clean, Target::Card(second), 2, false),
        damage(&game, clean, Target::Card(damaged), 1, false),
        damage(&game, clean, Target::Card(colossus), 1, false),
    ];
    game.apply_damage_batch(&damage_batch);
    game.state_based_actions();
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);

    game.state.players[owner.index()].mana = [0, 0, 1, 0, 0, 2];
    let oni = put(&mut game, owner, "Death-Rattle Oni", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, oni, None);
    pass_pair(&mut game);
    let mark_oni = damage(&game, clean, Target::Card(oni), 1, false);
    game.apply_damage_batch(&[mark_oni]);
    settle(&mut game);
    assert_eq!(game.state.players[owner.index()].mana, [0; 6]);
    assert_eq!(game.object_view(oni).zone, Zone::Battlefield);
    assert_eq!(game.object_view(damaged).zone, Zone::Graveyard);
    assert_eq!(game.object_view(clean).zone, Zone::Battlefield);
    assert_eq!(game.object_view(colossus).zone, Zone::Battlefield);
}

#[test]
fn markov_baron_convokes_its_madness_cost_and_boosts_other_vampires() {
    let owner = Player::P0;
    let mut game = scenario(owner);
    let vampire = put(&mut game, owner, "Sanguine Syphoner", Zone::Battlefield);
    let first = put(&mut game, owner, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, owner, "Bear Cub", Zone::Battlefield);
    let parent = put(&mut game, owner, "Seize the Spoils", Zone::Hand);
    let baron = put(&mut game, owner, "Markov Baron", Zone::Hand);
    game.state.players[owner.index()].mana = [0, 0, 0, 1, 0, 2];
    act(&mut game, Action::AnnounceCast { card: parent });
    let from_hand = game.object_ref(baron);
    act(
        &mut game,
        Action::ChooseAdditionalCost { object: from_hand },
    );
    pay(&mut game);
    assert_eq!(game.object_view(baron).zone, Zone::Exile);
    assert_eq!(game.state.stack.len(), 2);
    pass_pair(&mut game);

    let mut decline = game.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    settle(&mut decline);
    assert_eq!(decline.object_view(baron).zone, Zone::Graveyard);
    let exiled = game.object_ref(baron);
    assert!(game.observe(owner).resolution_free_casts.is_some());
    assert!(game.observe(owner.other()).resolution_free_casts.is_none());
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object: exiled,
            face: CastFace::Normal,
        },
    );
    act(&mut game, Action::BeginConvoke);
    for (id, contribution) in [
        (vampire, convoke::ConvokeContribution::Black),
        (first, convoke::ConvokeContribution::Generic),
        (second, convoke::ConvokeContribution::Generic),
    ] {
        let object = game.object_ref(id);
        act(
            &mut game,
            Action::ChooseConvoker {
                object,
                contribution,
            },
        );
    }
    pay(&mut game);
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().method,
        CastMethod::Madness
    );
    settle(&mut game);
    assert_eq!(game.object_view(baron).zone, Zone::Battlefield);
    assert!(game.keywords(baron).contains(Keywords::LIFELINK));
    assert_eq!(stats(&game, baron), (2, 2));
    assert_eq!(stats(&game, vampire), (2, 4));
    for other in [vampire, first, second] {
        assert!(game.object_view(other).tapped);
    }
    assert_eq!(stats(&game, first), (2, 2));
}
