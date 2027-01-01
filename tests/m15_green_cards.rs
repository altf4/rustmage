//! M15 creature, search, sacrifice, copy and delayed return interactions.
use crate::support::*;
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand, Library};
use rustmage_core::{cards::*, engine::*};

fn field(g: &mut Game, name: &str) -> CardId {
    put(g, P, name, Battlefield)
}
fn spell(g: &mut Game, name: &str, target: Option<CardId>) -> CardId {
    let id = put(g, P, name, Hand);
    cast(g, id, target.map(Target::Card));
    id
}
fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn activate(card: CardId, ability: u16) -> Action {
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
        act(g, Action::FinishTargets)
    }
}
fn ability(g: &mut Game, card: CardId, index: u16, targets: &[CardId]) {
    act(g, activate(card, index));
    for &id in targets {
        act(g, target(id));
    }
    finish(g);
    pay(g)
}
fn additional(g: &Game, card: CardId) -> Action {
    Action::ChooseAdditionalCost {
        object: g.object_ref(card),
    }
}
fn choose_cost(g: &mut Game, card: CardId) {
    if matches!(g.state.pending, Pending::CastCosts { .. }) {
        choose(g, |a| matches!(a, Action::ChooseCastCost { .. }));
    }
    let choice = additional(g, card);
    act(g, choice);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}
fn cleanup(g: &mut Game) {
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
}
fn upkeep(g: &mut Game, p: Player) {
    g.state.active = p;
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
}
fn tokens(g: &Game) -> Vec<CardId> {
    g.controlled_token_ids(P).collect()
}
fn mana(g: &mut Game) {
    g.state.players[0].mana = [8; 6];
}
fn fork(g: &mut Game, action: Action) {
    let before = g.snapshot();
    let mut indexed = scenario(Q);
    indexed.restore(&before).unwrap();
    let ix = g.legal_actions().iter().position(|a| *a == action).unwrap();
    indexed
        .apply_index(indexed.actor().unwrap(), indexed.revision(), ix)
        .unwrap();
    act(g, action);
    assert_eq!(g.snapshot(), indexed.snapshot());
    indexed.restore(&before).unwrap();
    assert_eq!(indexed.snapshot(), before);
}

#[test]
fn aetherspouts_owners_choose_destinations_even_for_a_stolen_attacker() {
    let mut g = scenario(P);
    let [a, b, c] = ["Bear Cub", "Runeclaw Bear", "Hill Giant"].map(|n| field(&mut g, n));
    let stolen = put(&mut g, Q, "Serra Angel", Battlefield);
    g.change_controller(g.object_ref(stolen), P);
    let idle = field(&mut g, "Air Elemental");
    g.state.step = Step::Attackers;
    for card in [stolen, a, b, c] {
        g.state.attackers.push(Attacker {
            card,
            defender: Some(CombatDefender::Player(Q)),
            blocked: false,
        });
    }
    spell(&mut g, "Aetherspouts", None);
    passes(&mut g);
    use LibraryDestination::{Bottom, Top};
    let action = |object, destination| Action::ChooseLibraryDestination {
        object,
        destination,
    };
    for (actor, card, place) in [(P, a, Top), (P, b, Bottom), (P, c, Top), (Q, stolen, Top)] {
        assert_eq!(g.actor(), Some(actor));
        let object = g.object_ref(card);
        fork(&mut g, action(object, place));
    }
    assert!(g.observe(Q).target_library.is_none());
    let public = g.observe(Q).last_attacker_placements;
    assert_eq!(public.len(), 4);
    let object = g.object_ref(c);
    fork(&mut g, action(object, Top));
    settle(&mut g);
    assert_eq!(g.top_library_card(P), Some(c));
    assert_eq!(g.state.players[0].library.first(), Some(&b));
    assert_eq!(g.top_library_card(Q), Some(stolen));
    assert_eq!(g.public_library_top(P), None);
    assert_eq!(g.observe(Q).last_attacker_placements, public);
    assert!(g.on_battlefield(idle));
    assert!(g.state.attackers.is_empty());
}

