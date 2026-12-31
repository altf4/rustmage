//! Green and multicolor Oath of the Gatewatch cards.
use crate::{
    iko::{aim, branch},
    support::*,
};
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const C: Mana = [0, 0, 0, 0, 0, 1];
const SCION: Card = Card::from_catalogue_id(15990);

fn hand(g: &mut Game, player: Player, name: &str) -> CardId {
    spawn(
        g,
        player,
        Card::from_name(name).unwrap_or_else(|| panic!("missing {name}")),
        Zone::Hand,
    )
}

fn play(g: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let card = hand(g, g.actor().unwrap(), name);
    cast(g, card, target);
    card
}

fn enter(g: &mut Game, name: &str) -> CardId {
    let id = play(g, name, None);
    settle(g);
    assert!(g.on_battlefield(id), "{name}");
    id
}

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn ability(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn activate(g: &mut Game, id: CardId, index: u16) {
    act(g, ability(id, index));
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}

fn tokens(g: &Game, player: Player, card: Card) -> Vec<CardId> {
    g.controlled_token_ids(player)
        .filter(|&id| g.object_view(id).card == card)
        .collect()
}

#[test]
fn baloth_null_returns_up_to_two_friendly_graveyard_creatures_by_incarnation() {
    let mut g = scenario(P);
    let [first, second] =
        ["Bear Cub", "Hill Giant"].map(|name| put(&mut g, P, name, Zone::Graveyard));
    let wrong = put(&mut g, P, "Forest", Zone::Graveyard);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Graveyard);
    let source = play(&mut g, "Baloth Null", None);
    passes(&mut g);
    assert_eq!(stats(&g, source), (4, 5));
    for id in [wrong, enemy, source] {
        reject(&mut g, target(id));
    }
    let mut none = g.clone();
    act(&mut none, Action::FinishTargets);
    settle(&mut none);
    assert_eq!(none.hand_count(P), 0);
    act(&mut g, target(first));
    reject(&mut g, target(first));
    branch(&mut g, target(second));
    let mut stale = g.clone();
    stale.move_object(second, Zone::Hand);
    stale.move_object(second, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(first).zone, Zone::Hand);
    assert_eq!(stale.object_view(second).zone, Zone::Graveyard);
    settle(&mut g);
    for id in [first, second] {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
    }
}

#[test]
fn lagac_supports_other_creatures_and_pup_only_tramples_while_countered() {
    let mut g = scenario(P);
    let pup = enter(&mut g, "Baloth Pup");
    g.add_counter(pup, CounterKind::Charge, 1);
    assert_eq!(stats(&g, pup), (3, 1));
    assert!(!g.keywords(pup).contains(Keywords::TRAMPLE));
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let lagac = play(&mut g, "Saddleback Lagac", None);
    passes(&mut g);
    assert_eq!(stats(&g, lagac), (3, 1));
    reject(&mut g, target(lagac));
    let mut none = g.clone();
    act(&mut none, Action::FinishTargets);
    settle(&mut none);
    assert_eq!(stats(&none, pup), (3, 1));
    act(&mut g, target(pup));
    reject(&mut g, target(pup));
    act(&mut g, target(enemy));
    let mut partial = g.clone();
    partial.move_object(enemy, Zone::Hand);
    settle(&mut partial);
    assert!(partial.keywords(pup).contains(Keywords::TRAMPLE));
    settle(&mut g);
    assert_eq!(stats(&g, enemy), (3, 3));
    assert_eq!(stats(&g, pup), (4, 2));
    assert!(g.keywords(pup).contains(Keywords::TRAMPLE));
    g.set_counters(pup, Counters::of(CounterKind::Charge, 1));
    assert!(!g.keywords(pup).contains(Keywords::TRAMPLE));
}

#[test]
fn cavalry_supports_six_and_gains_for_each_qualifying_death_including_itself() {
    let mut g = scenario(P);
    g.create_tokens(P, SCION, 1, false);
    let scion = tokens(&g, P, SCION)[0];
    let own = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let skipped = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    g.add_counter(skipped, CounterKind::Charge, 1);
    let enemies = [(); 4].map(|_| put(&mut g, Q, "Hill Giant", Zone::Battlefield));
    let cavalry = play(&mut g, "Gladehart Cavalry", None);
    passes(&mut g);
    assert_eq!(stats(&g, cavalry), (6, 6));
    reject(&mut g, target(cavalry));
    for id in [scion, own].into_iter().chain(enemies) {
        act(&mut g, target(id));
    }
    reject(&mut g, target(skipped));
    settle(&mut g);
    for id in [scion, own].into_iter().chain(enemies) {
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 1);
    }
    assert_eq!(g.counter_count(skipped, CounterKind::PlusOne), 0);
    g.add_counter(cavalry, CounterKind::PlusOne, 2);
    play(&mut g, "Day of Judgment", None);
    passes(&mut g);
    for _ in 0..3 {
        if let Some(next) = g
            .legal_actions()
            .into_iter()
            .find(|a| matches!(a, Action::PutTrigger { .. }))
        {
            act(&mut g, next);
        }
    }
    assert_eq!(g.state.stack.len(), 3);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 26);
    assert_eq!(g.state.players[1].life, 20);
}

