//! Played linked faces, exact permissions, and multicolor abilities.
use crate::{
    rix_cards_blue_gold::{O, P, declare, next_spell, reach, step, target},
    rix_cards_blue_gold_combat::{activate, finish_unblocked},
    support::*,
};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn fill(game: &mut Game, player: Player) {
    game.state.players[player.index()].mana = [8; 6];
}

fn main_at(game: &mut Game, turn: u32) {
    for _ in 0..128 {
        if game.state.turn == turn
            && game.state.step == Step::Main1
            && game.state.pending == Pending::Priority
        {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("failed to advance to main phase of turn {turn}");
}

#[test]
fn azor_locks_only_the_opponents_next_turn_and_pays_colored_x() {
    let mut game = scenario(P);
    let turn = game.state.turn;
    let azor = put(&mut game, P, "Azor, the Lawbringer", Zone::Hand);
    let opt = put(&mut game, O, "Opt", Zone::Hand);
    let bear = put(&mut game, O, "Grizzly Bears", Zone::Hand);
    let can_cast = |g: &Game, id| {
        g.legal_actions().iter().any(|a| {
        matches!(a, Action::AnnounceCast { card } | Action::Cast { card, .. } if *card == id)
    })
    };
    cast(&mut game, azor, None);
    settle(&mut game);
    act(&mut game, Action::Pass);
    assert!(can_cast(&game, opt));
    main_at(&mut game, turn + 1);
    fill(&mut game, O);
    assert!(!can_cast(&game, opt));
    assert!(can_cast(&game, bear));
    main_at(&mut game, turn + 3);
    fill(&mut game, O);
    assert!(can_cast(&game, opt));

    let mut game = scenario(P);
    let azor = put(&mut game, P, "Azor, the Lawbringer", Zone::Battlefield);
    game.state.players[P.index()].mana = [1, 2, 0, 0, 0, 2];
    declare(&mut game, &[azor]);
    let choose_x = Action::ChooseX { value: 2 };
    reach(&mut game, |game| game.legal_actions().contains(&choose_x));
    act(&mut game, choose_x);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    assert_eq!(declined.observe(P).players[P.index()].hand_count, 0);
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [1, 2, 0, 0, 0, 2],
        },
    );
    assert_eq!(game.observe(P).players[P.index()].life, 22);
    assert_eq!(game.observe(P).players[P.index()].hand_count, 2);
    assert_eq!(game.observe(P).players[P.index()].mana, [0; 6]);
}

#[test]
fn cutpurse_and_amnesia_own_their_replacement_and_private_receipts() {
    let mut game = scenario(O);
    let alarm = put(&mut game, O, "Raise the Alarm", Zone::Hand);
    let cutpurse = put(&mut game, P, "Crafty Cutpurse", Zone::Hand);
    cast(&mut game, alarm, None);
    act(&mut game, Action::Pass);
    cast(&mut game, cutpurse, None);
    settle(&mut game);
    let soldiers: Vec<_> = game
        .observe(P)
        .objects
        .into_iter()
        .filter(|row| row.is_token() && row.zone == Zone::Battlefield && row.has_subtype("Soldier"))
        .collect();
    assert_eq!(soldiers.len(), 2);
    assert!(
        soldiers
            .iter()
            .all(|row| row.owner == P && row.controller == P)
    );

    let mut game = scenario(P);
    let a = put(&mut game, O, "Cancel", Zone::Hand);
    let b = put(&mut game, O, "Island", Zone::Hand);
    let amnesia = put(&mut game, P, "Induced Amnesia", Zone::Hand);
    cast(&mut game, amnesia, None);
    target(&mut game, Target::Player(O));
    settle(&mut game);
    for viewer in [P, O] {
        let view = game.observe(viewer);
        assert_eq!(view.face_down_exile_links.len(), 2);
        assert!(!view.objects.iter().any(|row| row.id == a || row.id == b));
        assert_eq!(view.players[O.index()].hand_count, 2);
    }
    let disenchant = put(&mut game, P, "Disenchant", Zone::Hand);
    cast(&mut game, disenchant, Some(Target::Card(amnesia)));
    settle(&mut game);
    assert_eq!(game.object_view(a).zone, Zone::Hand);
    assert_eq!(game.object_view(b).zone, Zone::Hand);
    assert!(game.observe(P).face_down_exile_links.is_empty());
    assert_eq!(game.observe(P).players[O.index()].hand_count, 4);
}