#[test]
fn mercurial_pretender_requires_a_friendly_blueprint_and_keeps_the_extra_ability() {
    let mut g = scenario(P);
    let friendly = field(&mut g, "Shivan Dragon");
    let opposing = put(&mut g, Q, "Bear Cub", Battlefield);
    let copy = spell(&mut g, "Mercurial Pretender", None);
    passes(&mut g);
    let object = Some(g.object_ref(opposing));
    reject(&mut g, Action::ChooseEntryCopy { object });
    let mut declined = g.clone();
    act(&mut declined, Action::ChooseEntryCopy { object: None });
    settle(&mut declined);
    assert_eq!(declined.object_view(copy).zone, Graveyard);
    let object = Some(g.object_ref(friendly));
    fork(&mut g, Action::ChooseEntryCopy { object });
    settle(&mut g);
    assert_eq!(stats(&g, copy), (5, 5));
    assert!(g.keywords(copy).contains(Keywords::FLYING));
    ability(&mut g, copy, 0, &[]);
    settle(&mut g);
    assert_eq!(stats(&g, copy), (6, 5));
    let source = g.object_ref(copy);
    let bounce = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a,Action::AnnounceInheritedAbility{source:s,..}if *s==source))
        .unwrap();
    g.state.players[0].mana = [0, 1, 0, 0, 0, 3];
    reject(&mut g, bounce.clone());
    g.state.players[0].mana = [0, 2, 0, 0, 0, 2];
    fork(&mut g, bounce);
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    settle(&mut g);
    assert_eq!(g.object_view(copy).zone, Hand);
    assert_eq!(
        g.object_view(copy).card,
        Card::from_name("Mercurial Pretender").unwrap()
    );
    assert!(g.on_battlefield(friendly));
}

#[test]
fn jalira_pays_another_creature_and_skips_legends_before_randomly_bottoming_the_rest() {
    let mut g = scenario(P);
    let source = field(&mut g, "Jalira, Master Polymorphist");
    let cost = field(&mut g, "Bear Cub");
    let under = put(&mut g, P, "Island", Library);
    let arrival = put(&mut g, P, "Necrogen Scudder", Library);
    let legend = put(&mut g, P, "Yisan, the Wanderer Bard", Library);
    let other = put(&mut g, P, "Shock", Library);
    act(&mut g, activate(source, 0));
    let forbidden = additional(&g, source);
    reject(&mut g, forbidden);
    choose_cost(&mut g, cost);
    assert_eq!(g.object_view(cost).zone, Graveyard);
    assert!(g.object_view(source).tapped);
    act(&mut g, Action::Pass);
    fork(&mut g, Action::Pass);
    assert!(g.on_battlefield(arrival));
    assert!(g.keywords(arrival).contains(Keywords::FLYING));
    assert_eq!(g.top_library_card(P), Some(under));
    for card in [legend, other] {
        assert!(g.state.players[0].library[..2].contains(&card));
    }
    assert!(g.observe(Q).zone_reveals.len() >= 3);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 17);
}

#[test]
fn blood_host_requires_another_creature_and_uses_the_sacrifices_last_power_for_lifes_legacy() {
    let mut g = scenario(P);
    let host = field(&mut g, "Blood Host");
    reject(&mut g, activate(host, 0));
    let bear = field(&mut g, "Bear Cub");
    act(&mut g, activate(host, 0));
    let own = additional(&g, host);
    reject(&mut g, own);
    choose_cost(&mut g, bear);
    assert_eq!(g.object_view(bear).zone, Graveyard);
    assert_eq!(g.state.players[0].life, 20);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 22);
    assert_eq!(g.counter_count(host, CounterKind::PlusOne), 1);
    assert_eq!(stats(&g, host), (4, 4));
    let card = put(&mut g, P, "Life's Legacy", Hand);
    act(&mut g, Action::AnnounceCast { card });
    choose_cost(&mut g, host);
    assert_eq!(g.object_view(host).zone, Graveyard);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 4);
}

#[test]
fn sadist_spends_life_and_then_exactly_the_announced_counters_for_damage() {
    let mut g = scenario(P);
    let source = field(&mut g, "Cruel Sadist");
    let victim = put(&mut g, Q, "Hill Giant", Battlefield);
    ability(&mut g, source, 0, &[]);
    assert!(g.object_view(source).tapped);
    assert_eq!(g.state.players[0].life, 19);
    settle(&mut g);
    assert_eq!(stats(&g, source), (2, 2));
    g.add_counter(source, CounterKind::PlusOne, 2);
    g.state.objects[source as usize].tapped = false;
    act(&mut g, activate(source, 1));
    reject(&mut g, Action::ChooseSourceCounterAmount { amount: 4 });
    for amount in [0, 2, 3] {
        let mut branch = g.clone();
        fork(&mut branch, Action::ChooseSourceCounterAmount { amount });
        act(&mut branch, target(victim));
        finish(&mut branch);
        pay(&mut branch);
        assert_eq!(
            stats(&branch, source),
            (4 - i128::from(amount), 4 - i128::from(amount))
        );
        assert!(branch.object_view(source).tapped);
        settle(&mut branch);
        if amount == 3 {
            assert_eq!(branch.object_view(victim).zone, Graveyard);
        } else {
            assert_eq!(branch.object_view(victim).damage, i128::from(amount));
        }
    }
}

