//! Actual Dominaria United card scenarios for the Blue, Black, and Red lane.

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn choose_target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn begin_activation(game: &mut Game, card: CardId, ability: u16, target: Option<Target>) {
    if let Some(action) = game.legal_actions().into_iter().find(|action| {
        matches!(action, Action::Activate { card: id, ability: slot, target: chosen, .. }
            if *id == card && *slot == ability && *chosen == target)
    }) {
        act(game, action);
        return;
    }
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        choose_target(game, target);
    }
}

fn pay_if_needed(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn cast_kicker(game: &mut Game, card: CardId, kicked: bool, target: Option<Target>) {
    act(game, Action::AnnounceCast { card });
    if matches!(game.state.pending, Pending::Targets { .. })
        && let Some(target) = target
    {
        choose_target(game, target);
    }
    act(game, Action::ChooseKicker { pay: kicked });
    if matches!(game.state.pending, Pending::Targets { .. })
        && let Some(target) = target
    {
        choose_target(game, target);
    }
    pay(game);
}

fn cost(game: &Game, card: CardId) -> Action {
    Action::ChooseAdditionalCost {
        object: game.object_ref(card),
    }
}

#[test]
fn geyser_and_sabotage_resolve_their_exact_targets_before_kicker_effects() {
    for (player, kicked) in [(Player::P0, false), (Player::P1, true)] {
        let opponent = player.other();
        let mut game = scenario(player);
        let creature = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        let top = put(&mut game, player, "Opt", Zone::Library);
        let geyser = put(&mut game, player, "Tolarian Geyser", Zone::Hand);
        cast_kicker(&mut game, geyser, kicked, Some(Target::Card(creature)));
        settle(&mut game);
        assert_eq!(game.object_view(creature).zone, Zone::Hand);
        assert_eq!(game.object_view(top).zone, Zone::Hand);
        assert_eq!(
            game.state.players[player.index()].life,
            if kicked { 23 } else { 20 }
        );
        let second = put(&mut game, opponent, "Mountain", Zone::Hand);
        let keep = put(&mut game, opponent, "Forest", Zone::Hand);
        let sabotage = put(&mut game, player, "Aggressive Sabotage", Zone::Hand);
        cast_kicker(&mut game, sabotage, kicked, Some(Target::Player(opponent)));
        pass_pair(&mut game);
        assert_eq!(game.actor(), Some(opponent));
        act(&mut game, Action::Discard { card: creature });
        act(&mut game, Action::Discard { card: second });
        assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
        assert_eq!(game.object_view(second).zone, Zone::Graveyard);
        assert_eq!(game.object_view(keep).zone, Zone::Hand);
        assert_eq!(
            game.state.players[opponent.index()].life,
            if kicked { 17 } else { 20 }
        );
    }
}

#[test]
fn temporary_creature_keyword_pumps_and_furious_bellow_scry() {
    let player = Player::P0;
    let mut game = scenario(player);
    let swarm = put(&mut game, player, "Battlefly Swarm", Zone::Battlefield);
    let shade = put(&mut game, player, "Tattered Apparition", Zone::Battlefield);
    let kavu = put(&mut game, player, "Flowstone Kavu", Zone::Battlefield);
    for (card, base, keyword, after) in [
        (swarm, (1, 1), Keywords::FLYING, (1, 1)),
        (shade, (2, 2), Keywords::FLYING, (3, 3)),
        (kavu, (2, 3), Keywords::MENACE, (3, 2)),
    ] {
        assert_eq!(stats(&game, card), base);
        assert!(game.keywords(card).contains(keyword));
        begin_activation(&mut game, card, 0, None);
        pay_if_needed(&mut game);
        settle(&mut game);
        assert_eq!(stats(&game, card), after);
    }
    assert!(game.keywords(swarm).contains(Keywords::DEATHTOUCH));

    let blessing = put(&mut game, player, "Battle-Rage Blessing", Zone::Hand);
    cast(&mut game, blessing, Some(Target::Card(kavu)));
    settle(&mut game);
    assert!(
        game.keywords(kavu)
            .contains(Keywords::DEATHTOUCH.union(Keywords::INDESTRUCTIBLE))
    );
    let bellow = put(&mut game, player, "Furious Bellow", Zone::Hand);
    let top = put(&mut game, player, "Mountain", Zone::Library);
    cast(&mut game, bellow, Some(Target::Card(shade)));
    pass_pair(&mut game);
    assert_eq!(stats(&game, shade), (6, 3));
    assert!(game.keywords(shade).contains(Keywords::FIRST_STRIKE));
    assert!(game.observe(player.other()).library_selection.is_none());
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    assert_eq!(game.state.players[player.index()].library[0], top);
}

#[test]
fn bone_splinters_sacrifice_and_cut_down_recheck_the_constructed_target() {
    let player = Player::P1;
    let mut game = scenario(player);
    let bear = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let large = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let fodder = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let splinters = put(&mut game, player, "Bone Splinters", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: splinters });
    choose_target(&mut game, Target::Card(large));
    let enemy_cost = cost(&game, bear);
    reject(&mut game, enemy_cost);
    let legal_cost = cost(&game, fodder);
    act(&mut game, legal_cost);
    pay(&mut game);
    assert_eq!(game.object_view(fodder).zone, Zone::Graveyard);
    assert!(game.on_battlefield(large));
    settle(&mut game);
    assert_eq!(game.object_view(large).zone, Zone::Graveyard);

    let cut = put(&mut game, player, "Cut Down", Zone::Hand);
    let illegal = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: cut });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(illegal),
        },
    );
    choose_target(&mut game, Target::Card(bear));
    pay(&mut game);
    let mut enlarged = game.clone();
    enlarged.add_counter(bear, CounterKind::PlusOne, 1);
    settle(&mut enlarged);
    assert!(enlarged.on_battlefield(bear));
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
}

#[test]
fn barricade_warhorse_cyclops_and_picker_require_their_actual_costs() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let barricade = put(&mut game, player, "Gibbering Barricade", Zone::Battlefield);
    assert!(game.keywords(barricade).contains(Keywords::DEFENDER));
    let top = put(&mut game, player, "Shock", Zone::Library);
    begin_activation(&mut game, barricade, 0, None);
    let itself = cost(&game, barricade);
    act(&mut game, itself);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(barricade).zone, Zone::Graveyard);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert_eq!(game.state.players[player.index()].life, 21);

    let warhorse = put(&mut game, player, "Phyrexian Warhorse", Zone::Hand);
    let mut unkicked = game.clone();
    cast_kicker(&mut unkicked, warhorse, false, None);
    settle(&mut unkicked);
    assert!(
        !unkicked
            .observe(player)
            .objects
            .iter()
            .any(ObjectView::is_token)
    );
    cast_kicker(&mut game, warhorse, true, None);
    settle(&mut game);
    let soldier = game
        .observe(player)
        .objects
        .iter()
        .find(|view| view.zone == Zone::Battlefield && view.card == Card::from_catalogue_id(5318))
        .unwrap()
        .id;
    assert_eq!(stats(&game, soldier), (1, 1));
    assert_eq!(game.object_view(soldier).colors, 1);
    begin_activation(&mut game, warhorse, 0, None);
    let wrong = cost(&game, warhorse);
    reject(&mut game, wrong);
    let soldier_cost = cost(&game, soldier);
    act(&mut game, soldier_cost);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, warhorse), (5, 4));

    let cyclops = put(&mut game, player, "Hurler Cyclops", Zone::Battlefield);
    begin_activation(&mut game, cyclops, 0, Some(Target::Player(opponent)));
    let wrong = cost(&game, cyclops);
    reject(&mut game, wrong);
    let creature = cost(&game, warhorse);
    act(&mut game, creature);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(warhorse).zone, Zone::Graveyard);
    assert_eq!(game.state.players[opponent.index()].life, 19);

    let picker = put(&mut game, player, "Goblin Picker", Zone::Battlefield);
    let new_top = put(&mut game, player, "Mountain", Zone::Library);
    begin_activation(&mut game, picker, 0, None);
    let discard = cost(&game, top);
    act(&mut game, discard);
    pay_if_needed(&mut game);
    settle(&mut game);
    assert!(game.object_view(picker).tapped);
    assert_eq!(game.object_view(top).zone, Zone::Graveyard);
    assert_eq!(game.object_view(new_top).zone, Zone::Hand);
}

