use crate::support::*;
use rustmage_core::engine::ability_world::CharacteristicWorld;
use rustmage_core::{cards::*, engine::*};

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}
fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}
fn finish(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}
fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn until(g: &mut Game, action: Action) {
    for _ in 0..12 {
        if g.legal_actions().contains(&action) {
            act(g, action);
            return;
        }
        choose(g, |a| matches!(a, Action::Pass | Action::PutTrigger { .. }));
    }
    panic!("missing {action:?} in {:?}", g.state.pending);
}

#[test]
fn the_archer_and_skyturtle_channel_flying_removal_and_two_distinct_returns() {
    let p = Player::P1;
    let mut base = scenario(p);
    let grounded = put(&mut base, p, "Fang of Shigeki", Zone::Battlefield);
    let flying = put(&mut base, p.other(), "Shivan Dragon", Zone::Battlefield);
    let bounce = put(&mut base, p, "Colossal Skyturtle", Zone::Hand);
    let arch = put(&mut base, p, "Bamboo Grove Archer", Zone::Hand);
    let archived = put(&mut base, p, "Tamiyo's Safekeeping", Zone::Graveyard);
    for (card, ability, illegal, legal, zone) in [
        (arch, 0, grounded, flying, Zone::Graveyard),
        (bounce, 0, flying, archived, Zone::Hand),
        (bounce, 1, archived, grounded, Zone::Hand),
    ] {
        let mut g = base.clone();
        act(&mut g, activation(card, ability));
        reject(&mut g, target(illegal));
        act(&mut g, target(legal));
        finish(&mut g);
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        settle(&mut g);
        assert_eq!(g.object_view(legal).zone, zone);
    }
}

#[test]
fn preserver_channels_to_two_allies_and_tanuki_finds_a_tapped_basic() {
    let p = Player::P0;
    let mut g = scenario(p);
    let a = put(&mut g, p, "Jukai Preserver", Zone::Hand);
    let left = put(&mut g, p, "Fang of Shigeki", Zone::Battlefield);
    let right = put(&mut g, p, "Orochi Merge-Keeper", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    act(&mut g, activation(a, 0));
    reject(&mut g, target(enemy));
    act(&mut g, target(left));
    act(&mut g, target(right));
    finish(&mut g);
    settle(&mut g);
    for id in [left, right] {
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 1);
    }
    let tanuki = put(&mut g, p, "Greater Tanuki", Zone::Hand);
    let basic = put(&mut g, p, "Forest", Zone::Library);
    let nonbasic = put(&mut g, p, "Evolving Wilds", Zone::Library);
    act(&mut g, activation(tanuki, 0));
    finish(&mut g);
    pass_pair(&mut g);
    reject(&mut g, Action::ChooseSearch { card: nonbasic });
    act(&mut g, Action::ChooseSearch { card: basic });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert_eq!(g.object_view(basic).zone, Zone::Battlefield);
    assert!(g.object_view(basic).tapped);
}

#[test]
fn modified_merge_keeper_adds_double_green_and_rebuke_reads_its_current_power() {
    let p = Player::P1;
    let mut g = scenario(p);
    let snake = put(&mut g, p, "Orochi Merge-Keeper", Zone::Battlefield);
    let mana = Action::TapGrantedMana {
        card: snake,
        grantor: g.object_ref(snake),
        production: [0, 0, 0, 0, 2, 0],
    };
    reject(&mut g, mana.clone());
    g.add_counter(snake, CounterKind::PlusOne, 1);
    let mut tapped = g.clone();
    tapped.state.players[p.index()].mana = [0; 6];
    act(&mut tapped, mana);
    assert_eq!(tapped.state.players[p.index()].mana, [0, 0, 0, 0, 2, 0]);
    let spell = put(&mut g, p, "Master's Rebuke", Zone::Hand);
    let bear = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(bear));
    act(&mut g, target(snake));
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    act(&mut g, target(bear));
    finish(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(g.object_view(snake).damage, 0);
}