#[test]
fn climb_transforms_at_live_threshold_and_temple_samples_signed_power() {
    let mut game = scenario(P);
    let climb = put(&mut game, P, "Hadana's Climb", Zone::Hand);
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    game.add_counter(creature, CounterKind::PlusOne, 2);
    cast(&mut game, climb, None);
    settle(&mut game);
    let exact = game.object_ref(climb);
    step(&mut game, Step::BeginCombat);
    target(&mut game, Target::Card(creature));
    settle(&mut game);
    assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 3);
    assert_eq!(game.object_ref(climb), exact);
    assert_eq!(game.object_view(climb).name, "Winged Temple of Orazca");

    fill(&mut game, P);
    let mut negative = game.clone();
    negative.state.objects[creature as usize].growth.power = -6;
    activate(&mut negative, climb, 1, Some(Target::Card(creature)));
    settle(&mut negative);
    assert_eq!(stats(&negative, creature), (-2, 4));

    activate(&mut game, climb, 1, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(stats(&game, creature), (10, 10));
    assert!(
        game.object_view(creature)
            .keywords
            .contains(Keywords::FLYING)
    );
    assert!(game.object_view(climb).tapped);
}

#[test]
fn journey_and_profane_keep_their_exact_return_links() {
    let mut game = scenario(P);
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, P, "Serra Angel", Zone::Graveyard);
    let journey = put(&mut game, P, "Journey to Eternity", Zone::Hand);
    cast(&mut game, journey, Some(Target::Card(creature)));
    settle(&mut game);
    let old = game.object_ref(creature);
    let aura = game.object_ref(journey);
    let murder = put(&mut game, P, "Murder", Zone::Hand);
    cast(&mut game, murder, Some(Target::Card(creature)));
    settle(&mut game);
    assert_ne!(game.object_ref(creature), old);
    assert_ne!(game.object_ref(journey), aura);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(game.object_view(journey).name, "Atzal, Cave of Eternity");
    activate(&mut game, journey, 1, Some(Target::Card(other)));
    settle(&mut game);
    assert_eq!(game.object_view(other).zone, Zone::Battlefield);

    let mut game = scenario(P);
    let profane = put(&mut game, P, "Profane Procession", Zone::Battlefield);
    let targets = ["Grizzly Bears", "Serra Angel", "Colossal Dreadmaw"]
        .map(|name| put(&mut game, O, name, Zone::Battlefield));
    let exact = game.object_ref(profane);
    for id in targets {
        activate(&mut game, profane, 0, Some(Target::Card(id)));
        settle(&mut game);
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(game.object_ref(profane), exact);
    assert_eq!(game.object_view(profane).name, "Tomb of the Dusk Rose");
    activate(&mut game, profane, 1, None);
    let chosen = Action::ChooseLinkedExile {
        object: game.object_ref(targets[1]),
    };
    reach(&mut game, |game| game.legal_actions().contains(&chosen));
    act(&mut game, chosen);
    settle(&mut game);
    assert_eq!(game.object_view(targets[1]).zone, Zone::Battlefield);
    assert_eq!(game.object_view(targets[1]).controller, P);
    assert_eq!(game.object_view(targets[0]).zone, Zone::Exile);
}

#[test]
fn release_grants_only_the_exiled_objects_owner_a_real_free_cast() {
    let mut game = scenario(O);
    let permanent = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    game.state.objects[permanent as usize].controller = P;
    let spell = put(&mut game, P, "Release to the Wind", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, spell, Some(Target::Card(permanent)));
    settle(&mut game);
    assert_eq!(game.object_view(permanent).zone, Zone::Exile);
    assert!(game.has_exile_free_permission(O, permanent));
    assert!(!game.has_exile_free_permission(P, permanent));
    let mut stale = game.clone();
    stale.move_object(permanent, Zone::Graveyard);
    stale.move_object(permanent, Zone::Exile);
    assert!(!stale.has_exile_free_permission(O, permanent));
    game.state.players[O.index()].mana = [0; 6];
    choose(
        &mut game,
        |a| matches!(a, Action::AnnounceExileFree { card, .. } if *card == permanent),
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(permanent).zone, Zone::Battlefield);
    assert_eq!(game.object_view(permanent).controller, O);
}