#[test]
fn actual_creature_entry_death_and_cast_triggers() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let rager = put(&mut game, player, "Phyrexian Rager", Zone::Hand);
    let abomination = put(&mut game, player, "Toxic Abomination", Zone::Hand);
    let infantry = put(
        &mut game,
        player,
        "Electrostatic Infantry",
        Zone::Battlefield,
    );
    let top = put(&mut game, player, "Opt", Zone::Library);
    cast(&mut game, rager, None);
    settle(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert_eq!(game.state.players[player.index()].life, 19);
    cast(&mut game, abomination, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 17);
    assert!(game.keywords(infantry).contains(Keywords::TRAMPLE));
    assert_eq!(game.counter_count(infantry, CounterKind::PlusOne), 0);

    let target = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let infusion = put(&mut game, player, "Flowstone Infusion", Zone::Hand);
    cast(&mut game, infusion, Some(Target::Card(target)));
    settle(&mut game);
    assert_eq!(stats(&game, target), (5, 1));
    assert_eq!(game.counter_count(infantry, CounterKind::PlusOne), 1);

    let goblin = put(&mut game, player, "Splatter Goblin", Zone::Battlefield);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(goblin)));
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.object_view(goblin).zone, Zone::Graveyard);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(infantry),
        },
    );
    choose_target(&mut game, Target::Card(target));
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(infantry, CounterKind::PlusOne), 2);
}

fn end_step(game: &mut Game) {
    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
}

fn pick_object(game: &Game, card: CardId) -> Action {
    Action::ChooseEffectObject {
        object: game.object_ref(card),
    }
}

#[test]
fn timely_interference_requires_an_able_blocker_only_when_kicked() {
    let player = Player::P0;
    for kicked in [false, true] {
        let mut game = scenario(player);
        let attacker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let blocker = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let spell = put(&mut game, player, "Timely Interference", Zone::Hand);
        let top = put(&mut game, player, "Shock", Zone::Library);
        cast_kicker(&mut game, spell, kicked, Some(Target::Card(blocker)));
        settle(&mut game);
        assert_eq!(stats(&game, blocker), (1, 2));
        assert_eq!(game.object_view(top).zone, Zone::Hand);
        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        act(&mut game, Action::Attack { card: attacker });
        act(&mut game, Action::FinishAttackers);
        pass_pair(&mut game);
        assert_eq!(
            game.legal_actions().contains(&Action::FinishBlockers),
            !kicked
        );
        if kicked {
            act(&mut game, Action::Block { blocker, attacker });
            assert!(game.legal_actions().contains(&Action::FinishBlockers));
        }
    }
}

#[test]
fn duplimancy_uses_the_exact_single_cast_target_and_removes_legendary() {
    let player = Player::P1;
    let mut game = scenario(player);
    let duplimancy = put(&mut game, player, "Vesuvan Duplimancy", Zone::Hand);
    let legend = put(
        &mut game,
        player,
        "Hajar, Loyal Bodyguard",
        Zone::Battlefield,
    );
    let enemy = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    cast(&mut game, duplimancy, None);
    settle(&mut game);
    let growth = put(&mut game, player, "Giant Growth", Zone::Hand);
    cast(&mut game, growth, Some(Target::Card(enemy)));
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    let growth = put(&mut game, player, "Giant Growth", Zone::Hand);
    cast(&mut game, growth, Some(Target::Card(legend)));
    assert_eq!(game.state.stack.len(), 2);
    let mut departed = game.clone();
    departed.move_object(legend, Zone::Exile);
    for game in [&mut game, &mut departed] {
        settle(game);
        let view = game.observe(player);
        let token = view
            .objects
            .iter()
            .find(|object| {
                object.zone == Zone::Battlefield
                    && object.card == Card::from_name("Hajar, Loyal Bodyguard").unwrap()
                    && object.is_token()
            })
            .unwrap();
        assert!(!token.is_legendary());
        assert_eq!((token.power, token.toughness), (3, 3));
    }
}

#[test]
fn voda_and_shadow_prophecy_use_live_domain_and_keep_looked_cards_private() {
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Swamp", Zone::Battlefield);
    put(&mut game, player, "Forest", Zone::Battlefield);
    put(&mut game, player, "Mountain", Zone::Battlefield);
    let cards =
        ["Mountain", "Shock", "Opt"].map(|name| put(&mut game, player, name, Zone::Library));
    let voda = put(&mut game, player, "Voda Sea Scavenger", Zone::Hand);
    cast(&mut game, voda, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(
        game.observe(player)
            .library_selection
            .unwrap()
            .remaining
            .len(),
        3
    );
    assert!(game.observe(player.other()).library_selection.is_none());
    act(&mut game, Action::SelectLibrary { card: cards[0] });
    act(&mut game, Action::FinishLibrarySelection);
    assert_eq!(game.top_library_card(player), Some(cards[0]));
    assert_eq!(
        game.observe(player).known_library_top[player.index()]
            .unwrap()
            .object,
        game.object_ref(cards[0])
    );
    assert!(game.observe(player.other()).known_library_top[player.index()].is_none());

    let cards =
        ["Mountain", "Shock", "Opt"].map(|name| put(&mut game, player, name, Zone::Library));
    let spell = put(&mut game, player, "Shadow Prophecy", Zone::Hand);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    assert!(game.observe(player.other()).library_selection.is_none());
    for card in &cards[1..] {
        act(&mut game, Action::SelectLibrary { card: *card });
    }
    act(&mut game, Action::FinishLibrarySelection);
    assert_eq!(game.object_view(cards[0]).zone, Zone::Graveyard);
    assert_eq!(game.object_view(cards[1]).zone, Zone::Hand);
    assert_eq!(game.object_view(cards[2]).zone, Zone::Hand);
    assert!(game.observe(player.other()).known_hand.is_empty());
    assert_eq!(game.state.players[player.index()].life, 18);
}

#[test]
fn volshe_mana_pays_only_for_the_printed_spells() {
    let player = Player::P0;
    let mut game = scenario(player);
    let volshe = put(&mut game, player, "Volshe Tideturner", Zone::Battlefield);
    let ordinary = put(&mut game, player, "Aegis Turtle", Zone::Hand);
    let opt = put(&mut game, player, "Opt", Zone::Hand);
    let atrocity = put(&mut game, player, "Balduvian Atrocity", Zone::Hand);
    game.state.players[player.index()].mana = [0; 6];
    act(
        &mut game,
        Action::ActivateMana {
            card: volshe,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: [0, 1, 0, 0, 0, 0],
        },
    );
    assert!(game.object_view(volshe).tapped);
    assert_eq!(
        game.observe(player).mana_lots[0].restriction,
        rustmage::ManaRestrictionView::InstantSorceryOrKickedSpell
    );
    reject(&mut game, Action::AnnounceCast { card: ordinary });
    let mut instant = game.clone();
    act(&mut instant, Action::AnnounceCast { card: opt });
    pay(&mut instant);
    for color in [2, 3, 5] {
        game.state.players[player.index()].mana[color] = 1;
    }
    act(&mut game, Action::AnnounceCast { card: atrocity });
    let mut unkicked = game.clone();
    act(&mut unkicked, Action::ChooseKicker { pay: false });
    pay(&mut unkicked);
    assert_eq!(unkicked.observe(player).mana_lots.len(), 1);
    act(&mut game, Action::ChooseKicker { pay: true });
    pay(&mut game);
    assert!(game.observe(player).mana_lots.is_empty());
    settle(&mut game);
    assert!(game.on_battlefield(atrocity));
}

#[test]
fn atrocity_and_soultender_use_their_exact_graveyard_cards() {
    let player = Player::P1;
    let mut game = scenario(player);
    let atrocity = put(&mut game, player, "Balduvian Atrocity", Zone::Hand);
    let soultender = put(&mut game, player, "Eerie Soultender", Zone::Graveyard);
    let big = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Graveyard);
    let milled =
        ["Bear Cub", "Mountain", "Shock"].map(|name| put(&mut game, player, name, Zone::Library));
    cast_kicker(&mut game, atrocity, true, None);
    pass_pair(&mut game);
    for card in [big, enemy] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    choose_target(&mut game, Target::Card(soultender));
    settle(&mut game);
    assert!(game.keywords(atrocity).contains(Keywords::MENACE));
    assert!(game.keywords(soultender).contains(Keywords::HASTE));
    assert!(
        milled
            .iter()
            .all(|&card| game.object_view(card).zone == Zone::Graveyard)
    );
    end_step(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(soultender).zone, Zone::Graveyard);
    begin_activation(&mut game, soultender, 0, Some(Target::Card(milled[0])));
    pay_if_needed(&mut game);
    assert_eq!(game.object_view(soultender).zone, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.object_view(milled[0]).zone, Zone::Hand);
}