#[test]
fn ulcerate_only_loses_life_for_a_legal_target_and_expires_at_cleanup() {
    let mut g = scenario(P);
    let dragon = put(&mut g, Q, "Shivan Dragon", Battlefield);
    spell(&mut g, "Ulcerate", Some(dragon));
    let mut stale = g.clone();
    stale.move_object(dragon, Exile);
    stale.move_object(dragon, Battlefield);
    settle(&mut stale);
    assert_eq!(stale.state.players[0].life, 20);
    assert_eq!(stats(&stale, dragon), (5, 5));
    settle(&mut g);
    assert_eq!(stats(&g, dragon), (2, 2));
    assert_eq!(g.state.players[0].life, 17);
    cleanup(&mut g);
    assert_eq!(stats(&g, dragon), (5, 5));
}

#[test]
fn maggot_exiles_an_opposing_creature_and_measures_its_toughness() {
    let mut g = scenario(P);
    let victim = put(&mut g, Q, "Air Elemental", Graveyard);
    let invalid = put(&mut g, P, "Forest", Graveyard);
    let body = spell(&mut g, "Rotfeaster Maggot", None);
    passes(&mut g);
    reject(&mut g, target(invalid));
    act(&mut g, target(victim));
    finish(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, body), (3, 5));
    assert_eq!(g.object_view(victim).zone, Exile);
    assert_eq!(g.state.players[0].life, 24);
    assert_eq!(g.state.players[1].life, 20);
}

#[test]
fn opposing_search_costs_a_creature_and_ten_life_even_on_a_failed_find() {
    let mut g = scenario(P);
    let demon = put(&mut g, Q, "Ob Nixilis, Unshackled", Battlefield);
    assert!(
        g.keywords(demon)
            .contains(Keywords::FLYING | Keywords::TRAMPLE)
    );
    let chosen = field(&mut g, "Bear Cub");
    let other = field(&mut g, "Hill Giant");
    spell(&mut g, "Rampant Growth", None);
    passes(&mut g);
    act(&mut g, Action::FinishSearch);
    assert_eq!(g.state.stack.len(), 1);
    passes(&mut g);
    assert_eq!(g.actor(), Some(P));
    let object = g.object_ref(demon);
    reject(&mut g, Action::Sacrifice { object });
    let object = g.object_ref(chosen);
    fork(&mut g, Action::Sacrifice { object });
    assert_eq!(g.state.players[0].life, 10);
    assert_eq!(g.object_view(chosen).zone, Graveyard);
    assert!(g.on_battlefield(other));
    settle(&mut g);
    assert_eq!(stats(&g, demon), (5, 5));
    assert_eq!(g.state.players[1].life, 20);
}

#[test]
fn regeneration_shields_save_the_ape_and_necrobites_exact_target_only_once() {
    let mut g = scenario(P);
    let ape = field(&mut g, "Ancient Silverback");
    let bear = field(&mut g, "Bear Cub");
    ability(&mut g, ape, 0, &[]);
    settle(&mut g);
    spell(&mut g, "Necrobite", Some(bear));
    settle(&mut g);
    assert!(g.keywords(bear).contains(Keywords::DEATHTOUCH));
    for card in [ape, bear] {
        spell(&mut g, "Murder", Some(card));
        settle(&mut g);
        assert!(g.on_battlefield(card));
        assert!(g.object_view(card).tapped);
        assert_eq!(g.object_view(card).damage, 0);
    }
    mana(&mut g);
    spell(&mut g, "Murder", Some(ape));
    settle(&mut g);
    assert_eq!(g.object_view(ape).zone, Graveyard);
    cleanup(&mut g);
    assert!(!g.keywords(bear).contains(Keywords::DEATHTOUCH));
}

#[test]
fn back_to_nature_destroys_enchantments_on_both_sides_without_hitting_ordinary_artifacts() {
    let mut g = scenario(P);
    let ours = field(&mut g, "Glorious Anthem");
    let theirs = put(&mut g, Q, "Fear of Immobility", Battlefield);
    let other = put(&mut g, Q, "Mind Stone", Battlefield);
    let body = field(&mut g, "Bear Cub");
    assert_eq!(stats(&g, body), (3, 3));
    spell(&mut g, "Back to Nature", None);
    settle(&mut g);
    for card in [ours, theirs] {
        assert_eq!(g.object_view(card).zone, Graveyard);
    }
    assert!(g.on_battlefield(other));
    assert_eq!(stats(&g, body), (2, 2));
}

#[test]
fn hornets_count_the_lethal_damage_and_queen_contributes_four_matching_insects() {
    let mut g = scenario(P);
    let nest = field(&mut g, "Hornet Nest");
    assert!(g.keywords(nest).contains(Keywords::DEFENDER));
    spell(&mut g, "Lightning Bolt", Some(nest));
    settle(&mut g);
    assert_eq!(g.object_view(nest).zone, Graveyard);
    assert_eq!(tokens(&g).len(), 3);
    let queen = spell(&mut g, "Hornet Queen", None);
    settle(&mut g);
    let swarm = tokens(&g);
    assert_eq!(swarm.len(), 7);
    assert_eq!(stats(&g, queen), (2, 2));
    for id in swarm.into_iter().chain([queen]) {
        assert!(g.has_subtype(id, "Insect"));
        assert!(
            g.keywords(id)
                .contains(Keywords::FLYING | Keywords::DEATHTOUCH)
        );
        if id != queen {
            assert_eq!(stats(&g, id), (1, 1));
        }
    }
}

