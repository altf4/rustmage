use crate::flows::{
    advance, announce_activation, apply_raw_and_index, attack, choose_targets, resolve, start_step,
    tokens,
};
use crate::support::*;
use crate::{activate, cast_named};
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn heroic_intervention_applies_to_the_current_permanent_cohort() {
    let player = Player::P0;
    let mut game = scenario(player);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let rival = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let protection = Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE);
    cast_named(&mut game, "Heroic Intervention", None);
    resolve(&mut game);
    let newcomer = cast_named(&mut game, "Grizzly Bears", None);
    resolve(&mut game);
    assert!(game.object_view(land).keywords.contains(protection));
    assert!(game.object_view(creature).keywords.contains(protection));
    assert!(!game.object_view(rival).keywords.intersects(protection));
    assert!(!game.object_view(newcomer).keywords.intersects(protection));
    game.change_controller(game.object_ref(creature), player.other());
    assert!(game.object_view(creature).keywords.contains(protection));
    crate::next_turn(&mut game);
    assert!(!game.object_view(creature).keywords.intersects(protection));
    assert!(!game.object_view(land).keywords.intersects(protection));
}

#[test]
fn invigorating_surge_counts_the_just_placed_counter_and_ignores_other_kinds() {
    let player = Player::P0;
    let mut game = scenario(player);
    let recipient = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let rival = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    game.add_counter(recipient, CounterKind::PlusOne, 2);
    game.add_counter(recipient, CounterKind::Stun, 1);
    let surge = put(&mut game, player, "Invigorating Surge", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: surge });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(rival),
        },
    );
    choose_targets(&mut game, &[Target::Card(recipient)]);
    pay(&mut game);
    resolve(&mut game);
    assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 6);
    assert_eq!(game.counter_count(recipient, CounterKind::Stun), 1);
}