#[test]
fn auxiliary_pays_for_repeatable_support_and_lead_by_example_works_in_response() {
    let mut g = scenario(P);
    let source = enter(&mut g, "Joraga Auxiliary");
    assert_eq!(stats(&g, source), (2, 3));
    let own = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.state.players[0].mana = [1, 0, 0, 0, 1, 3];
    reject(&mut g, ability(source, 0));
    g.state.players[0].mana = [2, 0, 0, 0, 2, 8];
    let price = Action::PayCosts {
        payment: [1, 0, 0, 0, 1, 4],
    };
    act(&mut g, ability(source, 0));
    act(&mut g, Action::FinishTargets);
    act(&mut g, price.clone());
    settle(&mut g);
    assert_eq!(stats(&g, own), (2, 2));
    act(&mut g, ability(source, 0));
    reject(&mut g, target(source));
    act(&mut g, target(own));
    act(&mut g, target(enemy));
    branch(&mut g, price);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    act(&mut g, Action::Pass);
    let spell = hand(&mut g, Q, "Lead by Example");
    act(&mut g, Action::AnnounceCast { card: spell });
    let mut skip = g.clone();
    act(&mut skip, Action::FinishTargets);
    pay(&mut skip);
    settle(&mut skip);
    assert_eq!(stats(&skip, enemy), (4, 4));
    assert_eq!(stats(&skip, own), (3, 3));
    act(&mut g, target(source));
    reject(&mut g, target(source));
    act(&mut g, target(enemy));
    pay(&mut g);
    g.move_object(enemy, Zone::Exile);
    settle(&mut g);
    assert_eq!(stats(&g, source), (3, 4));
    assert_eq!(stats(&g, own), (3, 3));
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
}

#[test]
fn judgment_support_and_damage_are_independently_optional_and_can_overlap() {
    let mut g = scenario(P);
    let old = put(&mut g, P, "Healer's Hawk", Zone::Battlefield);
    g.add_counter(old, CounterKind::PlusOne, 1);
    let fresh = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let skipped = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    g.add_counter(skipped, CounterKind::Charge, 1);
    let victim = put(&mut g, Q, "Ancient Brontodon", Zone::Battlefield);
    let spell = hand(&mut g, P, "Nissa's Judgment");
    act(&mut g, Action::AnnounceCast { card: spell });
    let mut no_support = g.clone();
    act(&mut no_support, Action::FinishTargets);
    reject(&mut no_support, target(fresh));
    act(&mut no_support, target(victim));
    pay(&mut no_support);
    settle(&mut no_support);
    assert_eq!(no_support.object_view(victim).damage, 2);
    assert_eq!(no_support.state.players[0].life, 22);
    act(&mut g, target(fresh));
    act(&mut g, target(victim));
    let mut no_damage = g.clone();
    act(&mut no_damage, Action::FinishTargets);
    pay(&mut no_damage);
    settle(&mut no_damage);
    assert_eq!(stats(&no_damage, fresh), (3, 3));
    assert_eq!(no_damage.counter_count(victim, CounterKind::PlusOne), 1);
    assert_eq!(no_damage.state.players[0].life, 20);
    assert_eq!(no_damage.object_view(victim).damage, 0);
    branch(&mut g, target(victim));
    pay(&mut g);
    let mut stale = g.clone();
    stale.move_object(victim, Zone::Hand);
    settle(&mut stale);
    assert_eq!(stats(&stale, fresh), (3, 3));
    assert_eq!(stale.state.players[0].life, 20);
    let mut denied = g.clone();
    put(&mut denied, Q, "Solemnity", Zone::Battlefield);
    settle(&mut denied);
    assert_eq!(denied.object_view(victim).damage, 2);
    assert_eq!(stats(&denied, fresh), (2, 2));
    settle(&mut g);
    assert_eq!(g.counter_count(victim, CounterKind::PlusOne), 1);
    assert_eq!(g.object_view(victim).damage, 5);
    assert_eq!(g.state.players[0].life, 22);
    assert_eq!(g.object_view(fresh).damage, 0);
}

#[test]
fn troll_can_decline_or_sacrifice_a_controlled_land_a_creature_or_itself() {
    let mut g = scenario(P);
    let land = put(&mut g, Q, "Forest", Zone::Battlefield);
    g.change_controller(g.object_ref(land), P);
    let own = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let foreign = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let artifact = put(&mut g, P, "Bone Saw", Zone::Battlefield);
    let troll = play(&mut g, "Harvester Troll", None);
    passes(&mut g);
    passes(&mut g);
    for id in [foreign, artifact] {
        let object = g.object_ref(id);
        reject(&mut g, Action::Sacrifice { object });
    }
    for id in [land, own, troll] {
        let mut paid = g.clone();
        branch(
            &mut paid,
            Action::Sacrifice {
                object: g.object_ref(id),
            },
        );
        settle(&mut paid);
        assert_eq!(paid.object_view(id).zone, Zone::Graveyard);
        if id != troll {
            assert_eq!(paid.counter_count(troll, CounterKind::PlusOne), 2);
            assert_eq!(stats(&paid, troll), (4, 5));
        }
    }
    act(&mut g, Action::DeclineEffectPayment);
    settle(&mut g);
    assert_eq!(stats(&g, troll), (2, 3));
    assert!(g.on_battlefield(land) && g.on_battlefield(own));
}

#[test]
fn guardian_counts_at_resolution_including_itself_then_freezes_the_elemental() {
    let mut g = scenario(P);
    let source = enter(&mut g, "Seed Guardian");
    assert!(g.keywords(source).contains(Keywords::REACH));
    assert_eq!(stats(&g, source), (3, 4));
    put(&mut g, P, "Island", Zone::Graveyard);
    put(&mut g, Q, "Hill Giant", Zone::Graveyard);
    play(&mut g, "Murder", Some(Target::Card(source)));
    passes(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    let mut empty = g.clone();
    empty.move_object(source, Zone::Exile);
    settle(&mut empty);
    assert_eq!(empty.controlled_token_ids(P).count(), 0);
    let extra = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    play(&mut g, "Shock", Some(Target::Card(extra)));
    settle(&mut g);
    let elemental = tokens(&g, P, Card::from_catalogue_id(5614));
    assert_eq!(elemental.len(), 1);
    let token = elemental[0];
    assert_eq!(g.object_view(token).colors, colors::GREEN);
    assert!(g.has_subtype(token, "Elemental"));
    assert_eq!(stats(&g, token), (2, 2));
    g.move_object(source, Zone::Exile);
    assert_eq!(stats(&g, token), (2, 2));
}

#[test]
fn vampire_drains_once_per_controller_life_gain_including_on_the_other_turn() {
    let mut g = scenario(Q);
    let vampire = enter(&mut g, "Cliffhaven Vampire");
    assert_eq!(stats(&g, vampire), (2, 4));
    assert!(g.keywords(vampire).contains(Keywords::FLYING));
    g.state.active = P;
    g.state.priority = P;
    play(&mut g, "Revitalize", None);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 23);
    assert_eq!(g.state.players[1].life, 20);
    put(&mut g, P, "Leyline of Sanctity", Zone::Battlefield);
    for n in 1..=2 {
        act(&mut g, Action::Pass);
        play(&mut g, "Revitalize", None);
        settle(&mut g);
        assert_eq!(g.state.players[0].life, 23 - n);
        assert_eq!(g.state.players[1].life, 20 + 3 * n);
    }
}