#[test]
fn atrocitys_haste_survives_cleanup_if_ertai_counters_the_delayed_sacrifice() {
    let player = Player::P1;
    let mut game = scenario(player);
    let atrocity = put(&mut game, player, "Balduvian Atrocity", Zone::Hand);
    let ertai = put(&mut game, player, "Ertai Resurrected", Zone::Hand);
    let bear = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    cast_kicker(&mut game, atrocity, true, None);
    pass_pair(&mut game);
    choose_target(&mut game, Target::Card(bear));
    settle(&mut game);

    let returned = game.object_ref(bear);
    end_step(&mut game);
    let sacrifice = game.state.stack.last().unwrap().id;
    game.state.players[player.index()].mana = [0, 1, 1, 0, 0, 2];
    cast(&mut game, ertai, None);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseMode { mode: 1 });
    choose_target(&mut game, Target::Stack(sacrifice));
    settle(&mut game);
    game.finish_cleanup();
    assert_eq!(game.object_ref(bear), returned);
    assert!(game.on_battlefield(bear));
    assert!(game.keywords(bear).contains(Keywords::HASTE));

    game.move_object(bear, Zone::Exile);
    game.move_object(bear, Zone::Battlefield);
    assert_ne!(game.object_ref(bear), returned);
    assert!(!game.keywords(bear).contains(Keywords::HASTE));
}

#[test]
fn blight_pile_recounts_defenders_and_conscript_needs_an_actual_death() {
    let player = Player::P0;
    let mut game = scenario(player);
    let pile = put(&mut game, player, "Blight Pile", Zone::Battlefield);
    let wall = put(&mut game, player, "Gibbering Barricade", Zone::Battlefield);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    put(
        &mut game,
        player.other(),
        "Gibbering Barricade",
        Zone::Battlefield,
    );
    let conscript = put(&mut game, player, "Cult Conscript", Zone::Graveyard);
    let activate = Action::AnnounceActivate {
        card: conscript,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, activate.clone());
    assert!(game.keywords(pile).contains(Keywords::DEFENDER));
    begin_activation(&mut game, pile, 0, None);
    pay_if_needed(&mut game);
    let into_exile = game.clone();
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(ally)));
    settle(&mut game);
    assert_eq!(game.state.players[player.other().index()].life, 18);
    act(&mut game, activate);
    pay_if_needed(&mut game);
    settle(&mut game);
    assert!(game.object_view(conscript).tapped);
    assert!(game.on_battlefield(conscript));
    let mut game = into_exile;
    game.move_object(wall, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.state.players[player.other().index()].life, 19);
}

#[test]
fn choking_miasma_places_a_nontargeted_counter_and_drag_uses_domain_plus_one() {
    let player = Player::P1;
    let mut game = scenario(player);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let giant = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, player, "Choking Miasma", Zone::Hand);
    cast_kicker(&mut game, spell, true, None);
    pass_pair(&mut game);
    let not_ours = pick_object(&game, enemy);
    reject(&mut game, not_ours);
    let ours = pick_object(&game, ally);
    act(&mut game, ours);
    assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 1);
    assert_eq!(stats(&game, ally), (1, 1));
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(stats(&game, giant), (1, 1));

    let mut game = scenario(player);
    put(&mut game, player, "Swamp", Zone::Battlefield);
    put(&mut game, player, "Forest", Zone::Battlefield);
    let giant = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let cyclops = put(
        &mut game,
        player.other(),
        "Hurler Cyclops",
        Zone::Battlefield,
    );
    let drag = put(&mut game, player, "Drag to the Bottom", Zone::Hand);
    cast(&mut game, drag, None);
    settle(&mut game);
    assert_eq!(game.object_view(giant).zone, Zone::Graveyard);
    assert_eq!(stats(&game, cyclops), (2, 1));
}

#[test]
fn defiler_pays_life_for_the_black_symbol_and_still_triggers_on_the_cast() {
    let player = Player::P0;
    let mut game = scenario(player);
    let defiler = put(&mut game, player, "Defiler of Flesh", Zone::Battlefield);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let black = put(&mut game, player, "Toxic Abomination", Zone::Hand);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
    act(&mut game, Action::AnnounceCast { card: black });
    assert_eq!(
        game.observe(player).defiler_offer.unwrap().source.card,
        defiler
    );
    act(&mut game, Action::ChooseDefiler { pay: true });
    for _ in 0..8 {
        let action = game.legal_actions().into_iter().find(|action| {
            matches!(
                action,
                Action::BeginOrderedCosts | Action::ChooseCastCost { .. } | Action::PayCosts { .. }
            )
        });
        let Some(action) = action else { break };
        act(&mut game, action);
    }
    assert_eq!(game.state.players[player.index()].life, 18);
    assert!(game.keywords(defiler).contains(Keywords::MENACE));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    choose_target(&mut game, Target::Card(ally));
    settle(&mut game);
    assert_eq!(stats(&game, ally), (3, 3));
    assert!(game.keywords(ally).contains(Keywords::MENACE));
    assert_eq!(game.state.players[player.index()].life, 16);
}

#[test]
fn extinguish_uses_the_target_mana_value_before_destroying_it() {
    let player = Player::P1;
    for (name, life) in [("Bear Cub", 23), ("Hurler Cyclops", 20)] {
        let mut game = scenario(player);
        let target = put(&mut game, player.other(), name, Zone::Battlefield);
        let spell = put(&mut game, player, "Extinguish the Light", Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(target)));
        settle(&mut game);
        assert_eq!(game.object_view(target).zone, Zone::Graveyard);
        assert_eq!(game.state.players[player.index()].life, life);
    }
}

#[test]
fn vivisector_scries_for_own_deaths_and_sengir_grows_only_once() {
    let player = Player::P0;
    let mut game = scenario(player);
    let observer = put(&mut game, player, "Phyrexian Vivisector", Zone::Battlefield);
    let sengir = put(&mut game, player, "Sengir Connoisseur", Zone::Battlefield);
    let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let top = put(&mut game, player, "Shock", Zone::Library);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(enemy)));
    settle(&mut game);
    assert!(game.keywords(sengir).contains(Keywords::FLYING));
    assert_eq!(game.counter_count(sengir, CounterKind::PlusOne), 1);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(own)));
    pass_pair(&mut game);
    assert_eq!(
        game.state.stack.last().unwrap().source().unwrap().id,
        observer
    );
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    assert_eq!(game.state.players[player.index()].library[0], top);
    assert_eq!(game.counter_count(sengir, CounterKind::PlusOne), 1);
}

