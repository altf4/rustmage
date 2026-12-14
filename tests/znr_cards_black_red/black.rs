use super::blue::{keyword, kicked, pass_pair, tap_land, until};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn zone(g: &Game, card: CardId) -> Zone {
    g.object_view(card).zone
}

fn hand_choice(g: &Game, card: CardId) -> Action {
    Action::ChooseHandCard {
        object: Some(g.object_ref(card)),
    }
}

fn add_party(g: &mut Game, full: bool) {
    for name in [
        "Dawnbringer Cleric",
        "Brinebarrow Intruder",
        "Beskir Shieldmate",
    ] {
        put(g, P, name, Zone::Battlefield);
    }
    if full {
        put(g, P, "Academy Loremaster", Zone::Battlefield);
    }
}

#[test]
fn acquisitions_expert_reveals_only_the_opponents_selected_party_sized_subset() {
    let mut g = scenario(P);
    put(&mut g, P, "Dawnbringer Cleric", Zone::Battlefield);
    let expert = put(&mut g, P, "Acquisitions Expert", Zone::Hand);
    let cards = ["Forest", "Island", "Mountain"].map(|name| put(&mut g, Q, name, Zone::Hand));
    cast(&mut g, expert, None);
    pass_pair(&mut g);
    let self_target = Action::ChooseTarget {
        target: Target::Player(P),
    };
    reject(&mut g, self_target);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    pass_pair(&mut g);
    assert_eq!(g.actor(), Some(Q));
    assert_eq!(g.observe(Q).hand_choice.unwrap().required, 2);
    assert!(g.observe(P).hand_choice.is_none());

    let first = hand_choice(&g, cards[0]);
    let before = g.snapshot();
    let index = g.legal_actions().iter().position(|a| *a == first).unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(Q, indexed.revision(), index).unwrap();
    act(&mut g, first.clone());
    assert_eq!(g.snapshot(), indexed.snapshot());
    indexed.restore(&before).unwrap();
    act(&mut indexed, first);
    assert_eq!(g.snapshot(), indexed.snapshot());

    let second = hand_choice(&g, cards[1]);
    act(&mut g, second);
    assert_eq!(g.actor(), Some(P));
    let withheld = hand_choice(&g, cards[2]);
    reject(&mut g, withheld);
    let discard = hand_choice(&g, cards[1]);
    act(&mut g, discard);
    assert_eq!(zone(&g, cards[1]), Zone::Graveyard);
    assert_eq!(zone(&g, cards[2]), Zone::Hand);
}

#[test]
fn awakening_separates_mana_values_and_reanimates_all_surviving_targets() {
    let mut g = scenario(P);
    let awaken = put(&mut g, P, "Agadeem's Awakening", Zone::Hand);
    let one = put(&mut g, P, "Llanowar Elves", Zone::Graveyard);
    let two = put(&mut g, P, "Grizzly Bears", Zone::Graveyard);
    let another_two = put(&mut g, P, "Grizzly Bears", Zone::Graveyard);
    let over = put(&mut g, P, "Hill Giant", Zone::Graveyard);
    let foreign = put(&mut g, Q, "Grizzly Bears", Zone::Graveyard);
    act(&mut g, Action::AnnounceCast { card: awaken });
    act(&mut g, Action::ChooseX { value: 2 });
    reject(&mut g, target(over));
    reject(&mut g, target(foreign));
    act(&mut g, target(two));
    reject(&mut g, target(another_two));
    act(&mut g, target(one));
    act(&mut g, Action::FinishTargets);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(zone(&g, one), Zone::Battlefield);
    assert_eq!(zone(&g, two), Zone::Battlefield);
    assert_eq!(zone(&g, another_two), Zone::Graveyard);
}

#[test]
fn black_modal_lands_use_their_face_and_only_agadeem_offers_entry_life() {
    for (front, back, life_choice) in [
        ("Agadeem's Awakening", "Agadeem, the Undercrypt", true),
        ("Blackbloom Rogue", "Blackbloom Bog", false),
        ("Hagra Mauling", "Hagra Broodpit", false),
        ("Malakir Rebirth", "Malakir Mire", false),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, front, Zone::Hand);
        act(&mut g, Action::PlayLandBack { card });
        if life_choice {
            let mut decline = g.clone();
            act(&mut decline, Action::ChooseEntryLife { pay: false });
            assert!(decline.object_view(card).tapped);
            act(&mut g, Action::ChooseEntryLife { pay: true });
            assert_eq!(g.state.players[P.index()].life, 17);
            assert!(!g.object_view(card).tapped);
        } else {
            assert!(g.object_view(card).tapped);
            assert_eq!(g.state.players[P.index()].life, 20);
            g.state.objects[card as usize].tapped = false;
        }
        assert_eq!(g.object_view(card).card.name(), back);
        tap_land(&mut g, card, 2);
    }
}