#[test]
fn devoid_preserves_colored_symbols_and_identity_across_zones() {
    for (name, identity) in [
        ("Birthing Hulk", 16),
        ("Scion Summoner", 16),
        ("Vile Redeemer", 16),
        ("World Breaker", 16),
        ("Stalking Drone", 16),
        ("Ruin in Their Wake", 16),
        ("Mindmelter", 6),
        ("Flayer Drone", 12),
        ("Void Grafter", 18),
    ] {
        let mut g = scenario(P);
        let id = hand(&mut g, P, name);
        let card = g.object_view(id).card;
        assert!(card.has_devoid(), "{name}");
        assert_eq!(card.color_identity(), identity, "{name}");
        assert_eq!(g.object_view(id).colors, 0, "{name}");
        g.state.players[0].mana = [0, 0, 0, 0, 0, 8];
        reject(&mut g, Action::AnnounceCast { card: id });
        g.state.players[0].mana = [8; 6];
        cast(&mut g, id, None);
        assert_eq!(g.object_view(id).zone, Zone::Stack, "{name}");
        assert_eq!(g.object_view(id).colors, 0, "{name}");
        let id = spawn(&mut g, P, card, Zone::Graveyard);
        assert_eq!(g.object_view(id).colors, 0, "{name}");
    }
}

fn colorless_mana(card: CardId) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        payment: [0; 6],
        production: C,
        counter_payment: Counters::default(),
    }
}

#[test]
fn summoners_fresh_scion_funds_stalking_drone_once_per_turn() {
    let mut g = scenario(P);
    let drone = enter(&mut g, "Stalking Drone");
    assert_eq!(stats(&g, drone), (2, 2));
    g.state.players[0].mana = [0, 0, 0, 0, 4, 0];
    reject(&mut g, ability(drone, 0));
    let summoner = enter(&mut g, "Scion Summoner");
    assert_eq!(stats(&g, summoner), (2, 2));
    let created = tokens(&g, P, SCION);
    assert_eq!(created.len(), 1);
    let token = created[0];
    assert!(g.has_subtype(token, "Scion") && g.has_subtype(token, "Eldrazi"));
    assert_eq!(g.object_view(token).colors, 0);
    assert_eq!(stats(&g, token), (1, 1));
    branch(&mut g, colorless_mana(token));
    assert_eq!(g.state.players[0].mana, [0, 0, 0, 0, 1, 1]);
    assert!(!g.on_battlefield(token));
    reject(&mut g, colorless_mana(token));
    activate(&mut g, drone, 0);
    settle(&mut g);
    assert_eq!(stats(&g, drone), (3, 4));
    assert_eq!(g.state.players[0].mana[5], 0);
    g.state.players[0].mana = C;
    reject(&mut g, ability(drone, 0));
    let mut stolen = g.clone();
    stolen.change_controller(stolen.object_ref(drone), Q);
    act(&mut stolen, Action::Pass);
    reject(&mut stolen, ability(drone, 0));
    let mut fresh = g.clone();
    fresh.move_object(drone, Zone::Exile);
    fresh.move_object(drone, Zone::Battlefield);
    activate(&mut fresh, drone, 0);
    settle(&mut fresh);
    assert_eq!(stats(&fresh, drone), (3, 4));
    g.finish_cleanup();
    assert_eq!(stats(&g, drone), (2, 2));
}

#[test]
fn birthing_hulk_spends_two_scions_to_regenerate_only_its_current_incarnation() {
    let mut g = scenario(P);
    let hulk = enter(&mut g, "Birthing Hulk");
    assert_eq!(stats(&g, hulk), (5, 4));
    let created = tokens(&g, P, SCION);
    assert_eq!(created.len(), 2);
    g.state.players[0].mana = [0; 6];
    for id in created {
        act(&mut g, colorless_mana(id));
    }
    activate(&mut g, hulk, 0);
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(
        g.observe(Q).regeneration_shields[0].recipient,
        g.object_ref(hulk)
    );
    g.state.players[0].mana = [0, 0, 6, 1, 0, 0];
    reject(&mut g, ability(hulk, 0));
    let mut expired = g.clone();
    expired.finish_cleanup();
    assert!(expired.observe(Q).regeneration_shields.is_empty());
    let mut stale = g.clone();
    stale.move_object(hulk, Zone::Exile);
    stale.move_object(hulk, Zone::Battlefield);
    assert!(stale.observe(Q).regeneration_shields.is_empty());
    play(&mut g, "Shock", Some(Target::Card(hulk)));
    settle(&mut g);
    assert_eq!(g.object_view(hulk).damage, 2);
    play(&mut g, "Murder", Some(Target::Card(hulk)));
    settle(&mut g);
    assert!(g.on_battlefield(hulk) && g.object_view(hulk).tapped);
    assert_eq!(g.object_view(hulk).damage, 0);
    assert!(g.observe(Q).regeneration_shields.is_empty());
    play(&mut g, "Murder", Some(Target::Card(hulk)));
    settle(&mut g);
    assert_eq!(g.object_view(hulk).zone, Zone::Graveyard);
}