#[test]
fn raven_man_requires_a_discard_and_uses_the_printed_bird() {
    let player = Player::P0;
    let mut game = scenario(player);
    let raven = put(&mut game, player, "The Raven Man", Zone::Battlefield);
    let discard = put(&mut game, player.other(), "Shock", Zone::Hand);
    let mut quiet = game.clone();
    end_step(&mut quiet);
    assert!(quiet.state.stack.is_empty());
    begin_activation(&mut game, raven, 0, None);
    pay_if_needed(&mut game);
    pass_pair(&mut game);
    if game
        .legal_actions()
        .contains(&Action::Discard { card: discard })
    {
        act(&mut game, Action::Discard { card: discard });
    }
    assert!(game.object_view(raven).tapped);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    end_step(&mut game);
    settle(&mut game);
    let view = game.observe(player);
    let bird = view
        .objects
        .iter()
        .find(|object| {
            object.zone == Zone::Battlefield && object.card == Card::from_catalogue_id(6976)
        })
        .unwrap();
    assert_eq!((bird.power, bird.toughness), (1, 1));
    assert!(
        bird.keywords
            .contains(Keywords::FLYING.union(Keywords::CANT_BLOCK))
    );
}

#[test]
fn knight_prevents_opponents_life_gain_and_sheoldred_tracks_each_draw() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let knight = put(
        &mut game,
        player,
        "Knight of Dusk's Shadow",
        Zone::Battlefield,
    );
    let sheoldred = put(
        &mut game,
        opponent,
        "Sheoldred, the Apocalypse",
        Zone::Battlefield,
    );
    begin_activation(&mut game, knight, 0, None);
    pay_if_needed(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, knight), (3, 3));
    assert!(game.keywords(knight).contains(Keywords::MENACE));
    assert!(game.keywords(sheoldred).contains(Keywords::DEATHTOUCH));
    assert!(game.draw_one_unreplaced(opponent));
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 20);
    game.move_object(knight, Zone::Exile);
    assert!(game.draw_one_unreplaced(opponent));
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 22);
    assert!(game.draw_one_unreplaced(player));
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 18);
}

#[test]
fn vodalian_lord_and_mindsinger_keep_exact_merfolk_and_control() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(opponent);
    let catcher = put(&mut game, player, "Vodalian Hexcatcher", Zone::Hand);
    let folk = put(&mut game, player, "Voda Sea Scavenger", Zone::Battlefield);
    let rival = put(&mut game, opponent, "Voda Sea Scavenger", Zone::Battlefield);
    let spell = put(&mut game, opponent, "Divination", Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    cast(&mut game, catcher, None);
    pass_pair(&mut game);
    assert_eq!(stats(&game, catcher), (1, 1));
    assert_eq!(stats(&game, folk), (4, 3));
    assert_eq!(stats(&game, rival), (3, 2));
    act(&mut game, Action::Pass);
    begin_activation(&mut game, catcher, 0, Some(Target::Spell(spell)));
    let wrong = cost(&game, rival);
    reject(&mut game, wrong);
    let paid = cost(&game, folk);
    act(&mut game, paid);
    pay_if_needed(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::DeclineResolutionMana);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(game.object_view(folk).zone, Zone::Graveyard);

    let mut game = scenario(player);
    let source = put(&mut game, player, "Vodalian Mindsinger", Zone::Hand);
    let creature = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let equal = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    game.state.objects[equal as usize].growth.power = 3;
    act(&mut game, Action::AnnounceCast { card: source });
    act(&mut game, Action::ChooseKickerCosts { slots: 3 });
    pay(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 4);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(equal),
        },
    );
    choose_target(&mut game, Target::Card(creature));
    settle(&mut game);
    assert_eq!(game.object_view(creature).controller, player);
    game.move_object(source, Zone::Exile);
    assert_eq!(game.object_view(creature).controller, opponent);
}

#[test]
fn braids_uses_sacrificed_types_and_liliana_partitions_the_target_players_permanents() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    put(
        &mut game,
        player,
        "Braids, Arisen Nightmare",
        Zone::Battlefield,
    );
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let matching = put(&mut game, opponent, "Mountain", Zone::Battlefield);
    let wrong = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    end_step(&mut game);
    pass_pair(&mut game);
    let our_sacrifice = Action::Sacrifice {
        object: game.object_ref(land),
    };
    act(&mut game, our_sacrifice);
    let wrong_type = Action::Sacrifice {
        object: game.object_ref(wrong),
    };
    reject(&mut game, wrong_type);
    let mut chosen = game.clone();
    let their_sacrifice = Action::Sacrifice {
        object: chosen.object_ref(matching),
    };
    act(&mut chosen, their_sacrifice);
    assert_eq!(chosen.object_view(matching).zone, Zone::Graveyard);
    assert_eq!(chosen.state.players[opponent.index()].life, 20);
    act(&mut game, Action::DeclineEffectPayment);
    assert_eq!(game.state.players[opponent.index()].life, 18);
    assert_eq!(game.hand_count(player), 1);

    let mut game = scenario(player);
    let source = put(&mut game, player, "Liliana of the Veil", Zone::Hand);
    let creature = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
    let hands = [player, opponent].map(|owner| put(&mut game, owner, "Shock", Zone::Hand));
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 3);
    let mut plus = game.clone();
    begin_activation(&mut plus, source, 0, None);
    pay_if_needed(&mut plus);
    pass_pair(&mut plus);
    for card in hands {
        if plus.legal_actions().contains(&Action::Discard { card }) {
            act(&mut plus, Action::Discard { card });
        }
    }
    for card in hands {
        assert_eq!(plus.object_view(card).zone, Zone::Graveyard);
    }
    assert_eq!(plus.counter_count(source, CounterKind::Loyalty), 4);
    let mut minus = game.clone();
    begin_activation(&mut minus, source, 1, Some(Target::Player(opponent)));
    pay_if_needed(&mut minus);
    pass_pair(&mut minus);
    let sacrifice = Action::Sacrifice {
        object: minus.object_ref(creature),
    };
    if minus.legal_actions().contains(&sacrifice) {
        act(&mut minus, sacrifice);
    }
    assert_eq!(minus.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(minus.counter_count(source, CounterKind::Loyalty), 1);
    game.add_counter(source, CounterKind::Loyalty, 3);
    begin_activation(&mut game, source, 2, Some(Target::Player(opponent)));
    pay_if_needed(&mut game);
    pass_pair(&mut game);
    for (card, pile) in [
        (creature, BattlefieldPile::First),
        (land, BattlefieldPile::Second),
    ] {
        let action = Action::AssignBattlefieldPile {
            object: game.object_ref(card),
            pile,
        };
        act(&mut game, action);
    }
    assert_eq!(game.actor(), Some(opponent));
    act(
        &mut game,
        Action::ChooseBattlefieldPile {
            pile: BattlefieldPile::Second,
        },
    );
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    assert!(game.on_battlefield(creature));
}