#[test]
fn path_and_vault_flip_in_place_from_actual_combat_and_artifacts() {
    let mut game = scenario(P);
    let path = put(&mut game, P, "Path of Mettle", Zone::Hand);
    let haste = put(&mut game, P, "Storm Fleet Sprinter", Zone::Battlefield);
    let vigilant = put(&mut game, P, "Serra Angel", Zone::Battlefield);
    let casualty = put(&mut game, O, "Llanowar Elves", Zone::Battlefield);
    cast(&mut game, path, None);
    settle(&mut game);
    assert_eq!(game.object_view(casualty).zone, Zone::Graveyard);
    let exact = game.object_ref(path);
    declare(&mut game, &[haste, vigilant]);
    settle(&mut game);
    assert_eq!(game.object_ref(path), exact);
    assert_eq!(game.object_view(path).name, "Metzali, Tower of Triumph");
    let mut random = game.clone();
    activate(&mut game, path, 1, None);
    settle(&mut game);
    assert_eq!(game.observe(O).players[O.index()].life, 18);
    let mut same = random.clone();
    for branch in [&mut random, &mut same] {
        activate(branch, path, 2, None);
        settle(branch);
        assert_eq!(
            [haste, vigilant]
                .into_iter()
                .filter(|&id| branch.object_view(id).zone == Zone::Graveyard)
                .count(),
            1
        );
    }
    assert_eq!(random.snapshot(), same.snapshot());

    let mut game = scenario(P);
    let vault = put(&mut game, P, "Storm the Vault", Zone::Battlefield);
    let exact = game.object_ref(vault);
    let a = put(&mut game, P, "Mist-Cloaked Herald", Zone::Battlefield);
    let b = put(&mut game, P, "Mist-Cloaked Herald", Zone::Battlefield);
    for _ in 0..4 {
        put(&mut game, P, "Arcane Signet", Zone::Battlefield);
    }
    declare(&mut game, &[a, b]);
    finish_unblocked(&mut game);
    settle(&mut game);
    assert_eq!(
        game.observe(P)
            .objects
            .into_iter()
            .filter(|row| { row.zone == Zone::Battlefield && row.has_subtype("Treasure") })
            .count(),
        1
    );
    step(&mut game, Step::End);
    settle(&mut game);
    assert_eq!(game.object_ref(vault), exact);
    assert_eq!(game.object_view(vault).name, "Vault of Catlacan");
    let before = game.observe(P).players[P.index()].mana[1];
    choose(
        &mut game,
        |a| matches!(a, Action::ActivateMana { card, ability: 1, production, .. } if *card == vault && production[1] == 5),
    );
    assert_eq!(game.observe(P).players[P.index()].mana[1], before + 5);
}