#[test]
fn flayer_targets_for_each_other_colorless_creature_including_both_scions() {
    let mut g = scenario(P);
    let flayer = enter(&mut g, "Flayer Drone");
    assert_eq!(stats(&g, flayer), (3, 1));
    assert!(g.keywords(flayer).contains(Keywords::FIRST_STRIKE));
    enter(&mut g, "Bear Cub");
    enter(&mut g, "Bone Saw");
    assert_eq!(g.state.players[1].life, 20);
    let mut protected = g.clone();
    put(&mut protected, Q, "Leyline of Sanctity", Zone::Battlefield);
    enter(&mut protected, "Ornithopter");
    assert_eq!(protected.state.players[1].life, 20);
    let mut opposing = g.clone();
    opposing.state.active = Q;
    opposing.state.priority = Q;
    enter(&mut opposing, "Ornithopter");
    assert_eq!(opposing.state.players[1].life, 20);
    play(&mut g, "Birthing Hulk", None);
    passes(&mut g);
    let enemy = Action::ChooseTarget {
        target: Target::Player(Q),
    };
    for _ in 0..12 {
        if g.state.stack.is_empty() && g.state.pending == Pending::Priority {
            break;
        }
        if matches!(g.state.pending, Pending::Targets { .. }) {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Player(P),
                },
            );
            act(&mut g, enemy.clone());
        } else {
            choose(&mut g, |a| {
                matches!(a, Action::PutTrigger { .. } | Action::Pass)
            });
        }
    }
    settle(&mut g);
    assert_eq!(tokens(&g, P, SCION).len(), 2);
    assert_eq!(g.state.players[1].life, 17);
}

#[test]
fn vile_redeemer_counts_actual_nontoken_deaths_on_payment_even_when_countered() {
    let mut g = scenario(Q);
    put(&mut g, P, "Hill Giant", Zone::Battlefield);
    put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.create_tokens(P, SCION, 1, false);
    play(&mut g, "Day of Judgment", None);
    settle(&mut g);
    let late = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    act(&mut g, Action::Pass);
    let redeemer = play(&mut g, "Vile Redeemer", None);
    assert_eq!(g.state.stack.len(), 2);
    assert!(g.keywords(redeemer).contains(Keywords::FLASH));
    act(&mut g, Action::Pass);
    play(&mut g, "Shock", Some(Target::Card(late)));
    passes(&mut g);
    assert_eq!(g.object_view(late).zone, Zone::Graveyard);
    let mut skipped = g.clone();
    passes(&mut skipped);
    act(&mut skipped, Action::DeclineResolutionMana);
    settle(&mut skipped);
    assert_eq!(stats(&skipped, redeemer), (3, 3));
    assert!(tokens(&skipped, P, SCION).is_empty());
    play(&mut g, "Essence Scatter", Some(Target::Spell(redeemer)));
    passes(&mut g);
    assert_eq!(g.object_view(redeemer).zone, Zone::Graveyard);
    passes(&mut g);
    assert_eq!(g.actor(), Some(P));
    reject(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 1, 0],
        },
    );
    branch(&mut g, Action::PayResolutionMana { payment: C });
    settle(&mut g);
    assert_eq!(tokens(&g, P, SCION).len(), 2);
    assert!(tokens(&g, Q, SCION).is_empty());
}

#[test]
fn ruin_reveals_a_basic_and_only_offers_tapped_entry_with_wastes_already_controlled() {
    for controls in [false, true] {
        let mut g = scenario(P);
        put(&mut g, Q, "Wastes", Zone::Battlefield);
        if controls {
            put(&mut g, P, "Wastes", Zone::Battlefield);
        }
        let nonbasic = put(&mut g, P, "Evolving Wilds", Zone::Library);
        let basic = put(
            &mut g,
            P,
            if controls { "Mountain" } else { "Wastes" },
            Zone::Library,
        );
        play(&mut g, "Ruin in Their Wake", None);
        passes(&mut g);
        reject(&mut g, Action::ChooseSearch { card: nonbasic });
        act(&mut g, Action::ChooseSearch { card: basic });
        assert!(g.observe(Q).zone_reveals.is_empty());
        let before = g.state.rng;
        act(&mut g, Action::FinishSearch);
        if controls {
            let view = g.observe(Q);
            assert_eq!(view.zone_reveals.len(), 1);
            assert_eq!(view.zone_reveals[0].card, Card::Mountain);
            assert!(view.objects.iter().all(|o| o.id != nonbasic));
            let mut field = g.clone();
            branch(
                &mut field,
                Action::ChooseSearchDestination {
                    destination: SearchDestination::Battlefield,
                },
            );
            settle(&mut field);
            assert!(field.on_battlefield(basic) && field.object_view(basic).tapped);
            assert_ne!(field.state.rng, before);
            act(
                &mut g,
                Action::ChooseSearchDestination {
                    destination: SearchDestination::Hand,
                },
            );
        }
        settle(&mut g);
        assert_eq!(g.object_view(basic).zone, Zone::Hand);
        assert!(g.observe(Q).known_hand.contains(&g.object_ref(basic)));
        assert_ne!(g.state.rng, before);
    }
}

#[test]
fn mindmelter_requires_sorcery_timing_and_lets_the_target_privately_choose_exile() {
    let mut g = scenario(P);
    let source = enter(&mut g, "Mindmelter");
    assert!(g.keywords(source).contains(Keywords::CANT_BE_BLOCKED));
    assert_eq!(stats(&g, source), (2, 2));
    let own = put(&mut g, P, "Forest", Zone::Hand);
    let [first, second] = ["Shock", "Island"].map(|name| put(&mut g, Q, name, Zone::Hand));
    g.state.players[0].mana = [0, 4, 0, 0, 0, 0];
    reject(&mut g, ability(source, 0));
    g.state.players[0].mana = [0, 6, 0, 0, 0, 2];
    act(&mut g, ability(source, 0));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    aim(&mut g, Target::Player(Q));
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 3, 0, 0, 0, 1],
        },
    );
    reject(&mut g, ability(source, 0));
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    assert!(g.observe(P).effect_choice.is_none());
    assert!(
        !g.observe(P)
            .objects
            .iter()
            .any(|o| [first, second].contains(&o.id))
    );
    let select = |id| Action::SelectResolutionExile {
        object: g.object_ref(id),
    };
    let (wrong, chosen) = (select(own), select(first));
    reject(&mut g, wrong);
    branch(&mut g, chosen);
    settle(&mut g);
    assert_eq!(g.object_view(first).zone, Zone::Exile);
    assert!(g.observe(P).objects.iter().any(|o| o.id == first));
    assert_eq!(g.object_view(second).zone, Zone::Hand);
    g.move_object(second, Zone::Graveyard);
    act(&mut g, ability(source, 0));
    aim(&mut g, Target::Player(Q));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(g.object_view(own).zone, Zone::Hand);
    let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.state.objects[source as usize].summoning_sick = false;
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: source });
    act(&mut g, Action::FinishAttackers);
    passes(&mut g);
    reject(
        &mut g,
        Action::Block {
            attacker: source,
            blocker,
        },
    );
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!(g.state.players[1].life, 18);
}

