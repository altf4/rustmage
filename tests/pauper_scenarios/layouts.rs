//! Verify non-normal cards from both sides of the physical identity.
use crate::flows::{
    advance, announce_activation, attack, choose_targets, resolve, start_step, tokens,
};
use crate::keywords::{pass_pair, pay_activation, triggered};
use crate::support::*;
use crate::triggered::play;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

fn adventure(g: &mut Game, name: &str, targets: &[Target]) -> CardId {
    let card = put(g, P, name, Zone::Hand);
    let physical = g.object_view(card).card;
    let inset = physical.adventure_spell().unwrap();
    let (front, spell) = name.split_once(" // ").unwrap();
    assert_eq!(physical.name(), front);
    assert_eq!(inset.name(), spell);
    assert_eq!(inset.adventure_parent(), Some(physical));
    act(g, Action::AnnounceAdventure { card });
    choose_targets(g, targets);
    pay(g);
    card
}

fn recast(g: &mut Game, card: CardId) {
    resolve(g);
    assert_eq!(g.object_view(card).zone, Zone::Exile);
    act(g, Action::AnnounceExile { card });
    pay(g);
    resolve(g);
    assert!(g.on_battlefield(card));
}

#[test]
fn the_hippogriff_grants_flight_only_to_ground_attackers() {
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let idle = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let bird = adventure(
        &mut g,
        "Blessed Hippogriff // Tyr's Blessing",
        &[Target::Card(bear)],
    );
    recast(&mut g, bird);
    assert!(g.keywords(bear).contains(Keywords::INDESTRUCTIBLE));
    assert!(g.keywords(bird).contains(Keywords::FLYING));
    g.state.objects[bird as usize].summoning_sick = false;
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    for card in [bear, bird] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    for id in [idle, bird] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    triggered(&mut g, &[Target::Card(bear)]);
    assert!(g.keywords(bear).contains(Keywords::FLYING));
}

#[test]
fn deflection_readies_the_attacker_and_linnorm_excludes_small_blockers() {
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    g.state.objects[bear as usize].tapped = true;
    let small = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let large = put(&mut g, Q, "Bag End Porter", Zone::Battlefield);
    let id = adventure(
        &mut g,
        "Dread Linnorm // Scale Deflection",
        &[Target::Card(bear)],
    );
    recast(&mut g, id);
    assert!(!g.object_view(bear).tapped);
    assert_eq!(stats(&g, bear), (4, 4));
    assert!(g.keywords(bear).contains(Keywords::HEXPROOF));
    assert!(!g.can_block_pair(small, id));
    assert!(g.can_block_pair(large, id));
}

#[test]
fn web_shot_needs_a_flying_target() {
    let mut g = scenario(P);
    let fly = put(&mut g, Q, "Shimmerscale Drake", Zone::Battlefield);
    let ground = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let card = put(&mut g, P, "Ettercap // Web Shot", Zone::Hand);
    act(&mut g, Action::AnnounceAdventure { card });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(ground),
        },
    );
    choose_targets(&mut g, &[Target::Card(fly)]);
    pay(&mut g);
    recast(&mut g, card);
    assert_eq!(g.object_view(fly).zone, Zone::Graveyard);
    assert!(g.keywords(card).contains(Keywords::REACH));
}

#[test]
fn sweep_damages_only_opposing_creatures() {
    let mut g = scenario(P);
    let ally = put(&mut g, P, "Savannah Lions", Zone::Battlefield);
    let foe = put(&mut g, Q, "Savannah Lions", Zone::Battlefield);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let id = adventure(&mut g, "Fang Dragon // Forktail Sweep", &[]);
    recast(&mut g, id);
    assert!(g.on_battlefield(ally));
    assert_eq!(g.object_view(foe).zone, Zone::Graveyard);
    assert_eq!(g.object_view(bear).damage, 1);
    assert_eq!(g.state.players[Q.index()].life, 20);
    assert!(g.keywords(id).contains(Keywords::FLYING));
}