#[test]
fn kaervek_shrinks_creatures_on_both_sides_and_never_itself() {
    let player = Player::P0;
    let mut game = scenario(player);
    let own = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let rival = put(
        &mut game,
        player.other(),
        "Savannah Lions",
        Zone::Battlefield,
    );
    game.state.objects[rival as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    let legend = cast_named(&mut game, "Kaervek, the Spiteful", None);
    resolve(&mut game);
    assert_eq!(stats(&game, legend), (3, 2));
    assert_eq!(stats(&game, own), (1, 1));
    assert_eq!(game.object_view(rival).zone, Zone::Graveyard);
    game.move_object(legend, Zone::Graveyard);
    assert_eq!(stats(&game, own), (2, 2));
}

#[test]
fn makeshift_battalion_counts_the_completed_declaration_only() {
    let player = Player::P0;
    let mut root = scenario(player);
    let battalion = put(&mut root, player, "Makeshift Battalion", Zone::Battlefield);
    let first = put(&mut root, player, "Bear Cub", Zone::Battlefield);
    let second = put(&mut root, player, "Grizzly Bears", Zone::Battlefield);
    advance(&mut root, |game| game.state.pending == Pending::Attackers);
    act(&mut root, Action::Attack { card: battalion });
    act(&mut root, Action::Attack { card: first });

    let mut short = root.clone();
    act(&mut short, Action::FinishAttackers);
    assert!(short.state.stack.is_empty());

    act(&mut root, Action::Attack { card: second });
    apply_raw_and_index(&mut root, Action::FinishAttackers);
    assert_eq!(root.state.stack.len(), 1);
    root.move_object(first, Zone::Graveyard);
    resolve(&mut root);
    assert_eq!(root.counter_count(battalion, CounterKind::PlusOne), 1);
}

#[test]
fn fungal_rebirth_returns_a_permanent_and_uses_opposing_creature_death() {
    let player = Player::P0;
    let mut root = scenario(player);
    let land = put(&mut root, player, "Forest", Zone::Graveyard);
    let rival = put(
        &mut root,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let saproling = Card::from_catalogue_id(6979);
    let mut quiet = root.clone();
    cast_named(&mut quiet, "Fungal Rebirth", Some(Target::Card(land)));
    resolve(&mut quiet);
    assert_eq!(quiet.object_view(land).zone, Zone::Hand);
    assert!(tokens(&quiet, player, saproling).is_empty());

    cast_named(&mut root, "Fungal Rebirth", Some(Target::Card(land)));
    cast_named(&mut root, "Shock", Some(Target::Card(rival)));
    resolve(&mut root);
    assert_eq!(root.object_view(land).zone, Zone::Hand);
    assert_eq!(root.object_view(rival).zone, Zone::Graveyard);
    assert_eq!(tokens(&root, player, saproling).len(), 2);
}

#[test]
fn aerie_and_patrician_use_total_gains_at_the_controllers_end_step() {
    let player = Player::P0;
    let mut root = scenario(player);
    put(&mut root, player, "Griffin Aerie", Zone::Battlefield);
    let patrician = put(&mut root, player, "Indulging Patrician", Zone::Battlefield);
    let griffin = Card::from_catalogue_id(9836);
    let keywords = root.object_view(patrician).keywords;
    assert!(keywords.contains(Keywords::FLYING.union(Keywords::LIFELINK)));
    root.gain_life(player, 1);
    root.gain_life(player, 1);
    let mut nearly = root.clone();
    start_step(&mut nearly, Step::End);
    resolve(&mut nearly);
    assert_eq!(
        nearly.state.players[player.other().index()].life,
        STARTING_LIFE
    );
    assert!(tokens(&nearly, player, griffin).is_empty());

    root.gain_life(player, 1);
    root.state.players[player.index()].life = STARTING_LIFE;
    start_step(&mut root, Step::End);
    resolve(&mut root);
    assert_eq!(
        root.state.players[player.other().index()].life,
        STARTING_LIFE - 3
    );
    let created = tokens(&root, player, griffin);
    assert_eq!(created.len(), 1);
    assert_eq!(stats(&root, created[0]), (2, 2));
    assert!(
        root.object_view(created[0])
            .keywords
            .contains(Keywords::FLYING)
    );
}

#[test]
fn standard_bearer_draws_for_creatures_it_saw_die_under_its_controllers_control() {
    let player = Player::P0;
    let mut game = scenario(player);
    let borrowed = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let opposing = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let own = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.change_controller(game.object_ref(borrowed), player);
    for victim in [borrowed, opposing] {
        cast_named(&mut game, "Shock", Some(Target::Card(victim)));
        resolve(&mut game);
    }
    game.state.step = Step::BeginCombat;
    cast_named(&mut game, "Liliana's Standard Bearer", None);
    pass_pair(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    cast_named(&mut game, "Shock", Some(Target::Card(own)));
    resolve(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
}

#[test]
fn stewards_sacrifice_is_committed_before_the_opponents_private_discard() {
    let player = Player::P0;
    let mut game = scenario(player);
    let steward = put(&mut game, player, "Liliana's Steward", Zone::Battlefield);
    let land = put(&mut game, player.other(), "Forest", Zone::Hand);
    let creature = put(&mut game, player.other(), "Bear Cub", Zone::Hand);
    let activate = Action::AnnounceActivate {
        card: steward,
        ability: 0,
        counter_payment: Counters::default(),
    };
    let mut wrong_step = game.clone();
    wrong_step.state.step = Step::BeginCombat;
    reject(&mut wrong_step, activate.clone());
    act(&mut game, activate);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player),
        },
    );
    choose_targets(&mut game, &[Target::Player(player.other())]);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.object_view(steward).zone, Zone::Graveyard);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(player.other()));
    assert!(
        !game
            .observe(player)
            .objects
            .iter()
            .any(|object| object.id == land || object.id == creature)
    );
    apply_raw_and_index(&mut game, Action::Discard { card: land });
    resolve(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    assert_eq!(game.object_view(creature).zone, Zone::Hand);
}