#[test]
fn grafter_flashes_in_to_protect_another_friendly_creature_from_removal() {
    let mut g = scenario(Q);
    let own = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    play(&mut g, "Murder", Some(Target::Card(own)));
    act(&mut g, Action::Pass);
    let grafter = play(&mut g, "Void Grafter", None);
    passes(&mut g);
    assert_eq!(stats(&g, grafter), (2, 4));
    assert!(g.keywords(grafter).contains(Keywords::FLASH));
    reject(&mut g, target(grafter));
    reject(&mut g, target(enemy));
    reject(&mut g, Action::FinishTargets);
    aim(&mut g, Target::Card(own));
    let mut stolen = g.clone();
    stolen.change_controller(stolen.object_ref(own), Q);
    settle(&mut stolen);
    assert_eq!(stolen.object_view(own).zone, Zone::Graveyard);
    passes(&mut g);
    assert!(g.keywords(own).contains(Keywords::HEXPROOF));
    act(&mut g, Action::Pass);
    play(&mut g, "Giant Growth", Some(Target::Card(own)));
    settle(&mut g);
    assert_eq!(stats(&g, own), (5, 5));
    g.finish_cleanup();
    assert!(!g.keywords(own).contains(Keywords::HEXPROOF));
    assert!(g.on_battlefield(own));
}

#[test]
fn world_breaker_exiles_on_cast_and_can_sacrifice_the_land_that_pays_for_its_return() {
    let mut g = scenario(P);
    let land = put(&mut g, P, "Wastes", Zone::Battlefield);
    let opposing = put(&mut g, Q, "Island", Zone::Battlefield);
    let enchantment = put(&mut g, Q, "Leyline of Sanctity", Zone::Battlefield);
    let artifact = put(&mut g, Q, "Bone Saw", Zone::Battlefield);
    let creature = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let breaker = play(&mut g, "World Breaker", None);
    reject(&mut g, target(creature));
    reject(&mut g, Action::FinishTargets);
    for id in [land, enchantment, artifact] {
        let mut resolved = g.clone();
        aim(&mut resolved, Target::Card(id));
        passes(&mut resolved);
        assert_eq!(resolved.object_view(breaker).zone, Zone::Stack);
        assert_eq!(resolved.object_view(id).zone, Zone::Exile);
        settle(&mut resolved);
        assert_eq!(stats(&resolved, breaker), (5, 7));
        assert!(resolved.keywords(breaker).contains(Keywords::REACH));
    }
    aim(&mut g, Target::Card(opposing));
    act(&mut g, Action::Pass);
    play(&mut g, "Essence Scatter", Some(Target::Spell(breaker)));
    settle(&mut g);
    assert_eq!(g.object_view(breaker).zone, Zone::Graveyard);
    assert_eq!(g.object_view(opposing).zone, Zone::Exile);
    g.state.players[0].mana = [0, 0, 0, 0, 3, 0];
    g.state.objects[land as usize].tapped = true;
    reject(&mut g, ability(breaker, 0));
    g.state.objects[land as usize].tapped = false;
    g.state.players[0].mana = [0, 0, 0, 0, 2, 0];
    act(&mut g, ability(breaker, 0));
    let object = g.object_ref(land);
    branch(&mut g, Action::ChooseAdditionalCost { object });
    act(&mut g, colorless_mana(land));
    pay(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Graveyard);
    assert_eq!(g.object_view(breaker).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    let mut stale = g.clone();
    stale.move_object(breaker, Zone::Exile);
    stale.move_object(breaker, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(breaker).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(breaker).zone, Zone::Hand);
}

#[test]
fn embodiment_animates_the_entering_land_only_on_acceptance_and_advocate_tracks_six() {
    let mut g = scenario(P);
    let other = put(&mut g, Q, "Forest", Zone::Battlefield);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let lands = [(); 5].map(|_| put(&mut g, P, "Forest", Zone::Battlefield));
    let advocate = enter(&mut g, "Sylvan Advocate");
    let embodiment = enter(&mut g, "Embodiment of Insight");
    for id in [advocate, embodiment] {
        assert!(g.keywords(id).contains(Keywords::VIGILANCE));
    }
    assert_eq!(stats(&g, advocate), (2, 3));
    assert_eq!(stats(&g, embodiment), (4, 4));
    let sixth = put(&mut g, P, "Island", Zone::Hand);
    act(&mut g, Action::PlayLand { card: sixth });
    assert_eq!(stats(&g, advocate), (4, 5));
    reject(&mut g, target(other));
    reject(&mut g, target(ally));
    reject(&mut g, Action::FinishTargets);
    aim(&mut g, Target::Card(sixth));
    let mut stolen = g.clone();
    stolen.change_controller(stolen.object_ref(sixth), Q);
    settle(&mut stolen);
    assert!(!stolen.object_view(sixth).is_creature());
    assert_eq!(stats(&stolen, advocate), (2, 3));
    passes(&mut g);
    let mut declined = g.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert!(!declined.object_view(sixth).is_creature());
    branch(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.current_kinds(sixth), LAND_KIND | CREATURE_KIND);
    assert!(g.has_subtype(sixth, "Island") && g.has_subtype(sixth, "Elemental"));
    assert_eq!(stats(&g, sixth), (5, 5));
    assert_eq!(stats(&g, ally), (2, 2));
    assert!(!g.keywords(ally).contains(Keywords::VIGILANCE));
    assert!(
        g.keywords(sixth)
            .contains(Keywords::VIGILANCE.union(Keywords::HASTE))
    );
    let mut combat = g.clone();
    combat.state.step = Step::Attackers;
    combat.state.pending = Pending::Attackers;
    act(&mut combat, Action::Attack { card: sixth });
    act(&mut combat, Action::FinishAttackers);
    assert!(!combat.object_view(sixth).tapped);
    act(&mut combat, Action::TapMana { card: sixth });
    let second = enter(&mut g, "Sylvan Advocate");
    assert_eq!(stats(&g, sixth), (7, 7));
    assert_eq!(stats(&g, second), (4, 5));
    assert_eq!(stats(&g, advocate), (4, 5));
    g.move_object(lands[0], Zone::Graveyard);
    assert_eq!(stats(&g, advocate), (2, 3));
    assert_eq!(stats(&g, sixth), (3, 3));
    g.move_object(embodiment, Zone::Hand);
    assert!(!g.keywords(sixth).contains(Keywords::VIGILANCE));
    assert!(g.keywords(sixth).contains(Keywords::HASTE));
    g.finish_cleanup();
    assert!(!g.object_view(sixth).is_creature());
    assert!(g.has_subtype(sixth, "Island"));
    assert!(!g.has_subtype(sixth, "Elemental"));
}

#[test]
fn wildborn_add_a_land_play_and_return_a_borrowed_mana_source_for_trample() {
    let mut g = scenario(P);
    let wildborn = enter(&mut g, "Mina and Denn, Wildborn");
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    assert_eq!(stats(&g, wildborn), (4, 4));
    let mountain = put(&mut g, Q, "Mountain", Zone::Battlefield);
    reject(&mut g, ability(wildborn, 0));
    let [first, second, third] = [(); 3].map(|_| put(&mut g, P, "Forest", Zone::Hand));
    act(&mut g, Action::PlayLand { card: first });
    let mut removed = g.clone();
    removed.move_object(wildborn, Zone::Graveyard);
    reject(&mut removed, Action::PlayLand { card: second });
    act(&mut g, Action::PlayLand { card: second });
    reject(&mut g, Action::PlayLand { card: third });
    g.change_controller(g.object_ref(mountain), P);
    g.state.players[0].mana = [0; 6];
    act(&mut g, ability(wildborn, 0));
    aim(&mut g, Target::Card(enemy));
    let object = g.object_ref(mountain);
    act(&mut g, Action::ChooseAdditionalCost { object });
    act(&mut g, Action::TapMana { card: mountain });
    act(&mut g, Action::TapMana { card: first });
    branch(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 1, 0],
        },
    );
    assert_eq!(g.object_view(mountain).zone, Zone::Hand);
    assert_eq!(g.hand_count(Q), 1);
    assert!(!g.keywords(enemy).contains(Keywords::TRAMPLE));
    settle(&mut g);
    assert!(g.keywords(enemy).contains(Keywords::TRAMPLE));
    g.finish_cleanup();
    assert!(!g.keywords(enemy).contains(Keywords::TRAMPLE));
}