#[test]
fn sleeper_progresses_only_with_the_live_types_and_priest_searches_for_a_black_creature() {
    let player = Player::P0;
    let mut game = scenario(player);
    let sleeper = put(&mut game, player, "Evolved Sleeper", Zone::Battlefield);
    let priest = put(&mut game, player, "Shadow-Rite Priest", Zone::Battlefield);
    begin_activation(&mut game, sleeper, 2, None);
    pay_if_needed(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, sleeper), (1, 1));
    assert_eq!(game.hand_count(player), 0);
    for (ability, size) in [(0, (3, 3)), (1, (4, 4)), (2, (5, 5))] {
        begin_activation(&mut game, sleeper, ability, None);
        pay_if_needed(&mut game);
        settle(&mut game);
        assert_eq!(stats(&game, sleeper), size);
    }
    assert!(game.has_subtype(sleeper, "Cleric"));
    assert!(game.has_subtype(sleeper, "Phyrexian"));
    assert!(game.keywords(sleeper).contains(Keywords::DEATHTOUCH));
    assert_eq!(game.state.players[player.index()].life, 19);
    assert_eq!(game.hand_count(player), 1);
    game.state.players[player.index()].mana = [8; 6];
    let black = put(&mut game, player, "Phyrexian Rager", Zone::Library);
    let green = put(&mut game, player, "Bear Cub", Zone::Library);
    begin_activation(&mut game, priest, 0, None);
    let self_cost = cost(&game, priest);
    reject(&mut game, self_cost);
    let other_cleric = cost(&game, sleeper);
    act(&mut game, other_cleric);
    pay(&mut game);
    pass_pair(&mut game);
    reject(&mut game, Action::ChooseSearch { card: green });
    act(&mut game, Action::ChooseSearch { card: black });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert!(game.on_battlefield(black));
    assert!(game.object_view(priest).tapped);
}

#[test]
fn war_leech_mills_before_entry_and_restoration_uses_the_card_mana_value() {
    let player = Player::P0;
    let mut game = scenario(player);
    let leech = put(&mut game, player, "Monstrous War-Leech", Zone::Hand);
    let high = put(&mut game, player, "Hurler Cyclops", Zone::Library);
    let mut no_kick = game.clone();
    cast_kicker(&mut no_kick, leech, false, None);
    settle(&mut no_kick);
    assert_eq!(no_kick.object_view(leech).zone, Zone::Graveyard);
    assert_eq!(no_kick.object_view(high).zone, Zone::Library);
    cast_kicker(&mut game, leech, true, None);
    settle(&mut game);
    assert_eq!(game.object_view(high).zone, Zone::Graveyard);
    assert_eq!(stats(&game, leech), (5, 5));
    let restoration = put(&mut game, player, "Sheoldred's Restoration", Zone::Hand);
    for (kicked, life) in [(false, 15), (true, 25)] {
        let mut branch = game.clone();
        cast_kicker(&mut branch, restoration, kicked, Some(Target::Card(high)));
        settle(&mut branch);
        assert_eq!(branch.object_view(restoration).zone, Zone::Exile);
        assert!(branch.on_battlefield(high));
        assert_eq!(branch.state.players[player.index()].life, life);
    }
}

#[test]
fn stronghold_arena_counts_both_kickers_and_one_combat_damage_batch() {
    let player = Player::P1;
    let mut game = scenario(player);
    let arena = put(&mut game, player, "Stronghold Arena", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: arena });
    act(&mut game, Action::ChooseKickerCosts { slots: 3 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 26);
    let attackers = [(); 2].map(|_| put(&mut game, player, "Bear Cub", Zone::Battlefield));
    let hits = attackers.map(|source| DamageEvent {
        source: game.damage_source(source),
        target: Target::Player(player.other()),
        amount: 1,
        combat: true,
        preventable: true,
    });
    let top = put(&mut game, player, "Hill Giant", Zone::Library);
    game.apply_damage_batch(&hits);
    game.give_priority();
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    pass_pair(&mut game);
    assert!(game.observe(player.other()).last_library_reveal.is_none());
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert_eq!(game.state.players[player.index()].life, 22);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
}

#[test]
fn tribute_fires_repossession_and_necromass_sample_the_right_zones() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let target = put(&mut game, opponent, "Hurler Cyclops", Zone::Battlefield);
    let fire = put(&mut game, player, "Fires of Victory", Zone::Hand);
    let top = put(&mut game, player, "Forest", Zone::Library);
    let in_hand = put(&mut game, player, "Opt", Zone::Hand);
    cast_kicker(&mut game, fire, true, Some(Target::Card(target)));
    settle(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert_eq!(game.object_view(target).damage, 2);
    let tribute = put(&mut game, player, "Tribute to Urborg", Zone::Hand);
    put(&mut game, player, "Shock", Zone::Graveyard);
    cast_kicker(&mut game, tribute, true, Some(Target::Card(target)));
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);
    assert_eq!(game.object_view(in_hand).zone, Zone::Hand);
    let creature = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let permanent = put(&mut game, player, "Mountain", Zone::Graveyard);
    let repossession = put(&mut game, player, "Urborg Repossession", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: repossession });
    act(&mut game, Action::ChooseKicker { pay: true });
    choose_target(&mut game, Target::Card(creature));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    choose_target(&mut game, Target::Card(permanent));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Hand);
    assert_eq!(game.object_view(permanent).zone, Zone::Hand);
    assert_eq!(game.state.players[player.index()].life, 22);

    let mut game = scenario(player);
    let source = put(&mut game, player, "Writhing Necromass", Zone::Hand);
    let announce = Action::AnnounceCast { card: source };
    game.state.players[player.index()].mana = [0, 0, 1, 0, 0, 4];
    put(&mut game, player, "Bear Cub", Zone::Graveyard);
    put(&mut game, opponent, "Bear Cub", Zone::Graveyard);
    reject(&mut game, announce.clone());
    put(&mut game, player, "Bear Cub", Zone::Graveyard);
    act(&mut game, announce);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, source), (5, 5));
    assert!(game.keywords(source).contains(Keywords::DEATHTOUCH));
}

#[test]
fn berserker_and_warbrute_enlist_and_berserker_remembers_death_power() {
    let player = Player::P0;
    for (name, power) in [("Balduvian Berserker", 1), ("Coalition Warbrute", 3)] {
        let mut game = scenario(player);
        let source = put(&mut game, player, name, Zone::Battlefield);
        let contributor = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        act(&mut game, Action::Attack { card: source });
        act(&mut game, Action::FinishAttackers);
        let enlist = Action::ChooseEnlist {
            contributor: Some(game.object_ref(contributor)),
        };
        act(&mut game, enlist);
        assert!(game.object_view(contributor).tapped);
        settle(&mut game);
        assert_eq!(stats(&game, source).0, power + 2);
        if power == 3 {
            assert!(game.keywords(source).contains(Keywords::TRAMPLE));
        } else {
            let destroy = put(&mut game, player, "Extinguish the Light", Zone::Hand);
            cast(&mut game, destroy, Some(Target::Card(source)));
            pass_pair(&mut game);
            choose_target(&mut game, Target::Player(player.other()));
            settle(&mut game);
            assert_eq!(game.state.players[player.other().index()].life, 17);
        }
    }
}

#[test]
fn chaotic_transformation_uses_an_actual_exile_and_the_shared_type() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let creature = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let replacement = put(&mut game, opponent, "Hill Giant", Zone::Library);
    let skipped = put(&mut game, opponent, "Mountain", Zone::Library);
    let spell = put(&mut game, player, "Chaotic Transformation", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    for _ in 0..6 {
        if !matches!(game.state.pending, Pending::Targets { .. }) {
            break;
        }
        let choose = Action::ChooseTarget {
            target: Target::Card(creature),
        };
        if game.legal_actions().contains(&choose) {
            act(&mut game, choose);
        }
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Exile);
    assert_eq!(game.object_view(skipped).zone, Zone::Library);
    assert_eq!(game.object_view(replacement).zone, Zone::Battlefield);
    assert_eq!(game.object_view(replacement).controller, opponent);
}

