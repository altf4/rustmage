//! Played Dominaria chapters, factories, and permanent-linked continuations.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn chapter(game: &mut Game) {
    game.begin_step(Step::Main1);
    game.give_priority();
    game.prepare_triggers();
}

fn target(game: &mut Game, card: CardId) {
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

#[test]
fn chainers_torment_samples_life_after_two_independent_chapters() {
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].life = 15;
    let saga = put(&mut g, p, "Chainer's Torment", Zone::Hand);
    cast(&mut g, saga, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 17);
    assert_eq!(g.state.players[p.other().index()].life, 18);
    chapter(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 19);
    assert_eq!(g.state.players[p.other().index()].life, 16);
    chapter(&mut g);
    settle(&mut g);
    let nightmare = g.controlled_token_ids(p).next().unwrap();
    assert_eq!(
        g.object_view(nightmare).card,
        Card::from_catalogue_id(12120)
    );
    assert_eq!(stats(&g, nightmare), (10, 10));
    assert_eq!(g.state.players[p.index()].life, 9);
    assert_eq!(g.object_view(saga).zone, Zone::Graveyard);
}

#[test]
fn rite_of_belzenlok_produces_two_cleric_batches_and_an_upkeep_demon() {
    let p = Player::P0;
    let mut g = scenario(p);
    let saga = put(&mut g, p, "Rite of Belzenlok", Zone::Hand);
    cast(&mut g, saga, None);
    settle(&mut g);
    assert_eq!(g.controlled_token_ids(p).count(), 2);
    chapter(&mut g);
    settle(&mut g);
    let clerics: Vec<_> = g.controlled_token_ids(p).collect();
    assert_eq!(clerics.len(), 4);
    for &id in &clerics {
        assert_eq!(g.object_view(id).card, Card::from_catalogue_id(12118));
        assert_eq!(stats(&g, id), (0, 1));
    }
    chapter(&mut g);
    settle(&mut g);
    let demon = g
        .controlled_token_ids(p)
        .find(|&id| g.object_view(id).card == Card::from_catalogue_id(12121))
        .unwrap();
    assert_eq!(stats(&g, demon), (6, 6));
    assert!(
        g.keywords(demon)
            .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
    );
    let mut alone = g.clone();
    for &id in &clerics {
        alone.move_object(id, Zone::Exile);
    }
    alone.begin_step(Step::Upkeep);
    alone.prepare_triggers();
    settle(&mut alone);
    assert_eq!(alone.state.players[p.index()].life, 14);
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    passes(&mut g);
    let object = g.object_ref(clerics[0]);
    act(&mut g, Action::Sacrifice { object });
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 20);
}

#[test]
fn scriptures_turns_one_creature_into_an_artifact_and_exiles_only_the_enemy_graveyard() {
    let p = Player::P0;
    let mut g = scenario(p);
    let saved = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let lost = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let own_grave = put(&mut g, p, "Shock", Zone::Graveyard);
    let enemy_grave = put(&mut g, p.other(), "Opt", Zone::Graveyard);
    let saga = put(&mut g, p, "Phyrexian Scriptures", Zone::Hand);
    cast(&mut g, saga, None);
    passes(&mut g);
    target(&mut g, saved);
    settle(&mut g);
    assert_eq!(g.counter_count(saved, CounterKind::PlusOne), 1);
    chapter(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(saved).zone, Zone::Battlefield);
    assert_eq!(g.object_view(lost).zone, Zone::Graveyard);
    chapter(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(lost).zone, Zone::Exile);
    assert_eq!(g.object_view(enemy_grave).zone, Zone::Exile);
    assert_eq!(g.object_view(own_grave).zone, Zone::Graveyard);
}

#[test]
fn eldest_reborn_separates_enemy_sacrifice_discard_and_controlled_reanimation() {
    let p = Player::P0;
    let mut g = scenario(p);
    let body = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let hand = put(&mut g, p.other(), "Shock", Zone::Hand);
    let saga = put(&mut g, p, "The Eldest Reborn", Zone::Hand);
    cast(&mut g, saga, None);
    passes(&mut g);
    passes(&mut g);
    assert_eq!(g.actor(), Some(p.other()));
    let object = g.object_ref(body);
    act(&mut g, Action::Sacrifice { object });
    settle(&mut g);
    assert_eq!(g.object_view(body).zone, Zone::Graveyard);
    chapter(&mut g);
    passes(&mut g);
    act(&mut g, Action::Discard { card: hand });
    settle(&mut g);
    assert_eq!(g.object_view(hand).zone, Zone::Graveyard);
    chapter(&mut g);
    target(&mut g, body);
    settle(&mut g);
    assert_eq!(g.object_view(body).zone, Zone::Battlefield);
    assert_eq!(g.object_view(body).controller, p);
}