#[test]
fn nissas_loyalty_makes_a_plant_boosts_only_allies_or_cashes_in_the_land_count() {
    let mut g = scenario(P);
    let [first, second] =
        ["Hill Giant", "Bear Cub"].map(|name| put(&mut g, P, name, Zone::Battlefield));
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let nissa = enter(&mut g, "Nissa, Voice of Zendikar");
    assert_eq!(g.counter_count(nissa, CounterKind::Loyalty), 3);
    reject(&mut g, ability(nissa, 2));
    let mut plant = g.clone();
    activate(&mut plant, nissa, 0);
    assert_eq!(plant.counter_count(nissa, CounterKind::Loyalty), 4);
    settle(&mut plant);
    let created = tokens(&plant, P, Card::from_catalogue_id(5682));
    assert_eq!(created.len(), 1);
    let id = created[0];
    assert_eq!(stats(&plant, id), (0, 1));
    assert!(plant.has_subtype(id, "Plant"));
    assert_eq!(plant.object_view(id).colors, colors::GREEN);
    reject(&mut plant, ability(nissa, 1));
    let mut team = g.clone();
    activate(&mut team, nissa, 1);
    assert_eq!(team.counter_count(nissa, CounterKind::Loyalty), 1);
    settle(&mut team);
    for id in [first, second] {
        assert_eq!(team.counter_count(id, CounterKind::PlusOne), 1);
    }
    assert_eq!(team.counter_count(enemy, CounterKind::PlusOne), 0);
    g.add_counter(nissa, CounterKind::Loyalty, 4);
    put(&mut g, P, "Leyline of Hope", Zone::Battlefield);
    put(&mut g, Q, "Island", Zone::Battlefield);
    let lands = [(); 4].map(|_| put(&mut g, P, "Forest", Zone::Battlefield));
    activate(&mut g, nissa, 2);
    assert_eq!(g.object_view(nissa).zone, Zone::Graveyard);
    g.move_object(lands[0], Zone::Hand);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 24);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 3);
}