#[test]
fn devotee_buffs_own_zombies_and_lets_its_controller_pay_once_after_a_death() {
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Liliana's Devotee", Zone::Battlefield);
    let zombie = Card::from_catalogue_id(5258);
    let own = spawn(&mut game, player, zombie, Zone::Battlefield);
    let rival = spawn(&mut game, player.other(), zombie, Zone::Battlefield);
    assert_eq!(stats(&game, own), (3, 2));
    assert_eq!(stats(&game, rival), (2, 2));

    let mut quiet = game.clone();
    start_step(&mut quiet, Step::End);
    assert!(quiet.state.stack.is_empty());
    let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    cast_named(&mut game, "Shock", Some(Target::Card(victim)));
    resolve(&mut game);
    start_step(&mut game, Step::End);
    pass_pair(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    resolve(&mut declined);
    assert_eq!(tokens(&declined, player, zombie), [own]);

    choose(&mut game, |action| {
        matches!(action, Action::PayResolutionMana { .. })
    });
    resolve(&mut game);
    let created = tokens(&game, player, zombie);
    assert_eq!(created.len(), 2);
    assert_eq!(stats(&game, created[1]), (3, 2));
}

#[test]
fn disciples_triggers_for_its_controllers_chandra_loyalty_payments() {
    let player = Player::P0;
    for (name, damage) in [("Chandra, Hope's Beacon", 1), ("The Eternal Wanderer", 0)] {
        let mut game = scenario(player);
        put(&mut game, player, "Keral Keep Disciples", Zone::Battlefield);
        let walker = put(&mut game, player, name, Zone::Battlefield);
        game.add_counter(walker, CounterKind::Loyalty, 5);
        announce_activation(&mut game, walker, 0);
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        if damage == 1 {
            assert_eq!(game.state.stack.len(), 2);
            pass_pair(&mut game);
        }
        assert_eq!(
            game.state.players[player.other().index()].life,
            STARTING_LIFE - damage
        );
    }
}

#[test]
fn lofty_denial_checks_flying_during_resolution_and_charges_the_spell_controller() {
    let player = Player::P0;
    let opponent = player.other();
    for (flying_stays, price) in [(false, 1), (true, 4)] {
        let mut game = scenario(opponent);
        let flyer = put(&mut game, player, "Faerie Mastermind", Zone::Battlefield);
        let spell = cast_named(&mut game, "Grizzly Bears", None);
        act(&mut game, Action::Pass);
        cast_named(&mut game, "Lofty Denial", Some(Target::Spell(spell)));
        if !flying_stays {
            game.move_object(flyer, Zone::Graveyard);
        }
        game.state.players[opponent.index()].mana = [0, 0, 0, 0, 0, 4];
        pass_pair(&mut game);
        assert_eq!(game.actor(), Some(opponent));
        let mut unpaid = game.clone();
        act(&mut unpaid, Action::DeclineResolutionMana);
        resolve(&mut unpaid);
        assert_eq!(unpaid.object_view(spell).zone, Zone::Graveyard);
        act(
            &mut game,
            Action::PayResolutionMana {
                payment: [0, 0, 0, 0, 0, price],
            },
        );
        resolve(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
        assert_eq!(game.state.players[opponent.index()].mana[5], 4 - price);
    }
}

#[test]
fn elder_prowess_and_player_damage_use_distinct_triggers() {
    let player = Player::P0;
    let mut game = scenario(player);
    let elder = put(&mut game, player, "Jeskai Elder", Zone::Battlefield);
    let disposable = put(&mut game, player, "Forest", Zone::Hand);
    cast_named(&mut game, "Shock", Some(Target::Player(player.other())));
    resolve(&mut game);
    assert_eq!(stats(&game, elder), (2, 3));
    attack(&mut game, elder);
    let accept = Action::ChooseOptional { accept: true };
    advance(&mut game, |game| game.legal_actions().contains(&accept));
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    resolve(&mut decline);
    assert_eq!(
        decline.state.players[player.index()].cards_drawn_this_turn,
        0
    );
    act(&mut game, accept);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.actor(), Some(player));
    act(&mut game, Action::Discard { card: disposable });
    resolve(&mut game);
    assert_eq!(game.object_view(disposable).zone, Zone::Graveyard);
}

#[test]
fn hobblefiend_pays_another_creature_before_it_gets_its_counter() {
    let player = Player::P0;
    let mut game = scenario(player);
    let fiend = put(&mut game, player, "Hobblefiend", Zone::Battlefield);
    let victim = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert!(game.object_view(fiend).keywords.contains(Keywords::TRAMPLE));
    announce_activation(&mut game, fiend, 0);
    let fiend_ref = game.object_ref(fiend);
    let victim_ref = game.object_ref(victim);
    reject(
        &mut game,
        Action::ChooseAdditionalCost { object: fiend_ref },
    );
    act(
        &mut game,
        Action::ChooseAdditionalCost { object: victim_ref },
    );
    pay(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(fiend, CounterKind::PlusOne), 0);
    resolve(&mut game);
    assert_eq!(game.counter_count(fiend, CounterKind::PlusOne), 1);
}

#[test]
fn grim_tutor_must_find_privately_and_loses_three_even_if_no_card_exists() {
    let player = Player::P0;
    let mut game = scenario(player);
    let hidden = put(&mut game, player, "Hill Giant", Zone::Library);
    cast_named(&mut game, "Grim Tutor", None);
    pass_pair(&mut game);
    assert!(game.observe(player).search_choice.is_some());
    assert!(
        !game
            .observe(player.other())
            .objects
            .iter()
            .any(|object| object.id == hidden)
    );
    reject(&mut game, Action::FinishSearch);
    apply_raw_and_index(&mut game, Action::ChooseSearch { card: hidden });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    resolve(&mut game);
    assert_eq!(game.object_view(hidden).zone, Zone::Hand);
    assert!(
        !game
            .observe(player.other())
            .known_hand
            .contains(&game.object_ref(hidden))
    );
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE - 3);

    while let Some(card) = game.top_library_card(player) {
        game.move_object(card, Zone::Exile);
    }
    cast_named(&mut game, "Grim Tutor", None);
    pass_pair(&mut game);
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    resolve(&mut game);
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE - 6);
}