#[test]
fn decay_mills_four_and_slaad_checks_creature_count() {
    let mut g = scenario(P);
    let mut last = 0;
    for _ in 0..4 {
        last = put(&mut g, P, "Bear Cub", Zone::Library);
    }
    let id = adventure(&mut g, "Gray Slaad // Entropic Decay", &[]);
    recast(&mut g, id);
    assert_eq!(g.state.players[P.index()].library.len(), 8);
    assert_eq!(g.object_view(last).zone, Zone::Graveyard);
    for kw in [Keywords::MENACE, Keywords::DEATHTOUCH] {
        assert!(g.keywords(id).contains(kw));
    }
    g.move_object(last, Zone::Hand);
    for kw in [Keywords::MENACE, Keywords::DEATHTOUCH] {
        assert!(!g.keywords(id).contains(kw));
    }
}

#[test]
fn coils_exiles_artifacts_or_enchantments_and_naga_prevents_damage() {
    for name in ["Manakin", "Glorious Anthem"] {
        let mut g = scenario(P);
        let target = put(&mut g, Q, name, Zone::Battlefield);
        let id = adventure(
            &mut g,
            "Guardian Naga // Banishing Coils",
            &[Target::Card(target)],
        );
        recast(&mut g, id);
        assert_eq!(g.object_view(target).zone, Zone::Exile);
        assert!(g.keywords(id).contains(Keywords::VIGILANCE));
        for (owner, damage) in [(P, 0), (Q, 2)] {
            g.state.active = owner;
            g.state.priority = owner;
            let shock = put(&mut g, owner, "Shock", Zone::Hand);
            cast(&mut g, shock, Some(Target::Card(id)));
            resolve(&mut g);
            assert_eq!(g.object_view(id).damage, damage);
        }
    }
}

#[test]
fn rescue_enables_a_pegasus_on_the_same_turn() {
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let prior = g.object_ref(bear);
    let id = adventure(
        &mut g,
        "Pegasus Guardian // Rescue the Foal",
        &[Target::Card(bear)],
    );
    recast(&mut g, id);
    assert!(g.on_battlefield(bear));
    assert_ne!(prior, g.object_ref(bear));
    assert!(g.keywords(id).contains(Keywords::FLYING));
    start_step(&mut g, Step::End);
    resolve(&mut g);
    let produced = tokens(&g, P, Card::from_catalogue_id(16565));
    assert_eq!(produced.len(), 1);
    assert!(g.has_subtype(produced[0], "Pegasus"));
    assert_eq!(stats(&g, produced[0]), (1, 1));
    assert!(g.keywords(produced[0]).contains(Keywords::FLYING));
}

#[test]
fn ingress_aids_two_attackers_and_hag_weakens_opposing_creatures() {
    let mut g = scenario(P);
    let a = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let b = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, Q, "Bag End Porter", Zone::Battlefield);
    let id = adventure(
        &mut g,
        "Sea Hag // Aquatic Ingress",
        &[Target::Card(a), Target::Card(b)],
    );
    recast(&mut g, id);
    assert_eq!(stats(&g, foe).0, 0);
    for card in [a, b] {
        assert_eq!(stats(&g, card), (3, 2));
        assert!(!g.can_block_pair(foe, card));
    }
    assert!(g.can_block_pair(foe, id));
}

#[test]
fn the_wave_turns_on_serpent_evasion() {
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let prior = put(&mut g, P, "Sword Coast Serpent", Zone::Battlefield);
    assert!(g.can_block_pair(foe, prior));
    let card = adventure(
        &mut g,
        "Sword Coast Serpent // Capsizing Wave",
        &[Target::Card(bear)],
    );
    recast(&mut g, card);
    assert_eq!(g.object_view(bear).zone, Zone::Hand);
    assert!(!g.can_block_pair(foe, prior));
    assert!(!g.can_block_pair(foe, card));
}

#[test]
fn augury_can_bottom_the_top_card_before_drawing() {
    let mut g = scenario(P);
    let draw = put(&mut g, P, "Bear Cub", Zone::Library);
    let card = put(&mut g, P, "Island", Zone::Library);
    let id = adventure(&mut g, "Young Blue Dragon // Sand Augury", &[]);
    pass_pair(&mut g);
    act(
        &mut g,
        Action::ArrangeLibrary {
            card,
            destination: LibraryDestination::Bottom,
        },
    );
    recast(&mut g, id);
    assert_eq!(g.object_view(draw).zone, Zone::Hand);
    assert_eq!(g.state.players[P.index()].library.first(), Some(&card));
    assert!(g.keywords(id).contains(Keywords::FLYING));
}