#[test]
fn merge_keeper_grants_double_green_to_marvin_while_its_exiled_card_lends_single_green() {
    let p = Player::P1;
    let mut game = scenario(p);
    let donor = put(&mut game, p, "Orochi Merge-Keeper", Zone::Battlefield);
    let marvin = put(&mut game, p, "Marvin, Murderous Mimic", Zone::Battlefield);
    let double = [0, 0, 0, 0, 2, 0];
    let is_double = |action: &Action| {
        matches!(action, Action::AnnounceInheritedMana { source, production, .. }
        if source.card == marvin && *production == double)
    };
    assert!(!game.legal_actions().iter().any(is_double));
    game.add_counter(donor, CounterKind::Charge, 1);
    game.state.players[p.index()].mana = [0; 6];
    choose(&mut game, is_double);
    finish(&mut game);
    assert_eq!(game.state.players[p.index()].mana, double);
    assert!(game.object_view(marvin).tapped);
    assert!(!game.object_view(donor).tapped);

    let cauldron = put(&mut game, p, "Agatha's Soul Cauldron", Zone::Battlefield);
    let recipient = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let exiled = put(&mut game, p, "Orochi Merge-Keeper", Zone::Graveyard);
    act(&mut game, activation(cauldron, 0));
    act(&mut game, target(exiled));
    finish(&mut game);
    pass_pair(&mut game);
    act(&mut game, target(recipient));
    finish(&mut game);
    settle(&mut game);
    let borrowed = game.observe(p).borrowed_abilities;
    assert_eq!(borrowed.len(), 1);
    let row = borrowed[0];
    assert_eq!(row.source, game.object_ref(recipient));
    assert_eq!(row.exiled, game.object_ref(exiled));
    let borrow = |production| Action::AnnounceBorrowedMana {
        card: recipient,
        exiled: row.exiled,
        ability: row.ability,
        counter_payment: Counters::default(),
        production,
    };
    reject(&mut game, borrow(double));
    act(&mut game, borrow([0, 0, 0, 0, 1, 0]));
    finish(&mut game);
    assert_eq!(game.state.players[p.index()].mana[4], 3);
}

#[test]
fn season_uses_both_independent_graveyard_groups_and_storyweave_marks_the_next_entrants() {
    let p = Player::P0;
    let mut g = scenario(p);
    let season = put(&mut g, p, "Season of Renewal", Zone::Hand);
    let bear = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let earth = put(&mut g, p, "Roaring Earth", Zone::Graveyard);
    act(&mut g, Action::AnnounceCast { card: season });
    act(&mut g, Action::ChooseMode { mode: 2 });
    act(&mut g, target(bear));
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    act(&mut g, target(earth));
    finish(&mut g);
    settle(&mut g);
    for moved in [bear, earth] {
        assert_eq!(g.object_view(moved).zone, Zone::Hand);
    }
    let story = put(&mut g, p, "Storyweave", Zone::Hand);
    let saga = put(
        &mut g,
        p,
        "The Dragon-Kami Reborn // Dragon-Kami's Egg",
        Zone::Battlefield,
    );
    g.state.objects[saga as usize].counters.lore = 2;
    act(&mut g, Action::AnnounceCast { card: story });
    act(&mut g, Action::ChooseMode { mode: 1 });
    act(&mut g, target(saga));
    finish(&mut g);
    settle(&mut g);
    assert!(g.is_transformed(saga));
    assert_eq!(g.counter_count(saga, CounterKind::PlusOne), 2);
}

#[test]
fn boseiju_chapter_one_finds_two_basic_forests_and_chapter_two_recovers_a_land() {
    let p = Player::P0;
    let mut g = scenario(p);
    let first = put(&mut g, p, "Forest", Zone::Library);
    let second = put(&mut g, p, "Forest", Zone::Library);
    let wrong = put(&mut g, p, "Island", Zone::Library);
    let saga = put(
        &mut g,
        p,
        "Boseiju Reaches Skyward // Branch of Boseiju",
        Zone::Hand,
    );
    cast(&mut g, saga, None);
    until(&mut g, Action::ChooseSearch { card: first });
    reject(&mut g, Action::ChooseSearch { card: wrong });
    act(&mut g, Action::ChooseSearch { card: second });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert_eq!(g.object_view(first).zone, Zone::Hand);
    assert_eq!(g.object_view(second).zone, Zone::Hand);
    let land = put(&mut g, p, "Evolving Wilds", Zone::Graveyard);
    g.begin_step(Step::Main1);
    g.prepare_triggers();
    until(&mut g, target(land));
    finish(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].library.last(), Some(&land));
}