#[test]
fn arsonist_can_decline_its_damage_after_choosing_the_target() {
    let player = Player::P0;
    let mut game = scenario(player);
    let arsonist = put(&mut game, player, "Goblin Arsonist", Zone::Battlefield);
    cast_named(&mut game, "Shock", Some(Target::Card(arsonist)));
    pass_pair(&mut game);
    choose_targets(&mut game, &[Target::Player(player.other())]);
    pass_pair(&mut game);
    for (accept, damage) in [(false, 0), (true, 1)] {
        let mut branch = game.clone();
        act(&mut branch, Action::ChooseOptional { accept });
        resolve(&mut branch);
        assert_eq!(
            branch.state.players[player.other().index()].life,
            STARTING_LIFE - damage
        );
        assert_eq!(branch.object_view(arsonist).zone, Zone::Graveyard);
    }
}

#[test]
fn each_blocker_yields_one_untargeted_sower_trigger_with_its_last_controller() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let sower = put(&mut game, player, "Gloom Sower", Zone::Battlefield);
    let first = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    game.state.objects[first as usize].gained_keywords = Keywords::HEXPROOF;
    attack(&mut game, sower);
    advance(&mut game, |game| game.state.pending == Pending::Blockers);
    act(
        &mut game,
        Action::Block {
            blocker: first,
            attacker: sower,
        },
    );
    act(
        &mut game,
        Action::Block {
            blocker: second,
            attacker: sower,
        },
    );
    act(&mut game, Action::FinishBlockers);
    game.move_object(first, Zone::Graveyard);
    game.change_controller(game.object_ref(second), player);
    resolve(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, STARTING_LIFE - 2);
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE + 2);
}

#[test]
fn idol_exiles_only_cheap_creatures_and_consumes_one_linked_free_cast() {
    let player = Player::P0;
    let mut game = scenario(player);
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let other = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let expensive = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let spell = put(&mut game, player, "Shock", Zone::Graveyard);
    let idol = cast_named(&mut game, "Idol of Endurance", None);
    resolve(&mut game);
    for linked in [bear, other] {
        assert_eq!(game.object_view(linked).zone, Zone::Exile);
    }
    for unlinked in [expensive, spell] {
        assert_eq!(game.object_view(unlinked).zone, Zone::Graveyard);
    }
    activate(&mut game, idol, &[]);
    assert!(game.object_view(idol).tapped);
    let allowance = game.observe(player).paid_exile_allowances[0].id;
    game.state.players[player.index()].mana = [0; 6];
    let proposal = Action::AnnounceExileAllowance {
        object: game.object_ref(bear),
        allowance,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    apply_raw_and_index(&mut game, proposal);
    if game.state.announcing.is_some() {
        pay(&mut game);
    }
    resolve(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Battlefield);
    assert_eq!(game.object_view(other).zone, Zone::Exile);
    let other_ref = game.object_ref(other);
    reject(
        &mut game,
        Action::AnnounceExileAllowance {
            object: other_ref,
            allowance,
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
    game.move_object(idol, Zone::Graveyard);
    assert_eq!(game.object_view(other).zone, Zone::Graveyard);
}
