//! OGW reprints with additional set-specific interactions and boundary cases.
use crate::{
    iko::{aim, branch},
    support::*,
};
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn spell(g: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let id = put(g, P, name, Zone::Hand);
    cast(g, id, target);
    settle(g);
    id
}
fn attack(g: &mut Game, attacker: CardId) {
    g.state.objects[attacker as usize].summoning_sick = false;
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(g, Action::Attack { card: attacker });
    act(g, Action::FinishAttackers);
    passes(g);
    assert_eq!(g.state.pending, Pending::Blockers);
}

#[test]
fn ayli_sacrifices_another_creature_for_its_last_toughness_or_exiles_at_ten_above_start() {
    let mut g = scenario(P);
    let ayli = spell(&mut g, "Ayli, Eternal Pilgrim", None);
    assert_eq!(stats(&g, ayli), (2, 3));
    assert!(g.object_view(ayli).keywords.contains(Keywords::DEATHTOUCH));
    let activate = |ability| Action::AnnounceActivate {
        card: ayli,
        ability,
        counter_payment: Counters::default(),
    };
    reject(&mut g, activate(0));
    let crab = put(&mut g, P, "Ancient Crab", Zone::Battlefield);
    g.add_counter(crab, CounterKind::PlusOne, 1);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 1];
    g.state.players[0].life = 24;
    act(&mut g, activate(0));
    let bad = g.object_ref(ayli);
    reject(&mut g, Action::ChooseAdditionalCost { object: bad });
    let object = g.object_ref(crab);
    branch(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    assert_eq!(g.object_view(crab).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 30);
    let land = put(&mut g, Q, "Wastes", Zone::Battlefield);
    let protector = put(&mut g, P, "Affa Protector", Zone::Battlefield);
    let target = put(&mut g, Q, "Seer's Lantern", Zone::Battlefield);
    g.state.players[0].mana = [1, 0, 1, 0, 0, 1];
    let mut short = g.clone();
    short.state.players[0].life = 29;
    reject(&mut short, activate(1));
    act(&mut g, activate(1));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    aim(&mut g, Target::Card(target));
    reject(&mut g, Action::ChooseAdditionalCost { object: bad });
    let object = g.object_ref(protector);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(g.object_view(protector).zone, Zone::Graveyard);
    g.state.players[0].life = 29;
    settle(&mut g);
    assert_eq!(g.object_view(target).zone, Zone::Exile);
}

#[test]
fn untamed_hunger_requires_two_blockers_only_while_attached() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Makindi Aeronaut", Zone::Battlefield);
    let aura = spell(&mut g, "Untamed Hunger", Some(Target::Card(attacker)));
    assert_eq!(stats(&g, attacker), (3, 4));
    assert!(
        g.object_view(attacker)
            .keywords
            .contains(Keywords::MENACE.union(Keywords::FLYING))
    );
    let first = put(&mut g, Q, "Netcaster Spider", Zone::Battlefield);
    let second = put(&mut g, Q, "Vampire Envoy", Zone::Battlefield);
    let mut ordinary = g.clone();
    ordinary.move_object(aura, Zone::Graveyard);
    assert_eq!(stats(&ordinary, attacker), (1, 3));
    assert!(
        !ordinary
            .object_view(attacker)
            .keywords
            .contains(Keywords::MENACE)
    );
    for game in [&mut g, &mut ordinary] {
        attack(game, attacker);
        act(
            game,
            Action::Block {
                attacker,
                blocker: first,
            },
        );
    }
    act(&mut ordinary, Action::FinishBlockers);
    reject(&mut g, Action::FinishBlockers);
    act(
        &mut g,
        Action::Block {
            attacker,
            blocker: second,
        },
    );
    act(&mut g, Action::FinishBlockers);
}

