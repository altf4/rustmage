use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn attack(game: &mut Game, card: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
}

#[test]
fn bane_exiles_two_permanents_that_the_defender_controls_and_chooses() {
    let player = Player::P1;
    let defender = player.other();
    let mut game = scenario(player);
    let bane = put(&mut game, player, "Bane of Bala Ged", Zone::Battlefield);
    let enemy_land = put(&mut game, defender, "Plains", Zone::Battlefield);
    let enemy_artifact = put(&mut game, defender, "Manalith", Zone::Battlefield);
    let enemy_creature = put(&mut game, defender, "Hill Giant", Zone::Battlefield);
    let attacker_land = put(&mut game, player, "Plains", Zone::Battlefield);
    assert_eq!(stats(&game, bane), (7, 5));
    attack(&mut game, bane);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(defender));
    let own_land = game.object_ref(attacker_land);
    reject(
        &mut game,
        Action::SelectResolutionExile { object: own_land },
    );
    for id in [enemy_land, enemy_artifact] {
        let object = game.object_ref(id);
        act(&mut game, Action::SelectResolutionExile { object });
    }
    assert_eq!(game.object_view(enemy_land).zone, Zone::Exile);
    assert_eq!(game.object_view(enemy_artifact).zone, Zone::Exile);
    assert!(game.on_battlefield(enemy_creature) && game.on_battlefield(attacker_land));
}

#[test]
fn breaker_requires_every_able_blocker() {
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    let breaker = put(&mut game, player, "Breaker of Armies", Zone::Battlefield);
    let first = put(&mut game, defender, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, defender, "Ornithopter", Zone::Battlefield);
    let tapped = put(&mut game, defender, "Hill Giant", Zone::Battlefield);
    game.state.objects[tapped as usize].tapped = true;
    assert_eq!(stats(&game, breaker), (10, 8));
    attack(&mut game, breaker);
    pass_pair(&mut game);
    reject(&mut game, Action::FinishBlockers);
    act(
        &mut game,
        Action::Block {
            blocker: first,
            attacker: breaker,
        },
    );
    reject(&mut game, Action::FinishBlockers);
    reject(
        &mut game,
        Action::Block {
            blocker: tapped,
            attacker: breaker,
        },
    );
    act(
        &mut game,
        Action::Block {
            blocker: second,
            attacker: breaker,
        },
    );
    act(&mut game, Action::FinishBlockers);
}

#[test]
fn desolation_twin_creates_an_exact_token_even_when_its_spell_is_countered() {
    let player = Player::P0;
    let mut game = scenario(player);
    let twin = put(&mut game, player, "Desolation Twin", Zone::Hand);
    let counterspell = put(&mut game, player.other(), "Cancel", Zone::Hand);
    cast(&mut game, twin, None);
    assert_eq!(game.state.stack.len(), 2);
    act(&mut game, Action::Pass);
    cast(&mut game, counterspell, Some(Target::Spell(twin)));
    settle(&mut game);
    assert_eq!(game.object_view(twin).zone, Zone::Graveyard);
    let tokens = game.controlled_token_ids(player).collect::<Vec<_>>();
    assert_eq!(tokens.len(), 1);
    let token = game.object_view(tokens[0]);
    assert_eq!((token.power, token.toughness, token.colors), (10, 10, 0));
    assert!(token.has_subtype("Eldrazi"));
    assert!(!token.has_subtype("Scion"));
}

#[test]
fn endless_one_uses_paid_x_and_channeler_taps_for_two_colorless() {
    let player = Player::P0;
    let mut game = scenario(player);
    let endless = put(&mut game, player, "Endless One", Zone::Hand);
    let channeler = put(&mut game, player, "Kozilek's Channeler", Zone::Hand);
    let devastator = put(&mut game, player, "Eldrazi Devastator", Zone::Hand);
    for card in [channeler, devastator] {
        cast(&mut game, card, None);
        settle(&mut game);
    }
    assert_eq!(stats(&game, channeler), (4, 4));
    assert_eq!(stats(&game, devastator), (8, 9));
    assert!(game.keywords(devastator).contains(Keywords::TRAMPLE));
    let mana = Action::ActivateMana {
        card: channeler,
        ability: 0,
        production: [0, 0, 0, 0, 0, 2],
        payment: [0; 6],
        counter_payment: Counters::default(),
    };
    reject(&mut game, mana.clone());
    game.state.objects[channeler as usize].summoning_sick = false;
    game.state.players[player.index()].mana = [0; 6];
    act(&mut game, mana);
    assert!(game.object_view(channeler).tapped);
    act(&mut game, Action::AnnounceCast { card: endless });
    choose(&mut game, |action| {
        matches!(action, Action::ChooseX { value: 2 })
    });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, endless), (2, 2));
    assert_eq!(game.counter_count(endless, CounterKind::PlusOne), 2);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}