#[test]
fn defiler_of_instinct_and_dragon_whelp_witness_printed_triggers() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let defiler = put(&mut game, player, "Defiler of Instinct", Zone::Battlefield);
    let whelp = put(&mut game, player, "Dragon Whelp", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: whelp });
    assert_eq!(
        game.observe(player).defiler_offer.unwrap().source.card,
        defiler
    );
    act(&mut game, Action::ChooseDefiler { pay: false });
    pay(&mut game);
    choose_target(&mut game, Target::Player(opponent));
    settle(&mut game);
    assert!(game.keywords(defiler).contains(Keywords::FIRST_STRIKE));
    assert_eq!(game.state.players[opponent.index()].life, 19);
    assert!(game.keywords(whelp).contains(Keywords::FLYING));
    for _ in 0..3 {
        begin_activation(&mut game, whelp, 0, None);
        pay_if_needed(&mut game);
        settle(&mut game);
    }
    let mut three = game.clone();
    end_step(&mut three);
    assert!(three.state.stack.is_empty());
    begin_activation(&mut game, whelp, 0, None);
    pay_if_needed(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, whelp), (6, 3));
    end_step(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(whelp).zone, Zone::Graveyard);
}

fn read_ahead(game: &mut Game, saga: CardId, chapter: u16) {
    cast(game, saga, None);
    pass_pair(game);
    act(
        game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::Number(chapter),
        },
    );
    assert_eq!(
        game.counter_count(saga, CounterKind::Lore),
        u64::from(chapter)
    );
}

#[test]
fn frightful_return_activates_each_printed_chapter_at_its_selected_start() {
    let player = Player::P0;
    let opponent = player.other();
    for chapter in 1..=3 {
        let mut game = scenario(player);
        let saga = put(&mut game, player, "Braids's Frightful Return", Zone::Hand);
        let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let grave = put(&mut game, player, "Bear Cub", Zone::Graveyard);
        let hand = put(&mut game, opponent, "Shock", Zone::Hand);
        let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
        let bear = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        read_ahead(&mut game, saga, chapter);
        match chapter {
            1 => {
                pass_pair(&mut game);
                let sacrifice = Action::Sacrifice {
                    object: game.object_ref(ally),
                };
                act(&mut game, sacrifice);
                if game
                    .legal_actions()
                    .contains(&Action::Discard { card: hand })
                {
                    act(&mut game, Action::Discard { card: hand });
                }
                assert_eq!(game.object_view(ally).zone, Zone::Graveyard);
                assert_eq!(game.object_view(hand).zone, Zone::Graveyard);
            }
            2 => {
                choose_target(&mut game, Target::Card(grave));
                settle(&mut game);
                assert_eq!(game.object_view(grave).zone, Zone::Hand);
                assert!(game.on_battlefield(ally));
            }
            3 => {
                choose_target(&mut game, Target::Player(opponent));
                pass_pair(&mut game);
                let invalid = Action::Sacrifice {
                    object: game.object_ref(land),
                };
                reject(&mut game, invalid);
                let mut paid = game.clone();
                let sacrifice = Action::Sacrifice {
                    object: paid.object_ref(bear),
                };
                act(&mut paid, sacrifice);
                assert_eq!(paid.object_view(bear).zone, Zone::Graveyard);
                assert_eq!(paid.hand_count(player), 0);
                act(&mut game, Action::DeclineEffectPayment);
                assert_eq!(game.state.players[opponent.index()].life, 18);
                assert_eq!(game.hand_count(player), 1);
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn cruelty_of_gix_reveals_a_hand_tutors_privately_and_returns_under_your_control() {
    let player = Player::P1;
    let opponent = player.other();
    for chapter in 1..=3 {
        let mut game = scenario(player);
        let saga = put(&mut game, player, "The Cruelty of Gix", Zone::Hand);
        let rival_card = put(&mut game, opponent, "Bear Cub", Zone::Hand);
        let rival_land = put(&mut game, opponent, "Mountain", Zone::Hand);
        let grave = put(&mut game, opponent, "Bear Cub", Zone::Graveyard);
        let tutor = put(&mut game, player, "Opt", Zone::Library);
        read_ahead(&mut game, saga, chapter);
        match chapter {
            1 => {
                choose_target(&mut game, Target::Player(opponent));
                pass_pair(&mut game);
                let unusable = Action::ChooseHandCard {
                    object: Some(game.object_ref(rival_land)),
                };
                reject(&mut game, unusable);
                assert!(
                    game.observe(player)
                        .objects
                        .iter()
                        .any(|view| view.id == rival_land)
                );
                let dis = Action::ChooseHandCard {
                    object: Some(game.object_ref(rival_card)),
                };
                act(&mut game, dis);
                assert_eq!(game.object_view(rival_card).zone, Zone::Graveyard);
            }
            2 => {
                let mut empty = game.clone();
                while let Some(card) = empty.top_library_card(player) {
                    empty.move_object(card, Zone::Graveyard);
                }
                pass_pair(&mut empty);
                if empty.legal_actions().contains(&Action::FinishSearch) {
                    act(&mut empty, Action::FinishSearch);
                }
                assert_eq!(empty.state.players[player.index()].life, 17);
                assert!(empty.state.players[player.index()].library.is_empty());

                pass_pair(&mut game);
                assert!(game.observe(opponent).search_choice.is_none());
                reject(&mut game, Action::FinishSearch);
                act(&mut game, Action::ChooseSearch { card: tutor });
                if game.legal_actions().contains(&Action::FinishSearch) {
                    act(&mut game, Action::FinishSearch);
                }
                assert_eq!(game.object_view(tutor).zone, Zone::Hand);
                assert_eq!(game.state.players[player.index()].life, 17);
            }
            3 => {
                choose_target(&mut game, Target::Card(grave));
                settle(&mut game);
                assert!(game.on_battlefield(grave));
                assert_eq!(game.object_view(grave).controller, player);
                assert_eq!(game.object_view(grave).owner, opponent);
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn elder_dragon_war_sweeps_loots_and_creates_its_exact_dragon() {
    let player = Player::P0;
    let opponent = player.other();
    for chapter in 1..=3 {
        let mut game = scenario(player);
        let saga = put(&mut game, player, "The Elder Dragon War", Zone::Hand);
        let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        let hand = put(&mut game, player, "Forest", Zone::Hand);
        let next = put(&mut game, player, "Mountain", Zone::Library);
        read_ahead(&mut game, saga, chapter);
        if chapter == 2 {
            pass_pair(&mut game);
            act(&mut game, Action::Discard { card: hand });
            act(&mut game, Action::DeclineEffectPayment);
            assert_eq!(game.object_view(hand).zone, Zone::Graveyard);
            assert_eq!(game.object_view(next).zone, Zone::Hand);
            assert!(game.on_battlefield(ally));
        } else {
            settle(&mut game);
            if chapter == 1 {
                assert_eq!(game.object_view(ally).zone, Zone::Graveyard);
                assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
                assert_eq!(game.state.players[player.index()].life, 20);
                assert_eq!(game.state.players[opponent.index()].life, 18);
            } else {
                let view = game.observe(player);
                let dragon = view
                    .objects
                    .iter()
                    .find(|view| view.is_token() && view.zone == Zone::Battlefield)
                    .unwrap();
                assert_eq!(dragon.card, Card::from_catalogue_id(5293));
                assert_eq!((dragon.power, dragon.toughness), (4, 4));
                assert!(dragon.keywords.contains(Keywords::FLYING));
                assert!(game.on_battlefield(enemy));
            }
        }
    }
}

#[test]
fn ghitu_hammerhand_and_hurloon_keep_their_target_classes_and_payoffs() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let ghitu = put(&mut game, player, "Ghitu Amplifier", Zone::Hand);
    let enemy = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    cast_kicker(&mut game, ghitu, true, None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ghitu),
        },
    );
    choose_target(&mut game, Target::Card(enemy));
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Hand);
    let other = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let aura = put(&mut game, player, "Hammerhand", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(ghitu)));
    pass_pair(&mut game);
    choose_target(&mut game, Target::Card(other));
    settle(&mut game);
    assert_eq!(stats(&game, ghitu), (2, 3));
    assert!(game.keywords(ghitu).contains(Keywords::HASTE));
    let hymn = put(&mut game, player, "Hurloon Battle Hymn", Zone::Hand);
    let walker = put(
        &mut game,
        opponent,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 5);
    cast_kicker(&mut game, hymn, true, Some(Target::Card(walker)));
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 1);
    assert_eq!(game.state.players[player.index()].life, 24);
    assert_eq!(stats(&game, ghitu), (4, 3));
    game.move_object(walker, Zone::Graveyard);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: ghitu });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker: other,
            attacker: ghitu,
        },
    );
}