#[test]
fn first_eruption_checks_flying_and_the_actual_mountain_cost() {
    let p = Player::P0;
    let mut g = scenario(p);
    let ground = put(&mut g, p, "Nyxborn Colossus", Zone::Battlefield);
    let flyer = put(&mut g, p.other(), "Battlefield Raptor", Zone::Battlefield);
    let mountain = put(&mut g, p, "Mountain", Zone::Battlefield);
    let forest = put(&mut g, p, "Forest", Zone::Battlefield);
    let saga = put(&mut g, p, "The First Eruption", Zone::Hand);
    cast(&mut g, saga, None);
    settle(&mut g);
    assert_eq!(g.object_view(ground).damage, 1);
    assert_eq!(g.object_view(flyer).damage, 0);
    g.state.players[p.index()].mana[3] = 0;
    chapter(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana[3], 2);
    chapter(&mut g);
    passes(&mut g);
    let object = g.object_ref(forest);
    reject(&mut g, Action::Sacrifice { object });
    let object = g.object_ref(mountain);
    act(&mut g, Action::Sacrifice { object });
    settle(&mut g);
    assert_eq!(g.object_view(ground).damage, 4);
    assert_eq!(g.object_view(flyer).zone, Zone::Graveyard);
}

#[test]
fn flame_of_keld_discards_draws_and_amplifies_red_damage_after_departure() {
    let p = Player::P0;
    let mut g = scenario(p);
    let old = put(&mut g, p, "Opt", Zone::Hand);
    let saga = put(&mut g, p, "The Flame of Keld", Zone::Hand);
    cast(&mut g, saga, None);
    passes(&mut g);
    passes(&mut g);
    act(&mut g, Action::Discard { card: old });
    settle(&mut g);
    assert_eq!(g.object_view(old).zone, Zone::Graveyard);
    chapter(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    chapter(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(saga).zone, Zone::Graveyard);
    let shock = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Player(p.other())));
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 16);
}

#[test]
fn belzenlok_skips_lands_and_counts_only_cards_put_into_hand() {
    let p = Player::P0;
    let mut g = scenario(p);
    let low = put(&mut g, p, "Opt", Zone::Library);
    let high = put(&mut g, p, "Hill Giant", Zone::Library);
    let land = put(&mut g, p, "Island", Zone::Library);
    let source = put(&mut g, p, "Demonlord Belzenlok", Zone::Hand);
    cast(&mut g, source, None);
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Exile);
    assert_eq!(g.object_view(low).zone, Zone::Hand);
    assert_eq!(g.object_view(high).zone, Zone::Hand);
    assert_eq!(g.state.players[p.index()].life, 18);
    assert!(
        g.keywords(source)
            .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
    );
}

#[test]
fn final_parting_lets_only_its_controller_split_the_private_find() {
    let p = Player::P1;
    let mut g = scenario(p);
    let forest = g.state.players[p.index()].library[0];
    let opt = put(&mut g, p, "Opt", Zone::Library);
    let source = put(&mut g, p, "Final Parting", Zone::Hand);
    cast(&mut g, source, None);
    passes(&mut g);
    for card in [forest, opt] {
        reject(&mut g, Action::FinishSearch);
        act(&mut g, Action::ChooseSearch { card });
    }
    act(&mut g, Action::FinishSearch);
    assert!(g.observe(p).search_distribution.is_some());
    assert!(g.observe(p.other()).search_distribution.is_none());
    let object = g.object_ref(opt);
    act(&mut g, Action::ChooseSearchHand { object });
    assert_eq!(g.object_view(opt).zone, Zone::Hand);
    assert_eq!(g.object_view(forest).zone, Zone::Graveyard);
}

#[test]
fn bombardment_chooses_two_non_enchantments_and_leaves_hexproof_irrelevant() {
    let p = Player::P1;
    let mut g = scenario(p);
    let a = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let b = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    g.state.objects[b as usize].gained_keywords = Keywords::HEXPROOF;
    let enchantment = put(&mut g, p.other(), "Leyline of Hope", Zone::Battlefield);
    let source = put(&mut g, p, "Haphazard Bombardment", Zone::Hand);
    cast(&mut g, source, None);
    passes(&mut g);
    passes(&mut g);
    let object = g.object_ref(enchantment);
    reject(&mut g, Action::ChooseEffectObject { object });
    for id in [a, b] {
        let object = g.object_ref(id);
        act(&mut g, Action::ChooseEffectObject { object });
    }
    assert_eq!(g.counter_count(a, CounterKind::Aim), 1);
    assert_eq!(g.counter_count(b, CounterKind::Aim), 1);
    g.begin_step(Step::End);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(
        [a, b]
            .into_iter()
            .filter(|&id| g.object_view(id).zone == Zone::Graveyard)
            .count(),
        1
    );
}