#[test]
fn bathe_creates_a_treasure_before_casting_the_dragon() {
    let mut g = scenario(P);
    let id = adventure(&mut g, "Young Red Dragon // Bathe in Gold", &[]);
    recast(&mut g, id);
    assert_eq!(tokens(&g, P, crate::flows::TREASURE).len(), 1);
    assert!(g.keywords(id).contains(Keywords::FLYING));
    g.state.active = Q;
    assert!(!g.can_be_blocker(id));
}

#[test]
fn chosen_needs_another_untapped_vampire() {
    let mut g = scenario(P);
    let id = put(
        &mut g,
        P,
        "Chosen of Markov // Markov's Servant",
        Zone::Battlefield,
    );
    let rival = put(&mut g, Q, "Vampire Interloper", Zone::Battlefield);
    let partner = put(&mut g, P, "Vampire Interloper", Zone::Battlefield);
    let human = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    announce_activation(&mut g, id, 0);
    for other in [rival, human] {
        let object = g.object_ref(other);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    let object = g.object_ref(partner);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    assert!(g.object_view(partner).tapped && g.object_view(id).tapped);
    resolve(&mut g);
    assert_eq!(stats(&g, id), (4, 4));
    assert!(g.has_subtype(id, "Vampire"));
    assert!(!g.has_subtype(id, "Human"));
}

#[test]
fn conduits_delay_their_mana_until_main_two() {
    for (transform, production) in [(false, [0, 0, 0, 1, 0, 0]), (true, [0, 0, 0, 0, 0, 2])] {
        let mut g = scenario(P);
        let id = put(
            &mut g,
            P,
            "Conduit of Storms // Conduit of Emrakul",
            Zone::Battlefield,
        );
        if transform {
            pay_activation(&mut g, id, 0, [0, 0, 0, 2, 0, 3], None);
            resolve(&mut g);
            assert_eq!(stats(&g, id), (5, 4));
        }
        attack(&mut g, id);
        advance(&mut g, |g| g.state.step == Step::EndCombat);
        assert_eq!(g.state.players[P.index()].mana, [0; 6]);
        advance(&mut g, |g| g.state.step == Step::Main2);
        resolve(&mut g);
        assert_eq!(g.state.players[P.index()].mana, production);
    }
}

#[test]
fn sentry_transforms_on_another_controlled_death() {
    let mut g = scenario(P);
    let id = put(
        &mut g,
        P,
        "Thraben Sentry // Thraben Militia",
        Zone::Battlefield,
    );
    for owner in [Q, P] {
        let bear = put(&mut g, owner, "Bear Cub", Zone::Battlefield);
        g.move_object(bear, Zone::Graveyard);
        triggered(&mut g, &[]);
        if owner == Q {
            assert!(g.keywords(id).contains(Keywords::VIGILANCE));
            assert_eq!(stats(&g, id), (2, 2));
        } else {
            assert!(!g.keywords(id).contains(Keywords::VIGILANCE));
            assert!(g.keywords(id).contains(Keywords::TRAMPLE));
            assert_eq!(stats(&g, id), (5, 4));
        }
    }
}

#[test]
fn captive_changes_mana_production() {
    for (transform, production) in [(false, [0, 0, 0, 0, 1, 0]), (true, [0, 0, 0, 0, 0, 2])] {
        let mut g = scenario(P);
        let card = put(
            &mut g,
            P,
            "Ulvenwald Captive // Ulvenwald Abomination",
            Zone::Battlefield,
        );
        if transform {
            pay_activation(&mut g, card, 1, [0, 0, 0, 0, 2, 5], None);
            resolve(&mut g);
            assert_eq!(stats(&g, card), (4, 6));
        }
        assert_eq!(g.keywords(card).contains(Keywords::DEFENDER), !transform);
        g.state.players[P.index()].mana = [0; 6];
        act(
            &mut g,
            Action::ActivateMana {
                card,
                ability: 0,
                payment: [0; 6],
                production,
                counter_payment: Counters::default(),
            },
        );
        assert!(g.object_view(card).tapped);
        assert_eq!(g.state.players[P.index()].mana, production);
    }
}

#[test]
fn the_pack_keeps_the_first_pump_through_transformation() {
    let mut g = scenario(P);
    let id = put(
        &mut g,
        P,
        "Vildin-Pack Outcast // Dronepack Kindred",
        Zone::Battlefield,
    );
    for (ability, payment, after) in [
        (0, [0, 0, 0, 1, 0, 0], (5, 3)),
        (1, [0, 0, 0, 2, 0, 5], (6, 6)),
        (0, [0, 0, 0, 0, 0, 1], (7, 6)),
    ] {
        pay_activation(&mut g, id, ability, payment, None);
        resolve(&mut g);
        assert_eq!(stats(&g, id), after);
        assert!(g.keywords(id).contains(Keywords::TRAMPLE));
    }
}

fn split(card: CardId, half: SplitHalf) -> Action {
    Action::AnnounceSplit {
        card,
        half,
        method: CastMethod::Normal,
        flash_surcharge: false,
    }
}

#[test]
fn dead_and_gone_use_different_targets_and_costs() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Dead // Gone", Zone::Hand);
    let own = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    assert_eq!(g.object_view(card).card.fixed_mana_value(), 4);
    let mut dead = g.clone();
    act(&mut dead, split(card, SplitHalf::Left));
    choose_targets(&mut dead, &[Target::Card(own)]);
    act(
        &mut dead,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    resolve(&mut dead);
    assert_eq!(dead.object_view(own).zone, Zone::Graveyard);
    act(&mut g, split(card, SplitHalf::Right));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    choose_targets(&mut g, &[Target::Card(foe)]);
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 2],
        },
    );
    resolve(&mut g);
    assert_eq!(g.object_view(foe).zone, Zone::Hand);
}