#[test]
fn in_thrall_untaps_then_delays_only_the_kicked_exact_sacrifice() {
    let player = Player::P0;
    for kicked in [false, true] {
        let mut game = scenario(player);
        let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        game.state.objects[victim as usize].tapped = true;
        let spell = put(&mut game, player, "In Thrall to the Pit", Zone::Hand);
        cast_kicker(&mut game, spell, kicked, Some(Target::Card(victim)));
        settle(&mut game);
        assert_eq!(game.object_view(victim).controller, player);
        assert!(!game.object_view(victim).tapped);
        assert!(game.keywords(victim).contains(Keywords::HASTE));
        end_step(&mut game);
        settle(&mut game);
        assert_eq!(
            game.object_view(victim).zone,
            if kicked {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
    }
}

#[test]
fn jaya_loyalty_modes_use_the_actual_tokens_permission_and_attack_callback() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Jaya, Fiery Negotiator", Zone::Hand);
    let land = put(&mut game, player, "Mountain", Zone::Library);
    let opt = put(&mut game, player, "Opt", Zone::Library);
    let attacker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let victim = put(&mut game, opponent, "Aegis Turtle", Zone::Battlefield);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 4);
    let mut token_game = game.clone();
    begin_activation(&mut token_game, source, 0, None);
    pay_if_needed(&mut token_game);
    settle(&mut token_game);
    let monk = token_game
        .observe(player)
        .objects
        .into_iter()
        .find(|view| view.is_token() && view.card == Card::from_catalogue_id(5709))
        .unwrap()
        .id;
    assert_eq!(stats(&token_game, monk), (1, 1));
    let shock = put(&mut token_game, player, "Shock", Zone::Hand);
    cast(&mut token_game, shock, Some(Target::Player(opponent)));
    settle(&mut token_game);
    assert_eq!(stats(&token_game, monk), (2, 2));

    let mut permission = game.clone();
    begin_activation(&mut permission, source, 1, None);
    pay_if_needed(&mut permission);
    pass_pair(&mut permission);
    let card = permission.object_ref(land);
    act(&mut permission, Action::SelectMilled { object: card });
    if permission
        .legal_actions()
        .contains(&Action::FinishMilledSelection)
    {
        act(&mut permission, Action::FinishMilledSelection);
    }
    assert_eq!(permission.object_view(opt).zone, Zone::Exile);
    reject(&mut permission, Action::AnnounceExile { card: opt });
    act(&mut permission, Action::PlayLand { card: land });
    assert!(permission.on_battlefield(land));

    begin_activation(&mut game, source, 2, Some(Target::Card(victim)));
    pay_if_needed(&mut game);
    settle(&mut game);
    game.move_object(source, Zone::Graveyard);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    settle(&mut game);
    assert_eq!(game.object_view(victim).damage, 1);
}

#[test]
fn jaya_ultimate_emblem_copies_one_red_spell_with_independent_new_targets() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Jaya, Fiery Negotiator", Zone::Hand);
    let targets = ["Aegis Turtle", "Hill Giant"]
        .map(|name| put(&mut game, opponent, name, Zone::Battlefield));
    cast(&mut game, source, None);
    settle(&mut game);
    game.add_counter(source, CounterKind::Loyalty, 4);
    begin_activation(&mut game, source, 3, None);
    pay_if_needed(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert!(
        game.observe(player)
            .objects
            .iter()
            .any(|view| view.zone == Zone::Command && view.card == Card::from_catalogue_id(6982))
    );
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(opponent)));
    pass_pair(&mut game);
    for card in targets {
        assert!(matches!(game.state.pending, Pending::Retarget { .. }));
        act(
            &mut game,
            Action::SetStackTarget {
                index: 0,
                target: Target::Card(card),
            },
        );
        act(&mut game, Action::FinishStackTargets);
    }
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 18);
    for card in targets {
        assert_eq!(game.object_view(card).damage, 2);
    }
}

fn declare_attack(game: &mut Game, card: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
}

fn cast_mode(game: &mut Game, card: CardId, mode: u16, target: Option<Target>) {
    act(game, Action::AnnounceCast { card });
    act(game, Action::ChooseMode { mode });
    if let Some(target) = target {
        choose_target(game, target);
    }
    pay(game);
}

#[test]
fn radha_discounts_only_generic_mana_and_checks_defenders_power_on_attack() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Radha's Firebrand", Zone::Battlefield);
    for land in ["Forest", "Mountain", "Swamp", "Plains"] {
        put(&mut game, player, land, Zone::Battlefield);
    }
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 1];
    begin_activation(&mut game, source, 0, None);
    pay_if_needed(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, source), (5, 3));
    game.state.players[player.index()].mana = [8; 6];
    assert!(!game.legal_actions().iter().any(|action| matches!(action,
        Action::AnnounceActivate { card, .. } | Action::Activate { card, .. } if *card == source
    )));
    let smaller = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let equal = put(&mut game, opponent, "Hurler Cyclops", Zone::Battlefield);
    declare_attack(&mut game, source);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(equal),
        },
    );
    choose_target(&mut game, Target::Card(smaller));
    settle(&mut game);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker: smaller,
            attacker: source,
        },
    );
}

#[test]
fn hordemaster_grants_only_the_actual_exiled_goblin_creature_cast() {
    let player = Player::P1;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Rundvelt Hordemaster", Zone::Battlefield);
    let goblin = put(&mut game, player, "Goblin Picker", Zone::Battlefield);
    let found = put(&mut game, player, "Goblin Picker", Zone::Library);
    let land = put(&mut game, player, "Mountain", Zone::Library);
    assert_eq!(stats(&game, source), (1, 1));
    assert_eq!(stats(&game, goblin), (3, 3));
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(source)));
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Exile);
    reject(&mut game, Action::PlayLand { card: land });

    let source = put(&mut game, player, "Rundvelt Hordemaster", Zone::Battlefield);
    let destroy = put(&mut game, player, "Extinguish the Light", Zone::Hand);
    cast(&mut game, destroy, Some(Target::Card(goblin)));
    settle(&mut game);
    assert_eq!(game.object_view(found).zone, Zone::Exile);
    assert!(game.on_battlefield(source));
    act(&mut game, Action::AnnounceExile { card: found });
    pay(&mut game);
    settle(&mut game);
    assert!(game.on_battlefield(found));
}