#[test]
fn twingrove_and_its_token_count_forests_for_their_own_controllers_in_real_time() {
    let mut g = scenario(P);
    let [forest, _] = [(); 2].map(|_| field(&mut g, "Forest"));
    field(&mut g, "Plains");
    put(&mut g, Q, "Forest", Battlefield);
    let tree = spell(&mut g, "Kalonian Twingrove", None);
    settle(&mut g);
    let [token] = tokens(&g)[..] else {
        panic!("one Treefolk Warrior expected")
    };
    for id in [tree, token] {
        assert_eq!(stats(&g, id), (2, 2));
        assert!(g.has_subtype(id, "Treefolk") && g.has_subtype(id, "Warrior"));
    }
    g.change_controller(g.object_ref(token), Q);
    assert_eq!(stats(&g, token), (1, 1));
    g.move_object(forest, Graveyard);
    field(&mut g, "Forest");
    field(&mut g, "Forest");
    assert_eq!(stats(&g, token), (1, 1));
    assert_eq!(stats(&g, tree), (3, 3));
    g.move_object(tree, Graveyard);
    assert_eq!(stats(&g, tree), (3, 3));
}

#[test]
fn sunlight_and_paragon_grants_exclude_the_source_and_track_different_recipients() {
    let mut g = scenario(P);
    let elf = field(&mut g, "Sunblade Elf");
    assert_eq!(stats(&g, elf), (1, 1));
    let plains = field(&mut g, "Plains");
    let paragon = field(&mut g, "Paragon of Eternal Wilds");
    let other = field(&mut g, "Hill Giant");
    let enemy = put(&mut g, Q, "Bear Cub", Battlefield);
    assert_eq!(stats(&g, elf), (3, 3));
    assert_eq!(stats(&g, paragon), (2, 2));
    assert_eq!(stats(&g, other), (3, 3));
    assert_eq!(stats(&g, enemy), (2, 2));
    act(&mut g, activate(paragon, 0));
    for id in [paragon, other, enemy] {
        reject(&mut g, target(id));
    }
    act(&mut g, target(elf));
    finish(&mut g);
    pay(&mut g);
    settle(&mut g);
    assert!(g.keywords(elf).contains(Keywords::TRAMPLE));
    ability(&mut g, elf, 0, &[]);
    settle(&mut g);
    assert_eq!(stats(&g, elf), (4, 4));
    assert_eq!(stats(&g, other), (4, 4));
    assert_eq!(stats(&g, paragon), (3, 3));
    assert_eq!(stats(&g, enemy), (2, 2));
    let later = field(&mut g, "Bear Cub");
    assert_eq!(stats(&g, later), (3, 3));
    g.move_object(plains, Graveyard);
    assert_eq!(stats(&g, elf), (3, 3));
    cleanup(&mut g);
    assert_eq!(stats(&g, elf), (2, 2));
    assert!(!g.keywords(elf).contains(Keywords::TRAMPLE));
}

#[test]
fn soul_creates_the_same_beast_from_battlefield_and_graveyard_and_exiles_as_cost() {
    let mut g = scenario(P);
    let soul = field(&mut g, "Soul of Zendikar");
    assert_eq!(stats(&g, soul), (6, 6));
    assert!(g.keywords(soul).contains(Keywords::REACH));
    reject(&mut g, activate(soul, 1));
    ability(&mut g, soul, 0, &[]);
    settle(&mut g);
    let first = tokens(&g)[0];
    g.move_object(soul, Graveyard);
    reject(&mut g, activate(soul, 0));
    ability(&mut g, soul, 1, &[]);
    assert_eq!(g.object_view(soul).zone, Exile);
    assert_eq!(tokens(&g), [first]);
    settle(&mut g);
    assert_eq!(tokens(&g).len(), 2);
    for card in tokens(&g) {
        assert_eq!(g.object_view(card).card, g.object_view(first).card);
        assert_eq!(stats(&g, card), (3, 3));
        assert!(g.has_subtype(card, "Beast"));
    }
}

#[test]
fn wall_of_mulch_can_sacrifice_another_wall_or_itself_but_no_other_creature() {
    let mut g = scenario(P);
    let wall = field(&mut g, "Wall of Mulch");
    let other = field(&mut g, "Fog Bank");
    let bear = field(&mut g, "Bear Cub");
    assert!(g.keywords(wall).contains(Keywords::DEFENDER));
    for id in [other, wall] {
        act(&mut g, activate(wall, 0));
        let invalid = additional(&g, bear);
        reject(&mut g, invalid);
        choose_cost(&mut g, id);
        assert_eq!(g.object_view(id).zone, Graveyard);
        settle(&mut g);
    }
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
    assert!(g.on_battlefield(bear));
}