#[test]
fn oath_looks_privately_reveals_only_the_pick_and_fixes_mana_only_for_walkers() {
    for name in ["Bear Cub", "Mountain", "Jace, Wielder of Mysteries"] {
        let mut g = scenario(P);
        let deep = put(&mut g, P, "Island", Zone::Library);
        let [spell, gear, pick] =
            ["Shock", "Bone Saw", name].map(|n| put(&mut g, P, n, Zone::Library));
        let oath = play(&mut g, "Oath of Nissa", None);
        passes(&mut g);
        passes(&mut g);
        assert!(g.observe(Q).library_selection.is_none());
        for card in [deep, spell, gear] {
            reject(&mut g, Action::SelectLibrary { card });
        }
        let mut decline = g.clone();
        act(&mut decline, Action::FinishLibrarySelection);
        for card in [gear, pick, spell] {
            act(&mut decline, Action::OrderLibraryBottom { card });
        }
        settle(&mut decline);
        assert_eq!(decline.hand_count(P), 0);
        assert_eq!(&decline.state.players[0].library[..3], &[spell, pick, gear]);
        assert!(decline.observe(Q).known_hand.is_empty());
        branch(&mut g, Action::SelectLibrary { card: pick });
        act(&mut g, Action::FinishLibrarySelection);
        for card in [spell, gear] {
            act(&mut g, Action::OrderLibraryBottom { card });
        }
        settle(&mut g);
        assert_eq!(g.object_view(pick).zone, Zone::Hand);
        assert_eq!(&g.state.players[0].library[..2], &[gear, spell]);
        assert!(g.observe(Q).known_hand.contains(&g.object_ref(pick)));
        assert!(
            g.observe(Q)
                .objects
                .iter()
                .all(|o| ![spell, gear].contains(&o.id))
        );
        if name == "Jace, Wielder of Mysteries" {
            let payment = [0, 0, 0, 0, 0, 4];
            g.state.players[0].mana = payment;
            let ordinary = put(&mut g, P, "Divination", Zone::Hand);
            reject(&mut g, Action::AnnounceCast { card: ordinary });
            let mut gone = g.clone();
            gone.move_object(oath, Zone::Hand);
            reject(&mut gone, Action::AnnounceCast { card: pick });
            act(&mut g, Action::AnnounceCast { card: pick });
            branch(&mut g, Action::PayCosts { payment });
            settle(&mut g);
            assert!(g.on_battlefield(pick));
            assert_eq!(g.state.players[0].mana, [0; 6]);
        }
    }
}

#[test]
fn resurgent_adds_one_matching_land_mana_and_draws_even_for_a_countered_creature() {
    let mut g = scenario(P);
    enter(&mut g, "Zendikar Resurgent");
    let forest = put(&mut g, P, "Forest", Zone::Battlefield);
    let wastes = put(&mut g, P, "Wastes", Zone::Battlefield);
    g.create_tokens(P, SCION, 1, false);
    let token = tokens(&g, P, SCION)[0];
    g.state.players[0].mana = [0; 6];
    act(&mut g, Action::TapMana { card: forest });
    act(&mut g, colorless_mana(wastes));
    assert_eq!(g.state.players[0].mana, [0, 0, 0, 0, 2, 2]);
    act(&mut g, colorless_mana(token));
    assert_eq!(g.state.players[0].mana, [0, 0, 0, 0, 2, 3]);
    enter(&mut g, "Bone Saw");
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    let creature = play(&mut g, "Bear Cub", None);
    assert_eq!(g.state.stack.len(), 2);
    act(&mut g, Action::Pass);
    play(&mut g, "Essence Scatter", Some(Target::Spell(creature)));
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(g.state.players[1].cards_drawn_this_turn, 0);
}