#[test]
fn nezahal_and_navigator_execute_exact_departure_costs_and_returns() {
    let mut game = scenario(O);
    let nezahal = put(&mut game, P, "Nezahal, Primal Tide", Zone::Battlefield);
    let revitalize = put(&mut game, O, "Revitalize", Zone::Hand);
    let discard =
        ["Cancel", "Island", "Grizzly Bears"].map(|name| put(&mut game, P, name, Zone::Hand));
    cast(&mut game, revitalize, None);
    settle(&mut game);
    assert_eq!(game.observe(P).players[P.index()].hand_count, 4);
    act(&mut game, Action::Pass);
    choose(
        &mut game,
        |a| matches!(a, Action::AnnounceActivate { card, ability: 0, .. } if *card == nezahal),
    );
    for _ in 0..16 {
        if game.state.announcing.is_none() {
            break;
        }
        choose(&mut game, |a| match a {
            Action::ChooseAdditionalCost { object } => discard.contains(&object.card),
            Action::Discard { card } => discard.contains(card),
            Action::BeginOrderedCosts
            | Action::FinishAdditionalCostGroup
            | Action::PayCosts { .. } => true,
            _ => false,
        });
    }
    let before = game.object_ref(nezahal);
    settle(&mut game);
    assert_eq!(game.object_view(nezahal).zone, Zone::Exile);
    assert!(
        discard
            .into_iter()
            .all(|id| game.object_view(id).zone == Zone::Graveyard)
    );
    step(&mut game, Step::End);
    settle(&mut game);
    assert_eq!(game.object_view(nezahal).zone, Zone::Battlefield);
    assert!(game.object_view(nezahal).tapped);
    assert_ne!(game.object_ref(nezahal), before);

    let mut game = scenario(P);
    let navigator = put(&mut game, P, "Timestream Navigator", Zone::Battlefield);
    assert!(!game.legal_actions().iter().any(|a| matches!(a,
        Action::AnnounceActivate { card, .. } | Action::Activate { card, .. } if *card == navigator)));
    for _ in 0..9 {
        put(&mut game, P, "Island", Zone::Battlefield);
    }
    game.state_based_actions();
    activate(&mut game, navigator, 0, None);
    assert_eq!(
        game.state.players[P.index()].library.first(),
        Some(&navigator)
    );
    assert_eq!(game.object_view(navigator).zone, Zone::Library);
    settle(&mut game);
    let next = game.state.turn + 1;
    main_at(&mut game, next);
    assert_eq!(game.state.active, P);
}

#[test]
fn huatli_and_zacama_resolve_current_counts_and_paid_abilities() {
    let mut game = scenario(P);
    let huatli = put(&mut game, P, "Huatli, Radiant Champion", Zone::Hand);
    let a = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, huatli, None);
    settle(&mut game);
    let mut minus = game.clone();
    let mut emblem = game.clone();
    activate(&mut game, huatli, 0, None);
    settle(&mut game);
    assert_eq!(game.counter_count(huatli, CounterKind::Loyalty), 6);
    activate(&mut minus, huatli, 1, Some(Target::Card(a)));
    settle(&mut minus);
    assert_eq!(stats(&minus, a), (4, 4));
    emblem.add_counter(huatli, CounterKind::Loyalty, 5);
    activate(&mut emblem, huatli, 2, None);
    settle(&mut emblem);
    let next = put(&mut emblem, P, "Grizzly Bears", Zone::Hand);
    cast(&mut emblem, next, None);
    let yes = Action::ChooseOptional { accept: true };
    reach(&mut emblem, |game| game.legal_actions().contains(&yes));
    act(&mut emblem, yes);
    settle(&mut emblem);
    assert_eq!(emblem.observe(P).players[P.index()].hand_count, 1);

    let mut game = scenario(P);
    let zacama = put(&mut game, P, "Zacama, Primal Calamity", Zone::Hand);
    let forest = put(&mut game, P, "Forest", Zone::Battlefield);
    let bear = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    let artifact = put(&mut game, O, "Arcane Signet", Zone::Battlefield);
    game.state.objects[forest as usize].tapped = true;
    cast(&mut game, zacama, None);
    settle(&mut game);
    assert!(!game.object_view(forest).tapped);
    activate(&mut game, zacama, 0, Some(Target::Card(bear)));
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
    activate(&mut game, zacama, 1, Some(Target::Card(artifact)));
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
    activate(&mut game, zacama, 2, None);
    settle(&mut game);
    assert_eq!(game.observe(P).players[P.index()].life, 23);
}