#[test]
fn blackbloom_counts_only_the_opposing_graveyard_and_updates_at_eight() {
    let mut g = scenario(P);
    let rogue = put(&mut g, P, "Blackbloom Rogue", Zone::Battlefield);
    assert!(keyword(&g, rogue, Keywords::MENACE));
    for _ in 0..8 {
        put(&mut g, P, "Forest", Zone::Graveyard);
    }
    for _ in 0..7 {
        put(&mut g, Q, "Forest", Zone::Graveyard);
    }
    assert_eq!(stats(&g, rogue), (2, 3));
    let eighth = put(&mut g, Q, "Forest", Zone::Graveyard);
    assert_eq!(stats(&g, rogue), (5, 3));
    g.move_object(eighth, Zone::Exile);
    assert_eq!(stats(&g, rogue), (2, 3));
}

#[test]
fn kicked_beckoning_requires_two_distinct_own_creature_cards() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Blood Beckoning", Zone::Hand);
    let first = put(&mut g, P, "Grizzly Bears", Zone::Graveyard);
    let second = put(&mut g, P, "Hill Giant", Zone::Graveyard);
    let foreign = put(&mut g, Q, "Hill Giant", Zone::Graveyard);
    let mut plain = g.clone();
    kicked(&mut plain, spell, false, Some(Target::Card(first)));
    settle(&mut plain);
    assert_eq!(zone(&plain, first), Zone::Hand);
    assert_eq!(zone(&plain, second), Zone::Graveyard);
    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, Action::ChooseKicker { pay: true });
    reject(&mut g, target(foreign));
    act(&mut g, target(first));
    reject(&mut g, target(first));
    reject(&mut g, Action::FinishTargets);
    act(&mut g, target(second));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(zone(&g, first), Zone::Hand);
    assert_eq!(zone(&g, second), Zone::Hand);
}

#[test]
fn blood_price_keeps_two_private_picks_and_orders_the_remaining_pair_on_bottom() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Blood Price", Zone::Hand);
    let top =
        ["Plains", "Island", "Swamp", "Mountain"].map(|name| put(&mut g, P, name, Zone::Library));
    cast(&mut g, spell, None);
    pass_pair(&mut g);
    assert_eq!(g.observe(P).library_selection.unwrap().candidates.len(), 4);
    assert!(g.observe(Q).library_selection.is_none());
    act(&mut g, Action::SelectLibrary { card: top[0] });
    act(&mut g, Action::SelectLibrary { card: top[2] });
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(&mut g, Action::FinishLibrarySelection);
    }
    let mut reverse = g.clone();
    for (branch, order) in [(&mut g, [top[1], top[3]]), (&mut reverse, [top[3], top[1]])] {
        for card in order {
            let action = Action::OrderLibraryBottom { card };
            if branch.legal_actions().contains(&action) {
                act(branch, action);
            }
        }
        if branch
            .legal_actions()
            .contains(&Action::FinishLibrarySelection)
        {
            act(branch, Action::FinishLibrarySelection);
        }
        settle(branch);
        assert_eq!(zone(branch, top[0]), Zone::Hand);
        assert_eq!(zone(branch, top[2]), Zone::Hand);
        assert_eq!(branch.state.players[P.index()].life, 18);
    }
    let bottom = &g.state.players[P.index()].library[..2];
    assert_ne!(bottom, &reverse.state.players[P.index()].library[..2]);
    assert!(bottom.contains(&top[1]) && bottom.contains(&top[3]));
}