#[test]
fn cuff_reconfigures_for_four_and_grants_its_carrier_stats_and_reach() {
    let p = Player::P1;
    let mut g = scenario(p);
    let cuff = put(&mut g, p, "Webspinner Cuff", Zone::Battlefield);
    let ally = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
    reject(&mut g, activation(cuff, 0));
    g.state.players[p.index()].mana[5] = 8;
    act(&mut g, activation(cuff, 0));
    reject(&mut g, target(foe));
    act(&mut g, target(ally));
    finish(&mut g);
    settle(&mut g);
    assert!(!g.is_creature(cuff));
    assert_eq!(stats(&g, ally), (3, 6));
    assert!(g.keywords(ally).contains(Keywords::REACH));
    act(&mut g, activation(cuff, 1));
    finish(&mut g);
    settle(&mut g);
    assert!(g.is_creature(cuff));
    assert_eq!(stats(&g, ally), (2, 2));
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
}

#[test]
fn hot_spring_moves_one_counter_once_and_satsuki_adds_lore_to_only_her_controllers_sagas() {
    let p = Player::P0;
    let mut g = scenario(p);
    let spring = put(&mut g, p, "Invigorating Hot Spring", Zone::Hand);
    cast(&mut g, spring, None);
    settle(&mut g);
    assert_eq!(g.counter_count(spring, CounterKind::PlusOne), 4);
    let satsuki = put(&mut g, p, "Satsuki, the Living Lore", Zone::Battlefield);
    let transfer = Action::AnnounceActivate {
        card: spring,
        ability: 0,
        counter_payment: Counters::of(CounterKind::PlusOne, 1),
    };
    act(&mut g, transfer.clone());
    act(&mut g, target(satsuki));
    finish(&mut g);
    settle(&mut g);
    assert_eq!(g.counter_count(spring, CounterKind::PlusOne), 3);
    assert_eq!(g.counter_count(satsuki, CounterKind::PlusOne), 1);
    assert!(g.keywords(satsuki).contains(Keywords::HASTE));
    reject(&mut g, transfer);
    let ours = put(
        &mut g,
        p,
        "Teachings of the Kirin // Kirin-Touched Orochi",
        Zone::Battlefield,
    );
    let theirs = put(
        &mut g,
        p.other(),
        "Teachings of the Kirin // Kirin-Touched Orochi",
        Zone::Battlefield,
    );
    act(&mut g, activation(satsuki, 0));
    finish(&mut g);
    settle(&mut g);
    assert_eq!(g.counter_count(ours, CounterKind::Lore), 1);
    assert_eq!(g.counter_count(theirs, CounterKind::Lore), 0);
}

#[test]
fn roaring_earth_animates_only_a_controlled_land_and_shigeki_returns_exactly_x_nonlegends() {
    let p = Player::P1;
    let mut base = scenario(p);
    let land = put(&mut base, p, "Forest", Zone::Battlefield);
    let enemy = put(&mut base, p.other(), "Forest", Zone::Battlefield);
    let roaring = put(&mut base, p, "Roaring Earth", Zone::Hand);
    let shigeki = put(&mut base, p, "Shigeki, Jukai Visionary", Zone::Hand);
    let legend = put(&mut base, p, "Satoru Umezawa", Zone::Graveyard);
    let forest = put(&mut base, p, "Forest", Zone::Graveyard);
    let spell = put(&mut base, p, "Season of Renewal", Zone::Graveyard);
    let mut g = base.clone();
    act(&mut g, activation(roaring, 0));
    act(&mut g, Action::ChooseX { value: 3 });
    reject(&mut g, target(enemy));
    act(&mut g, target(land));
    finish(&mut g);
    settle(&mut g);
    assert_eq!(g.counter_count(land, CounterKind::PlusOne), 3);
    assert_eq!(stats(&g, land), (3, 3));
    assert!(g.object_view(land).has_subtype("Spirit"));
    assert_eq!(g.object_view(land).colors, 16);
    assert!(g.keywords(land).contains(Keywords::HASTE));
    let mut g = base;
    act(&mut g, activation(shigeki, 1));
    act(&mut g, Action::ChooseX { value: 2 });
    reject(&mut g, target(legend));
    act(&mut g, target(forest));
    reject(&mut g, Action::FinishTargets);
    act(&mut g, target(spell));
    finish(&mut g);
    settle(&mut g);
    for id in [forest, spell] {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
    }
    assert_eq!(g.object_view(shigeki).zone, Zone::Graveyard);
}