#[test]
fn angraths_loyalties_and_fury_do_separate_printed_jobs() {
    let mut game = scenario(P);
    let flame = put(&mut game, P, "Angrath, the Flame-Chained", Zone::Hand);
    let pirate = put(&mut game, P, "Kitesail Corsair", Zone::Graveyard);
    let bear = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    let creature = put(&mut game, O, "Llanowar Elves", Zone::Battlefield);
    cast(&mut game, flame, None);
    settle(&mut game);
    let mut steal = game.clone();
    activate(&mut steal, flame, 1, Some(Target::Card(bear)));
    settle(&mut steal);
    assert_eq!(steal.object_view(bear).controller, P);
    assert!(steal.object_view(bear).keywords.contains(Keywords::HASTE));
    step(&mut steal, Step::End);
    settle(&mut steal);
    assert_eq!(steal.object_view(bear).zone, Zone::Graveyard);
    let mut lose = game.clone();
    put(&mut lose, O, "Island", Zone::Graveyard);
    put(&mut lose, O, "Forest", Zone::Graveyard);
    lose.add_counter(flame, CounterKind::Loyalty, 4);
    activate(&mut lose, flame, 2, None);
    settle(&mut lose);
    assert_eq!(lose.observe(O).players[O.index()].life, 18);
    activate(&mut game, flame, 0, None);
    settle(&mut game);
    assert_eq!(game.observe(O).players[O.index()].life, 18);

    let minotaur = put(&mut game, P, "Angrath, Minotaur Pirate", Zone::Hand);
    cast(&mut game, minotaur, None);
    settle(&mut game);
    let mut recover = game.clone();
    activate(&mut recover, minotaur, 1, Some(Target::Card(pirate)));
    settle(&mut recover);
    assert_eq!(recover.object_view(pirate).zone, Zone::Hand);
    let mut ultimate = game.clone();
    ultimate.add_counter(minotaur, CounterKind::Loyalty, 6);
    activate(&mut ultimate, minotaur, 2, Some(Target::Player(O)));
    settle(&mut ultimate);
    assert_eq!(ultimate.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(ultimate.observe(O).players[O.index()].life, 15);
    activate(&mut game, minotaur, 0, Some(Target::Player(O)));
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(game.observe(O).players[O.index()].life, 17);
    assert_eq!(game.object_view(bear).damage, 1);

    let fury = put(&mut game, P, "Angrath's Fury", Zone::Hand);
    let namesake = put(&mut game, P, "Angrath, Minotaur Pirate", Zone::Graveyard);
    announce(&mut game, fury, &[Target::Card(bear), Target::Player(O)]);
    for _ in 0..18 {
        if game.state.resolving.is_none()
            && game.state.stack.is_empty()
            && game.state.pending == Pending::Priority
        {
            break;
        }
        choose(&mut game, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::ChooseOptional { accept: true }
                    | Action::FinishSearch
                    | Action::ChooseSearchZones {
                        library: false,
                        graveyard: true
                    }
            ) || matches!(a, Action::ChooseSearch { card } if *card == namesake)
        });
    }
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(game.observe(O).players[O.index()].life, 14);
    assert_eq!(game.object_view(namesake).zone, Zone::Hand);
}

#[test]
fn canonical_negate_and_waterknot_keep_exact_existing_routes() {
    let mut game = scenario(O);
    let bait = put(&mut game, O, "Revitalize", Zone::Hand);
    let negate = put(&mut game, P, "Negate", Zone::Hand);
    cast(&mut game, bait, None);
    let exact = next_spell(&game);
    act(&mut game, Action::Pass);
    cast(&mut game, negate, Some(exact));
    settle(&mut game);
    assert_eq!(game.observe(O).players[O.index()].life, 20);
    assert_eq!(game.object_view(bait).zone, Zone::Graveyard);

    let mut game = scenario(P);
    let waterknot = put(&mut game, P, "Waterknot", Zone::Hand);
    let bear = put(&mut game, O, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, waterknot, Some(Target::Card(bear)));
    settle(&mut game);
    assert!(game.object_view(bear).tapped);
    game.state.active = O;
    step(&mut game, Step::Untap);
    assert!(!game.untap_active_player());
    assert!(game.object_view(bear).tapped);
    game.move_object(waterknot, Zone::Graveyard);
    step(&mut game, Step::Untap);
    assert!(!game.untap_active_player());
    assert!(!game.object_view(bear).tapped);
}