#[test]
fn phytotitan_returns_tapped_to_its_owner_even_when_an_opponent_controlled_its_death() {
    let mut g = scenario(P);
    let titan = put(&mut g, Q, "Phytotitan", Battlefield);
    g.change_controller(g.object_ref(titan), P);
    spell(&mut g, "Shock", Some(titan));
    settle(&mut g);
    upkeep(&mut g, P);
    assert!(g.state.stack.is_empty());
    assert_eq!(g.object_view(titan).zone, Graveyard);
    upkeep(&mut g, Q);
    assert_eq!(g.state.stack.last().unwrap().controller, P);
    settle(&mut g);
    assert_eq!(g.object_view(titan).controller, Q);
    assert!(g.object_view(titan).tapped);
    assert_eq!(stats(&g, titan), (7, 2));
}

#[test]
fn restock_checks_both_graveyard_objects_and_exiles_only_on_resolution() {
    let mut g = scenario(P);
    let a = put(&mut g, P, "Bear Cub", Graveyard);
    let b = put(&mut g, P, "Shock", Graveyard);
    let their = put(&mut g, Q, "Forest", Graveyard);
    let card = put(&mut g, P, "Restock", Hand);
    act(&mut g, Action::AnnounceCast { card });
    act(&mut g, target(a));
    for id in [a, their] {
        reject(&mut g, target(id));
    }
    act(&mut g, target(b));
    finish(&mut g);
    pay(&mut g);
    for removed in [0, 1, 2] {
        let mut branch = g.clone();
        for id in [a, b].into_iter().take(removed) {
            branch.move_object(id, Exile);
        }
        settle(&mut branch);
        assert_eq!(
            branch.object_view(card).zone,
            if removed == 2 { Graveyard } else { Exile }
        );
        for (i, id) in [a, b].into_iter().enumerate() {
            assert_eq!(
                branch.object_view(id).zone,
                if i < removed { Exile } else { Hand }
            );
        }
    }
}

#[test]
fn primadox_must_return_a_controlled_creature_and_can_return_itself() {
    let mut g = scenario(P);
    let beast = field(&mut g, "Roaring Primadox");
    let land = field(&mut g, "Forest");
    let borrowed = put(&mut g, Q, "Bear Cub", Battlefield);
    let enemy = put(&mut g, Q, "Grizzly Bears", Battlefield);
    g.change_controller(g.object_ref(borrowed), P);
    upkeep(&mut g, Q);
    assert!(g.state.stack.is_empty());
    upkeep(&mut g, P);
    passes(&mut g);
    reject(&mut g, Action::FinishEffectChoice);
    for card in [land, enemy] {
        let object = g.object_ref(card);
        reject(&mut g, Action::ChooseEffectObject { object });
    }
    for card in [beast, borrowed] {
        let mut branch = g.clone();
        let object = branch.object_ref(card);
        act(&mut branch, Action::ChooseEffectObject { object });
        settle(&mut branch);
        assert_eq!(branch.object_view(card).zone, Hand);
        assert_eq!(
            branch.object_view(card).owner,
            if card == beast { P } else { Q }
        );
    }
}

#[test]
fn nissa_animates_one_land_permanently_or_untaps_up_to_four_forests_including_opposing_ones() {
    let mut g = scenario(P);
    let nissa = spell(&mut g, "Nissa, Worldwaker", None);
    settle(&mut g);
    assert_eq!(g.counter_count(nissa, CounterKind::Loyalty), 3);
    let land = field(&mut g, "Island");
    let other = put(&mut g, Q, "Forest", Battlefield);
    let [a, b, c, d] = [(); 4].map(|_| field(&mut g, "Forest"));
    for id in [a, b, c, d, other, land] {
        g.state.objects[id as usize].tapped = true;
    }
    let mut first = g.clone();
    act(&mut first, activate(nissa, 0));
    reject(&mut first, target(other));
    act(&mut first, target(land));
    finish(&mut first);
    pay(&mut first);
    settle(&mut first);
    assert_eq!(first.counter_count(nissa, CounterKind::Loyalty), 4);
    cleanup(&mut first);
    assert!(first.object_view(land).tapped);
    assert!(first.has_subtype(land, "Island") && first.has_subtype(land, "Elemental"));
    assert!(first.keywords(land).contains(Keywords::TRAMPLE));
    assert_eq!(stats(&first, land), (4, 4));
    act(&mut g, activate(nissa, 1));
    reject(&mut g, target(land));
    let mut none = g.clone();
    act(&mut none, Action::FinishTargets);
    pay(&mut none);
    settle(&mut none);
    assert_eq!(none.counter_count(nissa, CounterKind::Loyalty), 4);
    assert!(none.object_view(a).tapped);
    for id in [a, b, c, other] {
        act(&mut g, target(id));
    }
    reject(&mut g, target(d));
    finish(&mut g);
    pay(&mut g);
    settle(&mut g);
    for id in [a, b, c, other] {
        assert!(!g.object_view(id).tapped);
    }
    assert!(g.object_view(d).tapped && g.object_view(land).tapped);
    assert_eq!(g.counter_count(nissa, CounterKind::Loyalty), 4);
}