#[test]
fn bonds_draws_and_removes_protection_only_from_current_opposing_creatures() {
    let mut g = scenario(P);
    let own = put(&mut g, P, "Slippery Bogle", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Slippery Bogle", Zone::Battlefield);
    let knight = put(&mut g, Q, "Knight of Malice", Zone::Battlefield);
    let land = put(&mut g, Q, "Darksteel Citadel", Zone::Battlefield);
    let bonds = enter(&mut g, "Bonds of Mortality");
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    // The Knight's printed hexproof from white is a qualified static ability.
    // Check an opposing white spell against the same incarnation in each window.
    let strike = hand(&mut g, P, "Defiant Strike");
    let try_strike = |game: &Game, legal: bool| {
        let mut probe = game.clone();
        if probe.actor() == Some(Q) {
            act(&mut probe, Action::Pass);
        }
        assert_eq!(probe.actor(), Some(P));
        probe.state.players[0].mana = ManaCost::WHITE.colored;
        act(&mut probe, Action::AnnounceCast { card: strike });
        if legal {
            let power = stats(&probe, knight).0;
            branch(&mut probe, target(knight));
            pay(&mut probe);
            settle(&mut probe);
            assert_eq!(stats(&probe, knight).0, power + 1);
        } else {
            reject(&mut probe, target(knight));
        }
    };
    try_strike(&g, false);
    g.state.players[0].mana = [0, 0, 0, 0, 1, 0];
    activate(&mut g, bonds, 0);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    let taunter = put(&mut g, Q, "Brash Taunter", Zone::Battlefield);
    settle(&mut g);
    assert!(g.keywords(own).contains(Keywords::HEXPROOF));
    assert!(g.keywords(land).contains(Keywords::INDESTRUCTIBLE));
    assert!(!g.keywords(taunter).contains(Keywords::INDESTRUCTIBLE));
    assert!(!g.keywords(enemy).contains(Keywords::HEXPROOF));
    try_strike(&g, true);
    assert!(g.keywords(knight).contains(Keywords::FIRST_STRIKE));
    let late = put(&mut g, Q, "Slippery Bogle", Zone::Battlefield);
    assert!(g.keywords(late).contains(Keywords::HEXPROOF));
    act(&mut g, Action::Pass);
    play(&mut g, "Heroic Intervention", None);
    settle(&mut g);
    assert!(g.keywords(enemy).contains(Keywords::HEXPROOF));
    g.finish_cleanup();
    assert!(g.keywords(taunter).contains(Keywords::INDESTRUCTIBLE));
    try_strike(&g, false);
}

#[test]
fn jori_counts_the_cast_before_entry_and_draws_for_the_second_spell_each_turn() {
    let mut g = scenario(P);
    let jori = enter(&mut g, "Jori En, Ruin Diver");
    assert_eq!(stats(&g, jori), (2, 3));
    let land = put(&mut g, P, "Forest", Zone::Hand);
    act(&mut g, Action::PlayLand { card: land });
    assert!(g.state.stack.is_empty());
    let second = play(&mut g, "Hill Giant", None);
    act(&mut g, Action::Pass);
    play(&mut g, "Essence Scatter", Some(Target::Spell(second)));
    settle(&mut g);
    assert_eq!(g.object_view(second).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    enter(&mut g, "Bone Saw");
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    g.state.active = Q;
    g.begin_turn();
    assert_eq!(g.actor(), Some(Q));
    g.state.players[0].mana = [0, 0, 0, 2, 0, 0];
    for drawn in [0, 1] {
        act(&mut g, Action::Pass);
        play(&mut g, "Shock", Some(Target::Player(Q)));
        settle(&mut g);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, drawn);
    }
    assert_eq!(g.state.players[1].life, 16);
}

#[test]
fn reflector_bans_the_bounced_creatures_owner_for_one_turn_even_after_leaving() {
    let mut g = scenario(P);
    let stolen = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    g.change_controller(g.object_ref(stolen), Q);
    let copy = put(&mut g, P, "Bear Cub", Zone::Hand);
    let other = put(&mut g, P, "Grizzly Bears", Zone::Hand);
    let mage = play(&mut g, "Reflector Mage", None);
    passes(&mut g);
    assert_eq!(stats(&g, mage), (2, 3));
    reject(&mut g, target(mage));
    reject(&mut g, Action::FinishTargets);
    aim(&mut g, Target::Card(stolen));
    let mut stale = g.clone();
    stale.move_object(stolen, Zone::Exile);
    stale.move_object(stolen, Zone::Battlefield);
    stale.change_controller(stale.object_ref(stolen), Q);
    settle(&mut stale);
    assert!(stale.on_battlefield(stolen));
    assert!(stale.observe(P).owner_cast_prohibitions.is_empty());
    g.move_object(mage, Zone::Exile);
    settle(&mut g);
    assert_eq!(g.object_view(stolen).zone, Zone::Hand);
    assert_eq!(g.object_view(stolen).owner, P);
    for card in [stolen, copy] {
        reject(&mut g, Action::AnnounceCast { card });
    }
    cast(&mut g, other, None);
    settle(&mut g);
    assert!(g.on_battlefield(other));
    g.state.active = Q;
    g.begin_turn();
    assert_eq!(g.observe(Q).owner_cast_prohibitions.len(), 1);
    g.state.active = P;
    g.begin_turn();
    assert!(g.observe(Q).owner_cast_prohibitions.is_empty());
    g.state.step = Step::Main1;
    g.state.players[0].mana = [0, 0, 0, 0, 2, 0];
    cast(&mut g, stolen, None);
    settle(&mut g);
    assert!(g.on_battlefield(stolen));
}

#[test]
fn hunter_stacks_temporary_boosts_only_on_the_original_creature() {
    let mut g = scenario(P);
    let hunter = enter(&mut g, "Relentless Hunter");
    assert_eq!(stats(&g, hunter), (3, 3));
    assert!(!g.keywords(hunter).contains(Keywords::TRAMPLE));
    g.state.players[0].mana = [0, 0, 0, 1, 1, 0];
    reject(&mut g, ability(hunter, 0));
    g.state.players[0].mana = [0, 0, 0, 2, 2, 2];
    for _ in 0..2 {
        act(&mut g, ability(hunter, 0));
        act(
            &mut g,
            Action::PayCosts {
                payment: [0, 0, 0, 1, 1, 1],
            },
        );
    }
    let mut stale = g.clone();
    stale.move_object(hunter, Zone::Exile);
    stale.move_object(hunter, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stats(&stale, hunter), (3, 3));
    assert!(!stale.keywords(hunter).contains(Keywords::TRAMPLE));
    settle(&mut g);
    assert_eq!(stats(&g, hunter), (5, 5));
    assert!(g.keywords(hunter).contains(Keywords::TRAMPLE));
    g.finish_cleanup();
    assert_eq!(stats(&g, hunter), (3, 3));
    assert!(!g.keywords(hunter).contains(Keywords::TRAMPLE));
}

#[test]
fn stormchaser_attacks_immediately_and_prowess_counts_artifacts_and_instants() {
    let mut g = scenario(P);
    let mage = enter(&mut g, "Stormchaser Mage");
    let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    assert!(
        g.keywords(mage)
            .contains(Keywords::FLYING.union(Keywords::HASTE))
    );
    enter(&mut g, "Ornithopter");
    assert_eq!(stats(&g, mage), (1, 3));
    enter(&mut g, "Bone Saw");
    assert_eq!(stats(&g, mage), (2, 4));
    play(&mut g, "Shock", Some(Target::Player(Q)));
    settle(&mut g);
    assert_eq!(stats(&g, mage), (3, 5));
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: mage });
    act(&mut g, Action::FinishAttackers);
    passes(&mut g);
    reject(
        &mut g,
        Action::Block {
            attacker: mage,
            blocker,
        },
    );
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!(g.state.players[1].life, 15);
    g.finish_cleanup();
    assert_eq!(stats(&g, mage), (1, 3));
}

#[test]
fn trainers_boost_only_others_once_per_provider_with_any_controlled_equipment() {
    let mut g = scenario(P);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    put(&mut g, Q, "Short Bow", Zone::Battlefield);
    let trainer = enter(&mut g, "Weapons Trainer");
    assert_eq!(stats(&g, ally), (2, 2));
    assert_eq!(stats(&g, trainer), (3, 2));
    let first = enter(&mut g, "Bone Saw");
    assert_eq!(stats(&g, ally), (3, 2));
    assert_eq!(stats(&g, trainer), (3, 2));
    let second = enter(&mut g, "Short Bow");
    assert_eq!(stats(&g, ally), (3, 2));
    let other = enter(&mut g, "Weapons Trainer");
    assert_eq!(stats(&g, enemy), (3, 3));
    for id in [ally, trainer, other] {
        assert_eq!(stats(&g, id), (4, 2));
    }
    g.move_object(first, Zone::Graveyard);
    assert_eq!(stats(&g, ally), (4, 2));
    g.change_controller(g.object_ref(second), Q);
    assert_eq!(stats(&g, ally), (2, 2));
    assert_eq!(stats(&g, other), (3, 2));
}