#[test]
fn bloodchief_targets_small_creatures_without_kicker_and_walkers_with_it() {
    let mut g = scenario(P);
    let small = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let big = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let walker = put(&mut g, Q, "Liliana, Dreadhorde General", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 6);
    let spell = put(&mut g, P, "Bloodchief's Thirst", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    let mut plain = g.clone();
    act(&mut plain, Action::ChooseKicker { pay: false });
    reject(&mut plain, target(big));
    reject(&mut plain, target(walker));
    act(&mut plain, target(small));
    pay(&mut plain);
    settle(&mut plain);
    assert_eq!(zone(&plain, small), Zone::Graveyard);
    act(&mut g, Action::ChooseKicker { pay: true });
    act(&mut g, target(walker));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(zone(&g, walker), Zone::Graveyard);
}

#[test]
fn coveted_prize_can_cast_the_tutored_spell_only_with_four_distinct_roles() {
    for full in [false, true] {
        let mut g = scenario(P);
        add_party(&mut g, full);
        let prize = put(&mut g, P, "Coveted Prize", Zone::Hand);
        let giant = put(&mut g, P, "Hill Giant", Zone::Library);
        let other = put(&mut g, P, "Grizzly Bears", Zone::Hand);
        let too_large = put(&mut g, P, "Gigantosaurus", Zone::Hand);
        g.state.players[P.index()].mana = [0, 0, 1, 0, 0, u32::from(!full)];
        cast(&mut g, prize, None);
        pass_pair(&mut g);
        act(&mut g, Action::ChooseSearch { card: giant });
        if g.legal_actions().contains(&Action::FinishSearch) {
            act(&mut g, Action::FinishSearch);
        }
        let offer = |g: &Game, card| Action::CastFreeDuringResolution {
            object: g.object_ref(card),
            face: CastFace::Normal,
        };
        let free = offer(&g, giant);
        let other_offer = offer(&g, other);
        assert_eq!(g.legal_actions().contains(&free), full);
        assert_eq!(g.legal_actions().contains(&other_offer), full);
        assert!(!g.legal_actions().contains(&offer(&g, too_large)));
        if full {
            let mut decline = g.clone();
            act(&mut decline, Action::FinishResolutionCasts);
            settle(&mut decline);
            assert_eq!(zone(&decline, giant), Zone::Hand);
            act(&mut g, free);
            if matches!(g.state.pending, Pending::PayCosts { .. }) {
                pay(&mut g);
            }
            let receipt = g.state.stack.last().unwrap().cast.unwrap();
            assert_eq!(
                (receipt.method, receipt.payment),
                (CastMethod::Free, [0; 6])
            );
            reject(&mut g, other_offer);
            act(&mut g, Action::FinishResolutionCasts);
        }
        settle(&mut g);
        assert_eq!(
            zone(&g, giant),
            if full { Zone::Battlefield } else { Zone::Hand }
        );
        assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    }
}

#[test]
fn deadly_alliance_only_uses_each_role_once_and_destroys_a_planeswalker() {
    let mut g = scenario(P);
    add_party(&mut g, true);
    put(&mut g, P, "Mistwalker", Zone::Battlefield);
    let spell = put(&mut g, P, "Deadly Alliance", Zone::Hand);
    let walker = put(&mut g, Q, "Liliana, Dreadhorde General", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 6);
    g.state.players[P.index()].mana = [0, 0, 1, 0, 0, 0];
    cast(&mut g, spell, Some(Target::Card(walker)));
    settle(&mut g);
    assert_eq!(zone(&g, walker), Zone::Graveyard);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn disciples_each_choose_their_own_creature_or_walker_including_the_source() {
    let mut g = scenario(P);
    let disciple = put(&mut g, P, "Demon's Disciple", Zone::Hand);
    let other = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let walker = put(&mut g, Q, "Liliana, Dreadhorde General", Zone::Battlefield);
    let enemy_artifact = put(&mut g, Q, "Spare Dagger", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 6);
    cast(&mut g, disciple, None);
    pass_pair(&mut g);
    pass_pair(&mut g);
    assert_eq!(g.actor(), Some(P));
    let exact = g.object_ref(disciple);
    choose(&mut g, |action| {
        matches!(action,
            Action::ChooseEffectObject { object } | Action::Sacrifice { object } if *object == exact
        )
    });
    assert_eq!(g.actor(), Some(Q));
    let bad = g.object_ref(enemy_artifact);
    assert!(!g.legal_actions().iter().any(|action| matches!(action,
        Action::ChooseEffectObject { object } | Action::Sacrifice { object } if *object == bad
    )));
    let exact = g.object_ref(walker);
    choose(&mut g, |action| {
        matches!(action,
            Action::ChooseEffectObject { object } | Action::Sacrifice { object } if *object == exact
        )
    });
    settle(&mut g);
    assert_eq!(zone(&g, disciple), Zone::Graveyard);
    assert_eq!(zone(&g, walker), Zone::Graveyard);
    assert_eq!(zone(&g, other), Zone::Battlefield);
}

#[test]
fn dranas_attack_lets_the_defender_pick_the_exact_nonlegendary_vampire_entrant() {
    let mut g = scenario(P);
    let drana = put(&mut g, P, "Drana, the Last Bloodchief", Zone::Battlefield);
    let elf = put(&mut g, P, "Llanowar Elves", Zone::Graveyard);
    let giant = put(&mut g, P, "Hill Giant", Zone::Graveyard);
    let legend = put(&mut g, P, "Krenko, Mob Boss", Zone::Graveyard);
    let enemy = put(&mut g, Q, "Grizzly Bears", Zone::Graveyard);
    assert!(keyword(&g, drana, Keywords::FLYING));
    until(&mut g, |g| matches!(g.state.pending, Pending::Attackers));
    act(&mut g, Action::Attack { card: drana });
    act(&mut g, Action::FinishAttackers);
    pass_pair(&mut g);
    assert_eq!(g.actor(), Some(Q));
    let choose_card = |g: &Game, card| Action::SelectGraveyardReturn {
        object: g.object_ref(card),
    };
    for wrong in [legend, enemy] {
        let illegal = choose_card(&g, wrong);
        reject(&mut g, illegal);
    }
    assert!(g.legal_actions().contains(&choose_card(&g, giant)));
    let legal = choose_card(&g, elf);
    act(&mut g, legal);
    assert_eq!(zone(&g, elf), Zone::Battlefield);
    assert!(g.object_view(elf).has_subtype("Elf"));
    assert!(g.object_view(elf).has_subtype("Vampire"));
    assert_eq!(g.counter_count(elf, CounterKind::PlusOne), 1);
    assert_eq!(zone(&g, giant), Zone::Graveyard);
}

#[test]
fn silencer_samples_party_at_resolution_and_blood_priest_drains_its_own_party_size() {
    let mut g = scenario(P);
    let cleric = put(&mut g, P, "Dawnbringer Cleric", Zone::Battlefield);
    put(&mut g, P, "Beskir Shieldmate", Zone::Battlefield);
    let silencer = put(&mut g, P, "Drana's Silencer", Zone::Hand);
    let foe = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    cast(&mut g, silencer, None);
    pass_pair(&mut g);
    reject(&mut g, target(cleric));
    act(&mut g, target(foe));
    act(&mut g, Action::Pass);
    let bounce = put(&mut g, Q, "Unsummon", Zone::Hand);
    cast(&mut g, bounce, Some(Target::Card(cleric)));
    settle(&mut g);
    assert_eq!(stats(&g, foe), (1, 1));
    let priest = put(&mut g, P, "Malakir Blood-Priest", Zone::Hand);
    cast(&mut g, priest, None);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 23);
    assert_eq!(g.state.players[Q.index()].life, 17);
}

#[test]
fn constrictor_checks_only_plus_one_counters_on_creatures_its_controller_controls() {
    let mut g = scenario(P);
    let snake = put(&mut g, P, "Hagra Constrictor", Zone::Hand);
    let ally = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    g.add_counter(ally, CounterKind::Charge, 1);
    g.add_counter(enemy, CounterKind::PlusOne, 1);
    cast(&mut g, snake, None);
    settle(&mut g);
    assert_eq!(stats(&g, snake), (2, 2));
    assert_eq!(g.counter_count(snake, CounterKind::PlusOne), 2);
    assert!(keyword(&g, snake, Keywords::MENACE));
    assert!(!keyword(&g, ally, Keywords::MENACE));
    assert!(!keyword(&g, enemy, Keywords::MENACE));
    g.add_counter(ally, CounterKind::PlusOne, 1);
    assert!(keyword(&g, ally, Keywords::MENACE));
    g.move_object(snake, Zone::Exile);
    assert!(!keyword(&g, ally, Keywords::MENACE));
}

#[test]
fn mauling_checks_basic_supertype_on_the_opponents_side() {
    let mut g = scenario(P);
    let mauling = put(&mut g, P, "Hagra Mauling", Zone::Hand);
    let victim = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let own_basic = put(&mut g, P, "Swamp", Zone::Battlefield);
    g.state.objects[own_basic as usize].tapped = true;
    put(&mut g, Q, "Wooded Ridgeline", Zone::Battlefield);
    g.state.players[P.index()].mana = [0, 0, 2, 0, 0, 1];
    let mut basic = g.clone();
    put(&mut basic, Q, "Plains", Zone::Battlefield);
    reject(&mut basic, Action::AnnounceCast { card: mauling });
    cast(&mut g, mauling, Some(Target::Card(victim)));
    settle(&mut g);
    assert_eq!(zone(&g, victim), Zone::Graveyard);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn inscription_requires_kicker_for_zero_or_multiple_modes_and_resolves_each_target_group() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Inscription of Ruin", Zone::Hand);
    let small = put(&mut g, P, "Grizzly Bears", Zone::Graveyard);
    let big_card = put(&mut g, P, "Mistwalker", Zone::Graveyard);
    let big_target = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let target_creature = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let hands = ["Forest", "Island", "Mountain"].map(|name| put(&mut g, Q, name, Zone::Hand));
    act(&mut g, Action::AnnounceCast { card: spell });
    let mut none = g.clone();
    act(&mut none, Action::ChooseMode { mode: 0 });
    reject(&mut none, Action::ChooseKicker { pay: false });
    act(&mut none, Action::ChooseKicker { pay: true });
    pay(&mut none);
    settle(&mut none);
    assert_eq!(zone(&none, target_creature), Zone::Battlefield);

    let mut plain = g.clone();
    act(&mut plain, Action::ChooseMode { mode: 2 });
    act(&mut plain, Action::ChooseKicker { pay: false });
    act(&mut plain, target(small));
    pay(&mut plain);
    settle(&mut plain);
    assert_eq!(zone(&plain, small), Zone::Battlefield);

    act(&mut g, Action::ChooseMode { mode: 7 });
    reject(&mut g, Action::ChooseKicker { pay: false });
    act(&mut g, Action::ChooseKicker { pay: true });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    reject(&mut g, target(big_card));
    act(&mut g, target(small));
    reject(&mut g, target(big_target));
    act(&mut g, target(target_creature));
    pay(&mut g);
    pass_pair(&mut g);
    assert_eq!(g.actor(), Some(Q));
    for card in &hands[..2] {
        act(&mut g, Action::Discard { card: *card });
    }
    settle(&mut g);
    assert_eq!(zone(&g, hands[0]), Zone::Graveyard);
    assert_eq!(zone(&g, hands[1]), Zone::Graveyard);
    assert_eq!(zone(&g, small), Zone::Battlefield);
    assert_eq!(zone(&g, target_creature), Zone::Graveyard);
    assert_eq!(zone(&g, big_target), Zone::Battlefield);
}

#[test]
fn lithoform_blight_draws_and_replaces_the_enchanted_lands_tap_production() {
    let mut g = scenario(P);
    let aura = put(&mut g, P, "Lithoform Blight", Zone::Hand);
    let land = put(&mut g, Q, "Island", Zone::Battlefield);
    cast(&mut g, aura, Some(Target::Card(land)));
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
    assert!(g.object_view(land).card.is_basic_land());
    assert!(!g.object_view(land).has_subtype("Island"));
    g.state.priority = Q;
    g.state.players[Q.index()].mana = [0; 6];
    reject(&mut g, Action::TapMana { card: land });
    for (ability, production, life) in [(0, [0, 0, 0, 0, 0, 1], 20), (1, [0, 0, 0, 1, 0, 0], 19)] {
        let mut branch = g.clone();
        act(
            &mut branch,
            Action::AnnounceGrantedManaTemplate {
                source: g.object_ref(land),
                grantor: g.object_ref(aura),
                ability,
                production,
            },
        );
        if matches!(branch.state.pending, Pending::PayCosts { .. }) {
            pay(&mut branch);
        }
        if matches!(branch.state.pending, Pending::EffectMana { .. }) {
            act(&mut branch, Action::ChooseMana { production });
        }
        assert_eq!(branch.state.players[Q.index()].mana, production);
        assert_eq!(branch.state.players[Q.index()].life, life);
    }
}

#[test]
fn malakir_rebirth_costs_life_on_resolution_and_returns_the_borrowed_creature_to_its_owner_tapped()
{
    let mut g = scenario(P);
    let creature = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    g.record_control(g.object_ref(creature), P, None);
    let rebirth = put(&mut g, P, "Malakir Rebirth", Zone::Hand);
    cast(&mut g, rebirth, Some(Target::Card(creature)));
    assert_eq!(g.state.players[P.index()].life, 20);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 18);
    let before = g.object_ref(creature);
    let kill = put(&mut g, P, "Murder", Zone::Hand);
    cast(&mut g, kill, Some(Target::Card(creature)));
    settle(&mut g);
    assert_eq!(zone(&g, creature), Zone::Battlefield);
    assert_ne!(g.object_ref(creature), before);
    assert_eq!(g.object_view(creature).controller, Q);
    assert!(g.object_view(creature).tapped);
}