#[test]
fn nissa_ultimate_animates_only_successful_basic_entries_after_losing_the_source() {
    let mut g = scenario(P);
    let nissa = field(&mut g, "Nissa, Worldwaker");
    g.add_counter(nissa, CounterKind::Loyalty, 7);
    let old = field(&mut g, "Forest");
    let lands = ["Mountain", "Swamp", "Island", "Plains"].map(|n| put(&mut g, P, n, Library));
    let nonbasic = put(&mut g, P, "Evolving Wilds", Library);
    ability(&mut g, nissa, 2, &[]);
    assert_eq!(g.object_view(nissa).zone, Graveyard);
    passes(&mut g);
    assert!(g.observe(Q).search_choice.is_none());
    reject(&mut g, Action::ChooseSearch { card: nonbasic });
    for card in lands {
        act(&mut g, Action::ChooseSearch { card });
    }
    with_prevented_zone_move(g.object_ref(lands[2]), || {
        fork(&mut g, Action::FinishSearch)
    });
    settle(&mut g);
    assert_eq!(g.object_view(lands[2]).zone, Library);
    assert!(!g.is_creature(old));
    for id in [lands[0], lands[1], lands[3]] {
        let v = g.object_view(id);
        assert!(v.has_subtype("Elemental") && v.keywords.contains(Keywords::TRAMPLE));
        assert!(!v.tapped && !v.keywords.contains(Keywords::HASTE));
        assert!(g.state.objects[id as usize].summoning_sick);
        assert_eq!(v.kinds, LAND_KIND | CREATURE_KIND);
        assert_eq!(stats(&g, id), (4, 4));
    }
    cleanup(&mut g);
    assert_eq!(stats(&g, lands[1]), (4, 4));
}

#[test]
fn yisan_pays_the_verse_before_resolution_and_requires_exact_mana_value() {
    let mut g = scenario(P);
    let bard = field(&mut g, "Yisan, the Wanderer Bard");
    let [elf, bear, giant] =
        ["Llanowar Elves", "Bear Cub", "Hill Giant"].map(|n| put(&mut g, P, n, Library));
    ability(&mut g, bard, 0, &[]);
    assert_eq!(g.counter_count(bard, CounterKind::Verse), 1);
    assert!(g.object_view(bard).tapped);
    let mut one = g.clone();
    passes(&mut one);
    reject(&mut one, Action::ChooseSearch { card: bear });
    act(&mut one, Action::ChooseSearch { card: elf });
    act(&mut one, Action::FinishSearch);
    settle(&mut one);
    assert!(one.on_battlefield(elf));
    g.add_counter(bard, CounterKind::Verse, 1);
    g.move_object(bard, Graveyard);
    passes(&mut g);
    for card in [giant, elf] {
        reject(&mut g, Action::ChooseSearch { card });
    }
    act(&mut g, Action::ChooseSearch { card: bear });
    act(&mut g, Action::FinishSearch);
    settle(&mut g);
    assert!(g.on_battlefield(bear));
}

#[test]
fn genesis_hydra_uses_the_original_x_and_reveals_an_aura_before_it_enters() {
    let mut g = scenario(P);
    let ally = field(&mut g, "Bear Cub");
    let expensive = put(&mut g, P, "Shivan Dragon", Library);
    let land = put(&mut g, P, "Forest", Library);
    let aura = put(&mut g, P, "Holy Strength", Library);
    let hydra = put(&mut g, P, "Genesis Hydra", Hand);
    act(&mut g, Action::AnnounceCast { card: hydra });
    act(&mut g, Action::ChooseX { value: 3 });
    pay(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    passes(&mut g);
    let public = g.observe(Q).library_selection.unwrap();
    assert_eq!(public.remaining.len(), 3);
    assert_eq!(g.object_view(hydra).zone, Zone::Stack);
    for card in [expensive, land] {
        reject(&mut g, Action::SelectLibrary { card });
    }
    let mut none = g.clone();
    act(&mut none, Action::FinishLibrarySelection);
    settle(&mut none);
    assert_eq!(none.object_view(aura).zone, Library);
    act(&mut g, Action::SelectLibrary { card: aura });
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(&mut g, Action::FinishLibrarySelection);
    }
    let object = g.object_ref(hydra);
    reject(&mut g, Action::ChooseAuraAttachment { object });
    let object = g.object_ref(ally);
    fork(&mut g, Action::ChooseAuraAttachment { object });
    assert_eq!(stats(&g, ally), (3, 4));
    assert_eq!(g.object_view(hydra).zone, Zone::Stack);
    settle(&mut g);
    assert_eq!(g.counter_count(hydra, CounterKind::PlusOne), 3);
    assert_eq!(stats(&g, hydra), (3, 3));
}