#[test]
fn conduit_tutors_only_large_colorless_creatures_and_reduces_the_first_creature() {
    let player = Player::P0;
    let mut game = scenario(player);
    let conduit = put(&mut game, player, "Conduit of Ruin", Zone::Hand);
    let qualifying = put(&mut game, player, "Eldrazi Devastator", Zone::Library);
    let cheap = put(&mut game, player, "Ornithopter", Zone::Library);
    let instant = put(&mut game, player, "Scour from Existence", Zone::Library);
    let colored = put(&mut game, player, "Pelakka Wurm", Zone::Library);
    cast(&mut game, conduit, None);
    assert_eq!(game.state.stack.len(), 2);
    pass_pair(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(declined.top_library_card(player), Some(colored));
    act(&mut game, Action::ChooseOptional { accept: true });
    for card in [cheap, instant, colored] {
        reject(&mut game, Action::ChooseSearch { card });
    }
    act(&mut game, Action::ChooseSearch { card: qualifying });
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.top_library_card(player), Some(qualifying));
    assert_eq!(
        game.observe(player.other()).known_library_top[player.index()]
            .unwrap()
            .card
            .name(),
        "Eldrazi Devastator"
    );
    settle(&mut game);
    assert_eq!(stats(&game, conduit), (5, 5));

    let mut next_turn = scenario(player);
    let reducer = put(&mut next_turn, player, "Conduit of Ruin", Zone::Battlefield);
    let first = put(&mut next_turn, player, "Hill Giant", Zone::Hand);
    let second = put(&mut next_turn, player, "Hill Giant", Zone::Hand);
    let payment = [0, 0, 0, 1, 0, 1];
    next_turn.state.players[player.index()].mana = payment;
    let mut without_reduction = next_turn.clone();
    without_reduction.move_object(reducer, Zone::Exile);
    reject(&mut without_reduction, Action::AnnounceCast { card: first });
    act(&mut next_turn, Action::AnnounceCast { card: first });
    act(&mut next_turn, Action::PayCosts { payment });
    settle(&mut next_turn);
    assert!(next_turn.on_battlefield(first));
    next_turn.state.players[player.index()].mana = payment;
    reject(&mut next_turn, Action::AnnounceCast { card: second });
}

#[test]
fn scour_exiles_a_permanent_including_a_land() {
    let player = Player::P0;
    let mut game = scenario(player);
    let land = put(&mut game, player.other(), "Island", Zone::Battlefield);
    let other_land = put(&mut game, player.other(), "Swamp", Zone::Graveyard);
    let spell = put(&mut game, player, "Scour from Existence", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(other_land),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Exile);
    assert_eq!(game.object_view(other_land).zone, Zone::Graveyard);
}

#[test]
fn behemoth_uses_two_eldrazi_scions_to_return_at_sorcery_speed() {
    let player = Player::P0;
    let mut game = scenario(player);
    let behemoth = put(&mut game, player, "Deathless Behemoth", Zone::Graveyard);
    let first = put(&mut game, player, "Universal Automaton", Zone::Battlefield);
    let second = put(&mut game, player, "Firdoch Core", Zone::Battlefield);
    let eldrazi = put(&mut game, player, "Kozilek's Channeler", Zone::Battlefield);
    let announce = Action::AnnounceActivate {
        card: behemoth,
        ability: 0,
        counter_payment: Counters::default(),
    };
    let kindred = game.object_view(second);
    assert!(!kindred.is_creature());
    assert!(kindred.has_subtype("Eldrazi") && kindred.has_subtype("Scion"));
    let mut combat = game.clone();
    combat.state.step = Step::BeginCombat;
    reject(&mut combat, announce.clone());
    act(&mut game, announce);
    let wrong = game.object_ref(eldrazi);
    reject(&mut game, Action::ChooseAdditionalCost { object: wrong });
    for id in [first, second] {
        let object = game.object_ref(id);
        act(&mut game, Action::ChooseAdditionalCost { object });
    }
    if game
        .legal_actions()
        .contains(&Action::FinishAdditionalCostGroup)
    {
        act(&mut game, Action::FinishAdditionalCostGroup);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.object_view(behemoth).zone, Zone::Graveyard);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
    assert!(game.on_battlefield(eldrazi));
    settle(&mut game);
    assert_eq!(game.object_view(behemoth).zone, Zone::Hand);
    cast(&mut game, behemoth, None);
    settle(&mut game);
    assert_eq!(stats(&game, behemoth), (6, 6));
    assert!(game.keywords(behemoth).contains(Keywords::VIGILANCE));
}