#[test]
fn naturalist_and_mechanaut_reduce_only_their_own_kinds_and_artificer_funds_only_artifacts() {
    let p = Player::P0;
    let mut base = scenario(p);
    let artifact = put(&mut base, p, "Swiftfoot Boots", Zone::Hand);
    let aura = put(&mut base, p, "Roaring Earth", Zone::Hand);
    for (giver, cost, legal, illegal) in [
        ("Enthusiastic Mechanaut", [0, 0, 0, 0, 0, 1], artifact, aura),
        ("Jukai Naturalist", [0, 0, 0, 0, 1, 0], aura, artifact),
    ] {
        let mut g = base.clone();
        put(&mut g, p, giver, Zone::Battlefield);
        g.state.players[p.index()].mana = cost;
        assert!(
            g.legal_actions()
                .contains(&Action::AnnounceCast { card: legal })
        );
        reject(&mut g, Action::AnnounceCast { card: illegal });
    }
    let a = put(&mut base, p, "Automated Artificer", Zone::Battlefield);
    let bear = put(&mut base, p, "Bear Cub", Zone::Hand);
    base.state.players[p.index()].mana = [0, 0, 0, 0, 1, 0];
    assert!(base.legal_actions().iter().any(|action|matches!(action,Action::AnnounceMana{card,production,..}|Action::ActivateMana{card,production,..}if *card==a&&*production==[0,0,0,0,0,1])));
    assert!(
        base.legal_actions()
            .contains(&Action::AnnounceCast { card: artifact })
    );
    reject(&mut base, Action::AnnounceCast { card: bear });
}

#[test]
fn gloomshrieker_recovers_any_permanent_then_a_destroy_spell_exiles_its_exact_object() {
    let p = Player::P1;
    let mut g = scenario(p);
    let instant = put(&mut g, p, "Shock", Zone::Graveyard);
    let land = put(&mut g, p, "Forest", Zone::Graveyard);
    let source = put(&mut g, p, "Gloomshrieker", Zone::Hand);
    cast(&mut g, source, None);
    pass_pair(&mut g);
    reject(&mut g, target(instant));
    act(&mut g, target(land));
    finish(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Hand);
    let disenchant = put(&mut g, p, "Disenchant", Zone::Hand);
    cast(&mut g, disenchant, Some(Target::Card(source)));
    settle(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Exile);
}

#[test]
fn seasons_modes_create_separate_graveyard_events_and_do_not_move_the_same_card_twice() {
    let p = Player::P1;
    for same in [false, true] {
        let mut g = scenario(p);
        put(&mut g, p, "Ark of Hunger", Zone::Battlefield);
        let creature = put(&mut g, p, "Fang of Shigeki", Zone::Graveyard);
        let enchantment = if same {
            creature
        } else {
            put(&mut g, p, "Roaring Earth", Zone::Graveyard)
        };
        let spell = put(&mut g, p, "Season of Renewal", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: spell });
        act(&mut g, Action::ChooseMode { mode: 2 });
        act(&mut g, target(creature));
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        act(&mut g, target(enchantment));
        finish(&mut g);
        pass_pair(&mut g);
        while g
            .legal_actions()
            .iter()
            .any(|action| matches!(action, Action::PutTrigger { .. }))
        {
            choose(&mut g, |action| matches!(action, Action::PutTrigger { .. }));
        }
        let expected = if same { 1 } else { 2 };
        assert_eq!(g.state.stack.len(), expected);
        assert_eq!(g.object_view(creature).zone, Zone::Hand);
        assert_eq!(g.object_view(enchantment).zone, Zone::Hand);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, 20 + expected as i128);
        assert_eq!(
            g.state.players[p.other().index()].life,
            20 - expected as i128
        );
    }
}

#[path = "../support/vraska_self_death.rs"]
mod vraska_self_death;

#[test]
fn gloomshrieker_exiles_itself_as_vraskas_noncreature_treasure() {
    vraska_self_death::check("Gloomshrieker", "Tamiyo's Compleation");
}