#[test]
fn pathwarden_stays_untapped_and_assigns_trample_after_lethal_damage() {
    let mut g = scenario(P);
    let attacker = spell(&mut g, "Tajuru Pathwarden", None);
    let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let view = g.object_view(attacker);
    assert_eq!(stats(&g, attacker), (5, 4));
    assert!(
        view.has_subtype("Ally")
            && view
                .keywords
                .contains(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    );
    attack(&mut g, attacker);
    assert!(!g.object_view(attacker).tapped);
    act(&mut g, Action::Block { attacker, blocker });
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    let target = Target::Card(blocker);
    assert_eq!(g.damage_assignment_range().unwrap().minimum, 2);
    reject(&mut g, Action::AssignDamage { target, amount: 1 });
    branch(&mut g, Action::AssignDamage { target, amount: 2 });
    assert_eq!(g.state.players[1].life, 17);
    assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
}

#[test]
fn loam_larva_can_find_wastes_but_not_another_colorless_land() {
    let mut g = scenario(P);
    let basic = put(&mut g, P, "Wastes", Zone::Library);
    let top = put(&mut g, P, "Unknown Shores", Zone::Library);
    let id = put(&mut g, P, "Loam Larva", Zone::Hand);
    cast(&mut g, id, None);
    passes(&mut g);
    passes(&mut g);
    assert_eq!(stats(&g, id), (1, 3));
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.state.players[0].library.last(), Some(&top));
    act(&mut g, Action::ChooseOptional { accept: true });
    reject(&mut g, Action::ChooseSearch { card: top });
    branch(&mut g, Action::ChooseSearch { card: basic });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert_eq!(g.state.players[0].library.last(), Some(&basic));
    assert_eq!(
        g.observe(Q).known_library_top[0].unwrap().card,
        Card::from_name("Wastes").unwrap()
    );
}

#[test]
fn settlement_can_tap_a_sick_envoy_and_still_triggers_its_life_gain() {
    let mut g = scenario(P);
    let envoy = spell(&mut g, "Vampire Envoy", None);
    let land = put(&mut g, P, "Holdout Settlement", Zone::Battlefield);
    assert_eq!(stats(&g, envoy), (1, 4));
    assert!(g.object_view(envoy).keywords.contains(Keywords::FLYING));
    assert!(g.state.objects[envoy as usize].summoning_sick);
    let production = [0, 0, 1, 0, 0, 0];
    g.state.players[0].mana = [0; 6];
    act(
        &mut g,
        Action::AnnounceMana {
            card: land,
            ability: 1,
            production,
            counter_payment: Counters::default(),
        },
    );
    let object = g.object_ref(envoy);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    assert!(g.object_view(land).tapped && g.object_view(envoy).tapped);
    assert_eq!(g.state.players[0].mana, production);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 21);
}

#[test]
fn sphinx_protects_friendly_sorceries_only_while_in_play() {
    let mut g = scenario(P);
    let sphinx = spell(&mut g, "Sphinx of the Final Word", None);
    assert_eq!(stats(&g, sphinx), (5, 5));
    assert!(
        g.object_view(sphinx)
            .keywords
            .contains(Keywords::HEXPROOF.union(Keywords::FLYING))
    );
    let mut opposing = g.clone();
    let shock = put(&mut opposing, Q, "Shock", Zone::Hand);
    act(&mut opposing, Action::Pass);
    cast(&mut opposing, shock, Some(Target::Player(P)));
    act(&mut opposing, Action::Pass);
    spell(&mut opposing, "Negate", Some(Target::Spell(shock)));
    assert_eq!(opposing.state.players[0].life, 20);
    let draw = put(&mut g, P, "Divination", Zone::Hand);
    let creature = put(&mut g, P, "Bear Cub", Zone::Hand);
    let negate = put(&mut g, Q, "Negate", Zone::Hand);
    cast(&mut g, creature, None);
    act(&mut g, Action::Pass);
    reject(&mut g, Action::AnnounceCast { card: negate });
    settle(&mut g);
    cast(&mut g, draw, None);
    act(&mut g, Action::Pass);
    cast(&mut g, negate, Some(Target::Spell(draw)));
    let mut gone = g.clone();
    gone.move_object(sphinx, Zone::Exile);
    settle(&mut gone);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
    assert_eq!(gone.state.players[0].cards_drawn_this_turn, 0);
}

#[test]
fn blocking_creature_is_saved_by_brute_strength_on_resolution() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    attack(&mut g, attacker);
    act(&mut g, Action::Block { attacker, blocker });
    act(&mut g, Action::FinishBlockers);
    let light = put(&mut g, P, "Searing Light", Zone::Hand);
    g.state.players[0].mana = [1, 0, 0, 0, 0, 0];
    cast(&mut g, light, Some(Target::Card(blocker)));
    let mut killed = g.clone();
    settle(&mut killed);
    assert_eq!(killed.object_view(blocker).zone, Zone::Graveyard);
    let pump = put(&mut g, Q, "Brute Strength", Zone::Hand);
    g.state.players[1].mana = [0, 0, 0, 1, 0, 1];
    act(&mut g, Action::Pass);
    cast(&mut g, pump, Some(Target::Card(blocker)));
    settle(&mut g);
    assert_eq!(stats(&g, blocker), (5, 3));
    assert!(g.object_view(blocker).keywords.contains(Keywords::TRAMPLE));
    g.finish_cleanup();
    assert_eq!(stats(&g, blocker), (2, 2));
    assert!(!g.object_view(blocker).keywords.contains(Keywords::TRAMPLE));
}