#[test]
fn fire_divides_damage_and_ice_taps_and_draws() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Fire // Ice", Zone::Hand);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let land = put(&mut g, P, "Island", Zone::Battlefield);
    let mut fire = g.clone();
    act(&mut fire, split(card, SplitHalf::Left));
    choose_targets(&mut fire, &[Target::Card(bear), Target::Player(Q)]);
    for _ in 0..2 {
        act(&mut fire, Action::AllocateTargetAmount { amount: 1 });
    }
    act(
        &mut fire,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 1],
        },
    );
    resolve(&mut fire);
    assert_eq!(fire.object_view(bear).damage, 1);
    assert_eq!(fire.state.players[Q.index()].life, 19);
    act(&mut g, split(card, SplitHalf::Right));
    choose_targets(&mut g, &[Target::Card(land)]);
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 1, 0, 0, 0, 1],
        },
    );
    resolve(&mut g);
    assert!(g.object_view(land).tapped);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn rats_and_scavengers_meld_and_buff_other_attackers() {
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let rats = put(&mut g, P, "Graf Rats", Zone::Graveyard);
    let big = put(&mut g, P, "Bag End Porter", Zone::Graveyard);
    let scavengers = play(&mut g, "Midnight Scavengers");
    pass_pair(&mut g);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(big),
        },
    );
    triggered(&mut g, &[Target::Card(rats)]);
    assert_eq!(g.object_view(rats).zone, Zone::Hand);
    cast(&mut g, rats, None);
    resolve(&mut g);
    start_step(&mut g, Step::BeginCombat);
    let mut missing = g.clone();
    missing.move_object(scavengers, Zone::Hand);
    resolve(&mut missing);
    assert!(missing.observe(P).melded_permanents.is_empty());
    assert!(missing.on_battlefield(rats));
    triggered(&mut g, &[]);
    assert_eq!(g.observe(P).melded_permanents.len(), 1);
    assert_eq!(g.object_view(rats).card.name(), "Chittering Host");
    assert_eq!(stats(&g, rats), (5, 6));
    assert!(g.keywords(rats).contains(Keywords::HASTE));
    assert_eq!(stats(&g, bear), (3, 2));
    for id in [bear, rats] {
        assert!(g.keywords(id).contains(Keywords::MENACE));
    }
    let murder = put(&mut g, P, "Murder", Zone::Hand);
    cast(&mut g, murder, Some(Target::Card(rats)));
    pass_pair(&mut g);
    choose(&mut g, |a| matches!(a, Action::ChooseMeldOrder { .. }));
    resolve(&mut g);
    for id in [rats, scavengers] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
}