#[test]
fn smash_to_dust_and_twinferno_each_use_their_real_modes() {
    let player = Player::P0;
    let opponent = player.other();
    for mode in 0..3 {
        let mut game = scenario(player);
        let spell = put(&mut game, player, "Smash to Dust", Zone::Hand);
        let artifact = put(&mut game, opponent, "Candy Trail", Zone::Battlefield);
        let defender = put(&mut game, opponent, "Blight Pile", Zone::Battlefield);
        let enemy = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let target = [
            Some(Target::Card(artifact)),
            Some(Target::Card(defender)),
            None,
        ][mode as usize];
        cast_mode(&mut game, spell, mode, target);
        settle(&mut game);
        if mode < 2 {
            assert_eq!(
                game.object_view([artifact, defender][mode as usize]).zone,
                Zone::Graveyard
            );
        } else {
            assert_eq!(game.object_view(enemy).damage, 1);
            assert_eq!(game.object_view(defender).damage, 1);
            assert_eq!(game.object_view(ally).damage, 0);
        }
    }

    let mut game = scenario(player);
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut game, opponent, "Aegis Turtle", Zone::Battlefield);
    let twinferno = put(&mut game, player, "Twinferno", Zone::Hand);
    let mut doubles = game.clone();
    cast_mode(&mut doubles, twinferno, 1, Some(Target::Card(creature)));
    settle(&mut doubles);
    assert!(doubles.keywords(creature).contains(Keywords::DOUBLE_STRIKE));
    cast_mode(&mut game, twinferno, 0, None);
    settle(&mut game);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(opponent)));
    pass_pair(&mut game);
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(foe),
        },
    );
    act(&mut game, Action::FinishStackTargets);
    settle(&mut game);
    assert_eq!(game.object_view(foe).damage, 2);
    assert_eq!(game.state.players[opponent.index()].life, 18);
}

#[test]
fn sprouting_goblin_accepts_a_typed_nonbasic_and_sacrifices_only_land() {
    let player = Player::P0;
    let mut game = scenario(player);
    let goblin = put(&mut game, player, "Sprouting Goblin", Zone::Hand);
    let typed = put(&mut game, player, "Commercial District", Zone::Library);
    let untyped = put(&mut game, player, "Blackcleave Cliffs", Zone::Library);
    let land = put(&mut game, player, "Mountain", Zone::Battlefield);
    cast_kicker(&mut game, goblin, true, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    reject(&mut game, Action::ChooseSearch { card: untyped });
    act(&mut game, Action::ChooseSearch { card: typed });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.object_view(typed).zone, Zone::Hand);
    assert!(
        game.observe(player.other())
            .known_hand
            .contains(&game.object_ref(typed))
    );
    game.state.objects[goblin as usize].summoning_sick = false;
    begin_activation(&mut game, goblin, 0, None);
    let land_cost = cost(&game, land);
    act(&mut game, land_cost);
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(goblin).tapped);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

fn choose_ordered_cost(game: &mut Game, cost: CastCostClause) {
    let player = game.actor().unwrap();
    let clause = game
        .observe(player)
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| row.clause == cost && !row.paid)
        .unwrap() as u16;
    act(game, Action::ChooseCastCost { clause });
}

#[test]
fn squee_pays_four_other_exact_cards_and_creates_a_tapped_attacking_goblin() {
    let player = Player::P1;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Squee, Dubious Monarch", Zone::Graveyard);
    let act_cast = Action::AnnounceGraveyardAdditionalCosts { card: source };
    let material = [(); 4].map(|_| put(&mut game, player, "Forest", Zone::Graveyard));
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 2];
    reject(&mut game, act_cast.clone());
    game.state.players[player.index()].mana[5] = 3;
    act(&mut game, act_cast);
    act(&mut game, Action::BeginOrderedCosts);
    choose_ordered_cost(&mut game, CastCostClause::Additional);
    let wrong = cost(&game, source);
    reject(&mut game, wrong);
    for card in material {
        let exact = cost(&game, card);
        act(&mut game, exact);
    }
    choose_ordered_cost(&mut game, CastCostClause::Mana);
    pay(&mut game);
    settle(&mut game);
    assert!(
        material
            .iter()
            .all(|&card| game.object_view(card).zone == Zone::Exile)
    );
    assert!(game.keywords(source).contains(Keywords::HASTE));
    declare_attack(&mut game, source);
    settle(&mut game);
    let goblin = game
        .observe(player)
        .objects
        .into_iter()
        .find(|row| row.zone == Zone::Battlefield && row.card == Card::from_catalogue_id(5324))
        .unwrap();
    assert_eq!((goblin.power, goblin.toughness, goblin.colors), (1, 1, 8));
    assert!(goblin.tapped && goblin.attacking);
}

#[test]
fn temporal_firestorm_phases_up_to_the_paid_kickers_before_damage() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Temporal Firestorm", Zone::Hand);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseKickerCosts { slots: 3 });
    pay(&mut game);
    pass_pair(&mut game);
    let invalid = pick_object(&game, enemy);
    reject(&mut game, invalid);
    for card in [ally, second] {
        let pick = pick_object(&game, card);
        act(&mut game, pick);
    }
    assert_eq!(game.object_view(ally).zone, Zone::PhasedOut);
    assert_eq!(game.object_view(second).zone, Zone::PhasedOut);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(game.state.players[opponent.index()].life, 20);
}

#[test]
fn warhost_kicker_watches_later_creatures_and_steelcrusher_enlists_before_its_sacrifice() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let frenzy = put(&mut game, player, "Warhost's Frenzy", Zone::Hand);
    let steelcrusher = put(
        &mut game,
        player,
        "Yavimaya Steelcrusher",
        Zone::Battlefield,
    );
    let foe = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let artifact = put(&mut game, opponent, "Candy Trail", Zone::Battlefield);
    cast_kicker(&mut game, frenzy, true, None);
    settle(&mut game);
    assert_eq!(stats(&game, steelcrusher), (4, 2));
    assert_eq!(stats(&game, foe), (2, 2));
    let newcomer = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&game, newcomer), (2, 2));
    declare_attack(&mut game, steelcrusher);
    let enlist = Action::ChooseEnlist {
        contributor: Some(game.object_ref(newcomer)),
    };
    act(&mut game, enlist);
    settle(&mut game);
    assert_eq!(stats(&game, steelcrusher), (6, 2));
    begin_activation(&mut game, steelcrusher, 0, Some(Target::Card(artifact)));
    pay_if_needed(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(steelcrusher).zone, Zone::Graveyard);
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(newcomer)));
    settle(&mut game);
    assert_eq!(game.object_view(newcomer).zone, Zone::Graveyard);
    assert_eq!(game.hand_count(player), 2);
}

#[test]
fn yotia_tokens_actual_artifact_taps_and_optional_animation_follow_the_chapters() {
    let player = Player::P0;
    let opponent = player.other();
    for chapter in 1..=3 {
        let mut game = scenario(player);
        let saga = put(&mut game, player, "Yotia Declares War", Zone::Hand);
        let artifact = put(&mut game, player, "Candy Trail", Zone::Battlefield);
        let enemy = put(&mut game, opponent, "Aegis Turtle", Zone::Battlefield);
        read_ahead(&mut game, saga, chapter);
        match chapter {
            1 => {
                settle(&mut game);
                let thopter = game
                    .observe(player)
                    .objects
                    .into_iter()
                    .find(|row| {
                        row.zone == Zone::Battlefield && row.card == Card::from_catalogue_id(6980)
                    })
                    .unwrap();
                assert_eq!(thopter.name, "Ornithopter");
                assert_eq!((thopter.power, thopter.toughness), (0, 2));
                assert!(thopter.keywords.contains(Keywords::FLYING));
            }
            2 => {
                pass_pair(&mut game);
                assert!(game.state.stack.is_empty());
                let pick = pick_object(&game, artifact);
                act(&mut game, pick);
                act(&mut game, Action::FinishEffectChoice);
                assert!(game.object_view(artifact).tapped);
                choose_target(&mut game, Target::Card(enemy));
                settle(&mut game);
                assert_eq!(game.object_view(enemy).damage, 1);
            }
            3 => {
                choose_target(&mut game, Target::Card(artifact));
                settle(&mut game);
                assert_eq!(stats(&game, artifact), (4, 4));
                assert_eq!(game.current_kinds(artifact) & 17, 17);
            }
            _ => unreachable!(),
        }
    }
}