#[test]
fn hellion_can_damage_a_planeswalker_and_natural_state_stops_at_three() {
    let mut g = scenario(P);
    let walker = put(&mut g, Q, "Kaito, Cunning Infiltrator", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 4);
    let id = put(&mut g, P, "Cinder Hellion", Zone::Hand);
    cast(&mut g, id, None);
    passes(&mut g);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(id),
        },
    );
    aim(&mut g, Target::Card(walker));
    settle(&mut g);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 2);
    assert_eq!(stats(&g, id), (4, 4));
    assert!(g.object_view(id).keywords.contains(Keywords::TRAMPLE));
    let three = put(&mut g, Q, "Seer's Lantern", Zone::Battlefield);
    let four = put(&mut g, Q, "Lithoform Engine", Zone::Battlefield);
    let removal = put(&mut g, P, "Natural State", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: removal });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(four),
        },
    );
    aim(&mut g, Target::Card(three));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(three).zone, Zone::Graveyard);
    assert!(g.on_battlefield(four));
}

#[test]
fn entangler_gets_prowess_even_when_gambit_has_no_targets() {
    let mut g = scenario(P);
    let mage = spell(&mut g, "Umara Entangler", None);
    let crawler = spell(&mut g, "Hedron Crawler", None);
    assert_eq!(stats(&g, mage), (2, 1));
    assert_eq!(stats(&g, crawler), (0, 1));
    let gambit = put(&mut g, P, "Sparkmage's Gambit", Zone::Hand);
    let victim = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let mut one = g.clone();
    announce(&mut one, gambit, &[Target::Card(victim)]);
    settle(&mut one);
    assert_eq!(one.object_view(victim).damage, 1);
    announce(&mut g, gambit, &[]);
    settle(&mut g);
    assert_eq!(g.object_view(victim).damage, 0);
    assert_eq!(stats(&g, mage), (3, 2));
    let tap = Action::ActivateMana {
        card: crawler,
        ability: 0,
        production: [0, 0, 0, 0, 0, 1],
        counter_payment: Counters::default(),
        payment: [0; 6],
    };
    g.state.players[0].mana = [0; 6];
    reject(&mut g, tap.clone());
    g.state.objects[crawler as usize].summoning_sick = false;
    act(&mut g, tap);
    assert!(g.object_view(crawler).tapped);
    assert_eq!(g.state.players[0].mana, [0, 0, 0, 0, 0, 1]);
    g.finish_cleanup();
    assert_eq!(stats(&g, mage), (2, 1));
}

#[test]
fn pulse_returns_a_creature_to_its_owner_and_needs_a_live_target_to_gain_six() {
    let mut g = scenario(P);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Graveyard);
    let pulse = put(&mut g, P, "Pulse of Murasa", Zone::Hand);
    cast(&mut g, pulse, Some(Target::Card(bear)));
    let mut stale = g.clone();
    stale.move_object(bear, Zone::Exile);
    settle(&mut stale);
    assert_eq!(stale.object_view(bear).zone, Zone::Exile);
    assert_eq!(stale.state.players[0].life, 20);
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Hand);
    assert_eq!(g.object_view(bear).owner, Q);
    assert_eq!(g.state.players[0].life, 26);
    assert_eq!(g.state.players[1].life, 20);
}

#[test]
fn isolation_zone_can_take_an_opposing_enchantment_but_neither_an_artifact_nor_a_friendly_creature()
{
    let mut g = scenario(P);
    let enchantment = put(&mut g, Q, "Glorious Anthem", Zone::Battlefield);
    let artifact = put(&mut g, Q, "Bone Saw", Zone::Battlefield);
    let ours = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let zone = put(&mut g, P, "Isolation Zone", Zone::Hand);
    cast(&mut g, zone, None);
    passes(&mut g);
    for id in [ours, artifact] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    aim(&mut g, Target::Card(enchantment));
    settle(&mut g);
    assert_eq!(g.object_view(enchantment).zone, Zone::Exile);
    spell(&mut g, "Disenchant", Some(Target::Card(zone)));
    assert!(g.on_battlefield(enchantment));
    assert_eq!(g.object_view(enchantment).controller, Q);
}