#[test]
fn copied_behemoth_ability_leaves_it_in_the_owners_graveyard() {
    let owner = Player::P0;
    let opponent = owner.other();
    let mut game = scenario(owner);
    let behemoth = put(&mut game, owner, "Deathless Behemoth", Zone::Graveyard);
    let first = put(&mut game, owner, "Universal Automaton", Zone::Battlefield);
    let second = put(&mut game, owner, "Changeling Outcast", Zone::Battlefield);
    let favor = put(&mut game, opponent, "Return the Favor", Zone::Hand);
    let source = game.object_ref(behemoth);

    act(
        &mut game,
        Action::AnnounceActivate {
            card: behemoth,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    for card in [first, second] {
        let object = game.object_ref(card);
        act(&mut game, Action::ChooseAdditionalCost { object });
    }
    if game
        .legal_actions()
        .contains(&Action::FinishAdditionalCostGroup)
    {
        act(&mut game, Action::FinishAdditionalCostGroup);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    let ability = game.state.stack.last().unwrap().id;

    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: favor });
    act(&mut game, Action::ChooseMode { mode: 0 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Stack(ability),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    pass_pair(&mut game);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(copy.controller, opponent);

    pass_pair(&mut game);
    assert_eq!(game.object_view(behemoth).zone, Zone::Graveyard);
    assert_eq!(game.object_ref(behemoth), source);
    assert_eq!(game.state.stack.last().unwrap().id, ability);

    pass_pair(&mut game);
    assert_eq!(game.object_view(behemoth).zone, Zone::Hand);
}

#[test]
fn despoiler_gets_four_entry_counters_only_after_processing_two_cards() {
    let player = Player::P1;
    let mut game = scenario(player);
    let despoiler = put(&mut game, player, "Ulamog's Despoiler", Zone::Hand);
    let choices =
        ["Plains", "Island"].map(|name| put(&mut game, player.other(), name, Zone::Exile));
    let own = put(&mut game, player, "Forest", Zone::Exile);
    let mut unavailable = game.clone();
    unavailable.move_object(choices[0], Zone::Graveyard);
    cast(&mut unavailable, despoiler, None);
    settle(&mut unavailable);
    assert_eq!(
        unavailable.counter_count(despoiler, CounterKind::PlusOne),
        0
    );

    cast(&mut game, despoiler, None);
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineProcessing);
    assert_eq!(stats(&decline, despoiler), (5, 5));
    assert_eq!(decline.object_view(choices[0]).zone, Zone::Exile);
    let wrong = game.object_ref(own);
    reject(&mut game, Action::ProcessExiledCard { object: wrong });
    for id in choices {
        let object = game.object_ref(id);
        act(&mut game, Action::ProcessExiledCard { object });
    }
    assert_eq!(game.counter_count(despoiler, CounterKind::PlusOne), 4);
    assert_eq!(stats(&game, despoiler), (9, 9));
    assert_eq!(game.object_view(own).zone, Zone::Exile);
    for id in choices {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
}

#[test]
fn blight_herder_and_ruin_processor_use_their_printed_payment_sizes_and_rewards() {
    let player = Player::P0;
    let opponent = player.other();
    for (name, amount, life, tokens, size) in [
        ("Blight Herder", 2, 20, 3, (4, 5)),
        ("Ruin Processor", 1, 25, 0, (7, 8)),
    ] {
        let mut game = scenario(player);
        let processor = put(&mut game, player, name, Zone::Hand);
        let exiles = ["Plains", "Island"].map(|name| put(&mut game, opponent, name, Zone::Exile));
        let own = put(&mut game, player, "Mountain", Zone::Exile);
        cast(&mut game, processor, None);
        pass_pair(&mut game);
        let choice = game.observe(player).processor_choice.unwrap();
        assert_eq!(choice.remaining, amount);
        assert!(choice.optional);
        let mut declined = game.clone();
        act(&mut declined, Action::DeclineProcessing);
        settle(&mut declined);
        assert_eq!(declined.state.players[player.index()].life, 20);
        assert_eq!(declined.controlled_token_ids(player).count(), 0);
        assert_eq!(declined.object_view(exiles[0]).zone, Zone::Exile);
        let wrong = game.object_ref(own);
        reject(&mut game, Action::ProcessExiledCard { object: wrong });
        for &id in &exiles[..amount] {
            let object = game.object_ref(id);
            act(&mut game, Action::ProcessExiledCard { object });
        }
        assert_eq!(game.object_view(processor).zone, Zone::Stack);
        for &id in &exiles[..amount] {
            assert_eq!(game.object_view(id).zone, Zone::Graveyard);
        }
        assert_eq!(game.state.players[player.index()].life, life);
        let scions = game.controlled_token_ids(player).collect::<Vec<_>>();
        assert_eq!(scions.len(), tokens);
        for id in scions {
            let token = game.object_view(id);
            assert!(token.has_subtype("Eldrazi") && token.has_subtype("Scion"));
            assert_eq!((token.power, token.toughness, token.colors), (1, 1, 0));
        }
        settle(&mut game);
        assert_eq!(stats(&game, processor), size);
    }
}

#[test]
fn gruesome_slaughter_grants_a_tap_ability_only_to_its_colorless_cohort() {
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Gruesome Slaughter", Zone::Hand);
    let receiver = put(&mut game, player, "Circuit Mender", Zone::Battlefield);
    let colored = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let victim = put(&mut game, player.other(), "Aegis Turtle", Zone::Battlefield);
    let opposing = put(&mut game, player.other(), "Ornithopter", Zone::Battlefield);
    cast(&mut game, spell, None);
    settle(&mut game);
    let newer = put(&mut game, player, "Circuit Mender", Zone::Battlefield);
    let eligible = game.object_ref(receiver);
    let grants = game
        .legal_actions()
        .into_iter()
        .filter_map(|action| match action {
            Action::AnnounceSelfGrantedAbility { source, .. } => Some(source),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(grants, [eligible]);
    let observation = game.observe(player);
    assert!(
        observation
            .objects
            .iter()
            .any(|row| row.id == colored && row.colors != 0)
    );
    assert!(!grants.contains(&game.object_ref(newer)));
    assert!(!grants.contains(&game.object_ref(opposing)));
    choose(
        &mut game,
        |action| matches!(action, Action::AnnounceSelfGrantedAbility { source, .. } if *source == eligible),
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(victim),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert!(game.object_view(receiver).tapped);
    assert_eq!(game.object_view(victim).damage, 2);
    game.finish_cleanup();
    game.state.objects[receiver as usize].tapped = false;
    assert!(game.legal_actions().iter().all(|action| {
        !matches!(action, Action::AnnounceSelfGrantedAbility { source, .. } if *source == eligible)
    }));
}

#[test]
fn void_winnower_rejects_even_spells_and_blockers_including_zero() {
    let player = Player::P0;
    let opponent = player.other();
    let mut spells = scenario(opponent);
    let winnower = put(&mut spells, player, "Void Winnower", Zone::Battlefield);
    let even = put(&mut spells, opponent, "Grizzly Bears", Zone::Hand);
    let zero = put(&mut spells, opponent, "Ornithopter", Zone::Hand);
    let odd = put(&mut spells, opponent, "Circuit Mender", Zone::Hand);
    for card in [even, zero] {
        reject(&mut spells, Action::AnnounceCast { card });
    }
    let mut gone = spells.clone();
    gone.move_object(winnower, Zone::Exile);
    assert!(
        gone.legal_actions()
            .contains(&Action::AnnounceCast { card: even })
    );
    assert!(
        gone.legal_actions()
            .contains(&Action::AnnounceCast { card: zero })
    );
    cast(&mut spells, odd, None);
    settle(&mut spells);
    assert!(spells.on_battlefield(odd));

    let mut combat = scenario(player);
    let winnower = put(&mut combat, player, "Void Winnower", Zone::Battlefield);
    let zero = put(&mut combat, opponent, "Ornithopter", Zone::Battlefield);
    let even = put(&mut combat, opponent, "Grizzly Bears", Zone::Battlefield);
    let odd = put(&mut combat, opponent, "Circuit Mender", Zone::Battlefield);
    assert_eq!(stats(&combat, winnower), (11, 9));
    attack(&mut combat, winnower);
    pass_pair(&mut combat);
    let block = |blocker| Action::Block {
        blocker,
        attacker: winnower,
    };
    for blocker in [even, zero] {
        reject(&mut combat, block(blocker));
    }
    act(&mut combat, block(odd));
    act(&mut combat, Action::FinishBlockers);
}

#[test]
fn titans_presence_reveals_a_colorless_creature_and_checks_power_again_at_resolution() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Titan's Presence", Zone::Hand);
    let colored = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    let hand_land = put(&mut game, player, "Forest", Zone::Hand);
    let victim = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let response = put(&mut game, opponent, "Giant Growth", Zone::Hand);
    let announce = Action::AnnounceCast { card: spell };
    reject(&mut game, announce.clone());
    let reveal = put(&mut game, player, "Circuit Mender", Zone::Hand);
    let exact = game.object_ref(reveal);
    act(&mut game, announce);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(victim),
        },
    );
    pay(&mut game);
    if game
        .legal_actions()
        .contains(&Action::ChooseCastCost { clause: 1 })
    {
        act(&mut game, Action::ChooseCastCost { clause: 1 });
    }
    assert!(game.observe(opponent).additional_cost.is_none());
    assert!(!game.observe(opponent).known_hand.contains(&exact));
    for id in [colored, hand_land] {
        let object = game.object_ref(id);
        reject(&mut game, Action::ChooseAdditionalCost { object });
    }
    act(&mut game, Action::ChooseAdditionalCost { object: exact });
    assert!(game.observe(opponent).known_hand.contains(&exact));
    assert_eq!(game.object_view(reveal).zone, Zone::Hand);

    let mut enlarged = game.clone();
    act(&mut enlarged, Action::Pass);
    cast(&mut enlarged, response, Some(Target::Card(victim)));
    settle(&mut enlarged);
    assert!(enlarged.on_battlefield(victim));
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Exile);
}

#[test]
fn sower_can_take_new_and_preexisting_lands_that_the_target_opponent_owns() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let sower = put(&mut game, player, "Oblivion Sower", Zone::Hand);
    let existing = put(&mut game, opponent, "Mountain", Zone::Exile);
    let hidden = put(&mut game, opponent, "Swamp", Zone::Exile);
    let hidden = game.object_ref(hidden);
    game.remember_face_down_exile(hidden, 0, None);
    let owned = put(&mut game, player, "Mountain", Zone::Exile);
    let new_land = put(&mut game, opponent, "Island", Zone::Library);
    let creature = put(&mut game, opponent, "Grizzly Bears", Zone::Library);
    let count = game.state.players[opponent.index()].library.len();

    cast(&mut game, sower, None);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pass_pair(&mut game);
    assert_eq!(
        game.state.players[opponent.index()].library.len(),
        count - 4
    );
    assert_eq!(game.object_view(creature).zone, Zone::Exile);
    assert_eq!(game.object_view(sower).zone, Zone::Stack);
    for object in [hidden, game.object_ref(owned), game.object_ref(creature)] {
        reject(&mut game, Action::SelectMilled { object });
    }
    let mut zero = game.clone();
    act(&mut zero, Action::FinishMilledSelection);
    assert_eq!(zero.object_view(new_land).zone, Zone::Exile);

    for id in [new_land, existing] {
        let object = game.object_ref(id);
        act(&mut game, Action::SelectMilled { object });
    }
    act(&mut game, Action::FinishMilledSelection);
    for id in [new_land, existing] {
        let land = game.object_view(id);
        assert_eq!(
            (land.zone, land.owner, land.controller),
            (Zone::Battlefield, opponent, player)
        );
    }
    settle(&mut game);
    assert_eq!(stats(&game, sower), (5, 8));
}

#[test]
fn ulamog_cast_trigger_keeps_distinct_targets_and_attack_exiles_twenty_cards() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let ulamog = put(
        &mut game,
        player,
        "Ulamog, the Ceaseless Hunger",
        Zone::Hand,
    );
    let land = put(&mut game, opponent, "Swamp", Zone::Battlefield);
    let creature = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    for _ in 0..20 {
        put(&mut game, opponent, "Plains", Zone::Library);
    }
    cast(&mut game, ulamog, None);
    let choose_land = Action::ChooseTarget {
        target: Target::Card(land),
    };
    act(&mut game, choose_land.clone());
    reject(&mut game, choose_land);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    let mut partial = game.clone();
    partial.move_object(land, Zone::Graveyard);
    settle(&mut partial);
    assert_eq!(partial.object_view(land).zone, Zone::Graveyard);
    assert_eq!(partial.object_view(creature).zone, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Exile);
    assert_eq!(game.object_view(creature).zone, Zone::Exile);
    assert!(game.keywords(ulamog).contains(Keywords::INDESTRUCTIBLE));
    assert_eq!(stats(&game, ulamog), (10, 10));
    game.state.objects[ulamog as usize].summoning_sick = false;
    let library = game.state.players[opponent.index()].library.len();
    let life = game.state.players[opponent.index()].life;
    attack(&mut game, ulamog);
    pass_pair(&mut game);
    assert_eq!(
        game.state.players[opponent.index()].library.len(),
        library - 20
    );
    assert_eq!(game.state.players[opponent.index()].life, life);
}