#[test]
fn lichs_mastery_draws_on_gain_and_can_exile_itself_after_losing_life() {
    let p = Player::P0;
    let mut g = scenario(p);
    let mastery = put(&mut g, p, "Lich's Mastery", Zone::Battlefield);
    assert!(g.keywords(mastery).contains(Keywords::HEXPROOF));
    g.gain_life(p, 2);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    g.lose_life(p, 1);
    g.prepare_triggers();
    passes(&mut g);
    let object = g.object_ref(mastery);
    act(&mut g, Action::ChooseEffectObject { object });
    settle(&mut g);
    assert_eq!(g.object_view(mastery).zone, Zone::Exile);
    assert_eq!(g.outcome(), Some(Outcome::Winner(p.other())));
}

#[test]
fn champion_and_valduk_use_the_same_actual_aura_and_equipment_links() {
    let p = Player::P0;
    let mut g = scenario(p);
    let champion = put(&mut g, p, "Champion of the Flame", Zone::Battlefield);
    let valduk = put(&mut g, p, "Valduk, Keeper of the Flame", Zone::Battlefield);
    let aura = put(&mut g, p.other(), "Pacifism", Zone::Battlefield);
    let boots = put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
    for attachment in [aura, boots] {
        g.state.objects[attachment as usize].attached_to = Some(g.object_ref(champion));
    }
    assert_eq!(stats(&g, champion), (5, 5));
    assert!(g.keywords(champion).contains(Keywords::TRAMPLE));
    for attachment in [aura, boots] {
        g.state.objects[attachment as usize].attached_to = Some(g.object_ref(valduk));
    }
    g.begin_step(Step::BeginCombat);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(stats(&g, champion), (1, 1));
    let created: Vec<_> = g.controlled_token_ids(p).collect();
    assert_eq!(created.len(), 2);
    for &id in &created {
        assert_eq!(g.object_view(id).card, Card::from_catalogue_id(12122));
        assert_eq!(stats(&g, id), (3, 1));
        assert!(
            g.keywords(id)
                .contains(Keywords::HASTE.union(Keywords::TRAMPLE))
        );
    }
    g.begin_step(Step::End);
    g.prepare_triggers();
    settle(&mut g);
    assert!(
        created
            .iter()
            .all(|&id| g.object_view(id).zone != Zone::Battlefield)
    );
}

#[test]
fn kicked_josu_and_verix_create_their_printed_factories() {
    for (name, factory, count, size, keyword) in [
        ("Josu Vess, Lich Knight", 12119, 8, (2, 2), Keywords::MENACE),
        ("Verix Bladewing", 12123, 1, (4, 4), Keywords::FLYING),
    ] {
        for kicked in [false, true] {
            let p = Player::P0;
            let mut g = scenario(p);
            let card = put(&mut g, p, name, Zone::Hand);
            act(&mut g, Action::AnnounceCast { card });
            act(&mut g, Action::ChooseKicker { pay: kicked });
            pay(&mut g);
            settle(&mut g);
            let created: Vec<_> = g.controlled_token_ids(p).collect();
            assert_eq!(created.len(), if kicked { count } else { 0 });
            for id in created {
                assert_eq!(g.object_view(id).card, Card::from_catalogue_id(factory));
                assert_eq!(stats(&g, id), size);
                assert!(g.keywords(id).contains(keyword));
            }
        }
    }
}

#[test]
fn thallid_omnivore_recognizes_saprolings_from_the_paid_sacrifice() {
    for (name, life) in [("Masked Vandal", 22), ("Bear Cub", 20)] {
        let p = Player::P0;
        let mut g = scenario(p);
        let body = put(&mut g, p, name, Zone::Battlefield);
        let thallid = put(&mut g, p, "Thallid Omnivore", Zone::Battlefield);
        act(
            &mut g,
            Action::AnnounceActivate {
                card: thallid,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        let object = g.object_ref(thallid);
        reject(&mut g, Action::ChooseAdditionalCost { object });
        let object = g.object_ref(body);
        act(&mut g, Action::ChooseAdditionalCost { object });
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(body).zone, Zone::Graveyard);
        assert_eq!(stats(&g, thallid), (5, 5));
        assert_eq!(g.state.players[p.index()].life, life);
    }
}