fn convoke(g: &mut Game, card: CardId, x: Option<u32>, donors: &[CardId]) {
    act(g, Action::AnnounceCast { card });
    if let Some(value) = x {
        act(g, Action::ChooseX { value });
    }
    act(g, Action::BeginConvoke);
    for &id in donors {
        let object = g.object_ref(id);
        act(
            g,
            Action::ChooseConvoker {
                object,
                contribution: ConvokeContribution::Green,
            },
        );
    }
    pay(g);
    for &id in donors {
        assert!(g.object_view(id).tapped);
    }
}

#[test]
fn chord_pays_all_green_symbols_with_creatures_then_searches_up_to_x() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Chord of Calling", Hand);
    let donors = [(); 3].map(|_| field(&mut g, "Bear Cub"));
    let [small, exact, large] =
        ["Llanowar Elves", "Bear Cub", "Hill Giant"].map(|n| put(&mut g, P, n, Library));
    let wrong = put(&mut g, P, "Shock", Library);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    convoke(&mut g, card, Some(2), &donors);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    passes(&mut g);
    assert!(g.observe(Q).search_choice.is_none());
    for card in [large, wrong] {
        reject(&mut g, Action::ChooseSearch { card });
    }
    for card in [small, exact] {
        let mut branch = g.clone();
        act(&mut branch, Action::ChooseSearch { card });
        act(&mut branch, Action::FinishSearch);
        settle(&mut branch);
        assert!(branch.on_battlefield(card));
        assert!(!branch.object_view(card).tapped);
    }
}

#[test]
fn expedition_finds_zero_to_two_basics_tapped_and_overwhelm_freezes_the_team() {
    let mut g = scenario(P);
    let bear = field(&mut g, "Bear Cub");
    let card = put(&mut g, P, "Nissa's Expedition", Hand);
    let [a, b, c] = ["Swamp", "Forest", "Plains"].map(|n| put(&mut g, P, n, Library));
    let wrong = put(&mut g, P, "Evolving Wilds", Library);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 4];
    convoke(&mut g, card, None, &[bear]);
    passes(&mut g);
    let mut none = g.clone();
    act(&mut none, Action::FinishSearch);
    settle(&mut none);
    assert_eq!(none.object_view(a).zone, Library);
    reject(&mut g, Action::ChooseSearch { card: wrong });
    for card in [a, b] {
        act(&mut g, Action::ChooseSearch { card });
    }
    reject(&mut g, Action::ChooseSearch { card: c });
    act(&mut g, Action::FinishSearch);
    settle(&mut g);
    for id in [a, b] {
        assert!(g.on_battlefield(id) && g.object_view(id).tapped);
    }
    let second = field(&mut g, "Grizzly Bears");
    let foe = put(&mut g, Q, "Bear Cub", Battlefield);
    let card = put(&mut g, P, "Overwhelm", Hand);
    g.state.players[0].mana = [0, 0, 0, 0, 1, 5];
    convoke(&mut g, card, None, &[second]);
    settle(&mut g);
    let late = field(&mut g, "Bear Cub");
    for id in [bear, second] {
        assert_eq!(stats(&g, id), (5, 5));
    }
    for id in [late, foe] {
        assert_eq!(stats(&g, id), (2, 2));
    }
    cleanup(&mut g);
    assert_eq!(stats(&g, bear), (2, 2));
}

#[test]
fn feral_creates_three_beasts_and_each_packleader_trigger_can_be_declined() {
    let mut g = scenario(P);
    let leader = spell(&mut g, "Garruk's Packleader", None);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    let card = put(&mut g, P, "Feral Incarnation", Hand);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 8];
    convoke(&mut g, card, None, &[leader]);
    passes(&mut g);
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    assert_eq!(tokens(&g).len(), 3);
    for beast in tokens(&g) {
        assert_eq!(stats(&g, beast), (3, 3));
        assert!(g.has_subtype(beast, "Beast"));
    }
    assert_eq!(g.state.stack.len(), 3);
    for accept in [true, false, true] {
        passes(&mut g);
        act(&mut g, Action::ChooseOptional { accept });
    }
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
}