#[test]
fn vaults_share_one_artifact_walk_and_offer_exact_blue_mana() {
    for (width, unrelated) in [(8, 96), (64, 224)] {
        let mut game = scenario(P);
        let vault = put(&mut game, P, "Storm the Vault", Zone::Hand);
        put(&mut game, P, "Mirror Box", Zone::Battlefield);
        let sword = put(&mut game, P, "Short Sword", Zone::Battlefield);
        for _ in 0..3 {
            spawn(
                &mut game,
                P,
                Card::from_catalogue_id(5302),
                Zone::Battlefield,
            );
        }
        let well = put(&mut game, O, "Witching Well", Zone::Battlefield);
        for _ in 0..unrelated {
            put(&mut game, O, "Plains", Zone::Battlefield);
        }
        cast(&mut game, vault, None);
        settle(&mut game);
        step(&mut game, Step::End);
        settle(&mut game);
        let back = game.object_view(vault).card;
        assert_eq!(back.name(), "Vault of Catlacan");
        let recipe = game.copiable_recipe(game.object_ref(vault));
        let mut vaults = vec![vault];
        for _ in 1..width {
            let copy = spawn(&mut game, P, back, Zone::Battlefield);
            game.set_copy_recipe(game.object_ref(copy), recipe);
            vaults.push(copy);
        }
        let opposing = spawn(&mut game, O, back, Zone::Battlefield);
        game.set_copy_recipe(game.object_ref(opposing), recipe);

        Game::take_controlled_artifact_count_rows();
        let menu = game.legal_actions();
        let rows = Game::take_controlled_artifact_count_rows();
        let mut paid_blue_sources = Vec::new();
        for action in &menu {
            if let Action::ActivateMana {
                card,
                ability: 1,
                production,
                ..
            } = action
                && *production != [0; 6]
            {
                assert_eq!(*production, [0, 5, 0, 0, 0, 0]);
                paid_blue_sources.push(*card);
            }
        }
        assert_eq!(paid_blue_sources, vaults);
        assert_eq!(
            rows,
            game.state.objects.len(),
            "{width} Vaults should share one artifact walk across all {} rows",
            game.state.objects.len(),
        );

        let menu_index = menu
            .iter()
            .position(|action| {
                matches!(
                    action, Action::ActivateMana { card, ability: 1, production, .. }
                    if *card == vault && *production == [0, 5, 0, 0, 0, 0]
                )
            })
            .unwrap();
        let old_blue = game.observe(P).players[P.index()].mana[1];
        let mut indexed = game.clone();
        indexed.apply_index(P, game.revision(), menu_index).unwrap();
        act(&mut game, menu[menu_index].clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert!(game.object_view(vault).tapped);
        assert_eq!(game.observe(P).players[P.index()].mana[1], old_blue + 5);

        game.move_object(sword, Zone::Graveyard);
        let remaining = vaults[1];
        assert!(game.legal_actions().iter().any(|action| matches!(
            action, Action::ActivateMana { card, ability: 1, production, .. }
            if *card == remaining && *production == [0, 4, 0, 0, 0, 0]
        )));
        put(&mut game, P, "Bear Cub", Zone::Battlefield);
        put(&mut game, P, "Encroaching Mycosynth", Zone::Battlefield);
        assert!(game.legal_actions().iter().any(|action| matches!(
            action, Action::ActivateMana { card, ability: 1, production, .. }
            if *card == remaining && *production == [0, 6, 0, 0, 0, 0]
        )));

        game.record_control(game.object_ref(well), P, None);
        game.refresh_controllers_after(None);
        assert!(game.legal_actions().iter().any(|action| matches!(
            action, Action::ActivateMana { card, ability: 1, production, .. }
            if *card == remaining && *production == [0, 7, 0, 0, 0, 0]
        )));
        game.record_control(game.object_ref(well), O, None);
        game.refresh_controllers_after(None);

        act(&mut game, Action::Pass);
        let old_blue = game.observe(O).players[O.index()].mana[1];
        choose(&mut game, |action| {
            matches!(
                action, Action::ActivateMana { card, ability: 1, production, .. }
                if *card == opposing && *production == [0, 1, 0, 0, 0, 0]
            )
        });
        assert_eq!(game.observe(O).players[O.index()].mana[1], old_blue + 1);
    }
}