#[test]
fn shamans_draw_grows_skulker_and_death_uses_all_counters_to_make_islandwalking_squids() {
    let mut g = scenario(P);
    let horror = field(&mut g, "Chasm Skulker");
    let shaman = spell(&mut g, "Shaman of Spring", None);
    settle(&mut g);
    assert_eq!(stats(&g, shaman), (2, 2));
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(g.counter_count(horror, CounterKind::PlusOne), 1);
    spell(&mut g, "Divination", None);
    passes(&mut g);
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    settle(&mut g);
    assert_eq!(stats(&g, horror), (4, 4));
    g.add_counter(horror, CounterKind::PlusOne, 1);
    spell(&mut g, "Murder", Some(horror));
    settle(&mut g);
    let swarm = tokens(&g);
    assert_eq!(swarm.len(), 4);
    for id in swarm {
        assert!(g.has_subtype(id, "Squid"));
        assert_eq!(g.object_view(id).card, Card::from_catalogue_id(15991));
        assert_eq!(stats(&g, id), (1, 1));
    }
}

#[test]
fn coral_barrier_squid_can_attack_through_stormtide_and_checks_land_types_at_blocks() {
    let mut g = scenario(P);
    let barrier = spell(&mut g, "Coral Barrier", None);
    settle(&mut g);
    assert!(g.keywords(barrier).contains(Keywords::DEFENDER));
    let attacker = tokens(&g)[0];
    g.state.objects[attacker as usize].summoning_sick = false;
    let dragon = field(&mut g, "Stormtide Leviathan");
    let blocker = put(&mut g, Q, "Bear Cub", Battlefield);
    let forest = put(&mut g, Q, "Forest", Battlefield);
    assert!(g.has_subtype(forest, "Island"));
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    reject(&mut g, Action::Attack { card: barrier });
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    let mut removed = g.clone();
    removed.move_object(dragon, Graveyard);
    assert!(!removed.has_subtype(forest, "Island"));
    passes(&mut g);
    passes(&mut removed);
    reject(&mut g, Action::Block { attacker, blocker });
    act(&mut removed, Action::Block { attacker, blocker });
}

#[test]
fn rhino_allows_just_one_blocker_and_courage_can_be_convoked_after_the_block() {
    let mut g = scenario(P);
    let attacker = field(&mut g, "Charging Rhino");
    let donor = field(&mut g, "Bear Cub");
    let [first, second] = [(); 2].map(|_| put(&mut g, Q, "Hill Giant", Battlefield));
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    passes(&mut g);
    act(
        &mut g,
        Action::Block {
            attacker,
            blocker: first,
        },
    );
    reject(
        &mut g,
        Action::Block {
            attacker,
            blocker: second,
        },
    );
    act(&mut g, Action::FinishBlockers);
    let card = put(&mut g, P, "Gather Courage", Hand);
    g.state.players[0].mana = [0; 6];
    act(&mut g, Action::AnnounceCast { card });
    act(&mut g, target(attacker));
    finish(&mut g);
    act(&mut g, Action::BeginConvoke);
    let object = g.object_ref(donor);
    act(
        &mut g,
        Action::ChooseConvoker {
            object,
            contribution: ConvokeContribution::Green,
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, attacker), (6, 6));
    assert!(g.object_view(donor).tapped);
    cleanup(&mut g);
    assert_eq!(stats(&g, attacker), (4, 4));
}

#[test]
fn a_wrong_mana_value_guess_lets_the_controller_cast_carnival_for_free() {
    let mut g = scenario(P);
    let master = field(&mut g, "Master of Predicaments");
    let victim = put(&mut g, Q, "Bear Cub", Battlefield);
    let card = put(&mut g, P, "Carnival // Carnage", Hand);
    let object = g.object_ref(card);
    g.state.pending = Pending::Attackers;
    g.state.step = Step::Attackers;
    act(&mut g, Action::Attack { card: master });
    act(&mut g, Action::FinishAttackers);
    passes(&mut g);
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    passes(&mut g);
    fork(
        &mut g,
        Action::ChooseHandCard {
            object: Some(object),
        },
    );
    assert_eq!(g.observe(Q).mana_value_guess.unwrap().chosen, None);
    // The combined value is five. A guess of four or less permits either half.
    act(&mut g, Action::ChooseOptional { accept: false });
    let before = g.state.players[1].life;
    let caster_life = g.state.players[0].life;
    act(
        &mut g,
        Action::CastFreeDuringResolution {
            object,
            face: CastFace::SplitLeft,
        },
    );
    act(&mut g, target(victim));
    finish(&mut g);
    pay(&mut g);
    assert_eq!(g.state.stack.last().unwrap().cast.unwrap().payment, [0; 6]);
    act(&mut g, Action::FinishResolutionCasts);
    settle(&mut g);
    assert_eq!(g.object_view(victim).damage, 1);
    assert_eq!(g.state.players[1].life, before - 1);
    assert_eq!(g.state.players[0].life, caster_life);
}
