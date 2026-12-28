//! The remaining gold cards and each four-symbol hybrid spell.
use crate::gold_support::*;

const RANGER: &str = "Oakhame Ranger // Bring Back";

fn hybrid_cost(g: &mut Game, pool: Mana, activated: bool) {
    let choices = g.observe(P).cost_choices;
    let cost = choices
        .iter()
        .find(|option| option.cost.generic == 0 && option.cost.colored == pool)
        .unwrap_or_else(|| panic!("expected {pool:?} among {choices:?}"))
        .index;
    branch(
        g,
        if activated {
            Action::ChooseActivationCost { cost }
        } else {
            Action::ChooseSpellCost { cost }
        },
    );
}

fn hybrid_cast(g: &mut Game, card: CardId, action: Action, pool: Mana) {
    g.state.players[0].mana = pool;
    act(g, action);
    hybrid_cost(g, pool, false);
    if g.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Player(Q),
    }) {
        reject(
            g,
            Action::ChooseTarget {
                target: Target::Player(P),
            },
        );
        aim(g, Target::Player(Q));
    }
    payment(g, pool);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(g.object_view(card).zone, Zone::Stack);
}

#[test]
fn every_hybrid_spell_accepts_exactly_its_five_colored_splits() {
    for (name, a, b) in [
        ("Arcanist's Owl", 0, 1),
        ("Covetous Urge", 1, 2),
        ("Deathless Knight", 2, 4),
        ("Elite Headhunter", 2, 3),
        ("Fireborn Knight", 3, 0),
        ("Loch Dragon", 1, 3),
        (RANGER, 4, 0),
        ("Rampart Smasher", 3, 4),
        ("Resolute Rider", 0, 2),
        ("Thunderous Snapper", 4, 1),
    ] {
        let mut g = scenario(P);
        let card = hand(&mut g, name);
        let mut actions = vec![Action::AnnounceCast { card }];
        if name == RANGER {
            actions.push(Action::AnnounceAdventure { card });
        }
        for action in actions {
            g.state.players[0].mana = [0, 0, 0, 0, 0, 4];
            reject(&mut g, action.clone());
            g.state.players[0].mana[a] = 3;
            reject(&mut g, action.clone());
            for first in 0..=4 {
                let mut pool = [0; 6];
                pool[a] = first;
                pool[b] = 4 - first;
                hybrid_cast(&mut g.clone(), card, action.clone(), pool);
            }
        }
    }
}

#[test]
fn hunter_feeds_on_attack_and_block_then_spends_two_foods_for_one_card() {
    for attack_with_hunter in [true, false] {
        let mut g = scenario(if attack_with_hunter { P } else { Q });
        let hunter = field(&mut g, "Savvy Hunter");
        if attack_with_hunter {
            attack(&mut g, &[hunter]);
        } else {
            let attacker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
            attack(&mut g, &[attacker]);
            pass_pair(&mut g);
            act(
                &mut g,
                Action::Block {
                    attacker,
                    blocker: hunter,
                },
            );
            act(&mut g, Action::FinishBlockers);
        }
        settle(&mut g);
        let [first] = our_tokens(&g, "Food")[..] else {
            panic!("expected one Food")
        };
        if g.actor() != Some(P) {
            act(&mut g, Action::Pass);
        }
        reject(&mut g, activate(hunter, 0));
        let second = food(&mut g);
        act(&mut g, activate(hunter, 0));
        offer(&mut g, first);
        offer(&mut g, second);
        pay(&mut g);
        assert!(our_tokens(&g, "Food").is_empty());
        settle(&mut g);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    }
}

#[test]
fn shinechaser_gets_each_permanent_type_bonus_once() {
    let mut g = scenario(P);
    put(&mut g, Q, "Improbable Alliance", Zone::Battlefield);
    let card = summon(&mut g, "Shinechaser");
    assert!(
        g.keywords(card)
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    assert_eq!(stats(&g, card), (1, 1));
    let foods = [food(&mut g), food(&mut g)];
    assert_eq!(stats(&g, card), (2, 2));
    let enchantment = field(&mut g, "Improbable Alliance");
    assert_eq!(stats(&g, card), (3, 3));
    for meal in foods {
        g.move_object(meal, Zone::Exile);
    }
    assert_eq!(stats(&g, card), (2, 2));
    g.move_object(enchantment, Zone::Hand);
    assert_eq!(stats(&g, card), (1, 1));
}

#[test]
fn lance_has_a_knight_only_equip_and_a_full_price_equip() {
    let mut g = scenario(P);
    let lance = summon(&mut g, "Steelclaw Lance");
    let knight = field(&mut g, "Maraleaf Rider");
    let bear = field(&mut g, "Bear Cub");
    let foe = put(&mut g, Q, "Maraleaf Rider", Zone::Battlefield);
    for (ability, recipient, cost) in [(0, knight, 1), (1, bear, 3)] {
        let mut end = g.clone();
        end.state.step = Step::End;
        reject(&mut end, activate(lance, ability));
        act(&mut g, activate(lance, ability));
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(foe),
            },
        );
        if ability == 0 {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(bear),
                },
            );
        }
        aim(&mut g, Target::Card(recipient));
        payment(&mut g, [0, 0, 0, 0, 0, cost]);
        if ability == 0 {
            let mut transformed = g.clone();
            let aura = field(&mut transformed, "Kenrith's Transformation");
            transformed.state.objects[aura as usize].attached_to =
                Some(transformed.object_ref(knight));
            settle(&mut transformed);
            assert_eq!(stats(&transformed, knight), (3, 3));
        }
        settle(&mut g);
        assert_eq!(
            stats(&g, knight),
            if ability == 0 { (5, 3) } else { (3, 1) }
        );
        assert_eq!(stats(&g, bear), if ability == 0 { (2, 2) } else { (4, 4) });
    }
}

#[test]
fn crusaders_upkeep_draw_and_loss_apply_to_both_players() {
    for active in [P, Q] {
        let mut g = scenario(P);
        let card = summon(&mut g, "Stormfist Crusader");
        assert!(g.keywords(card).contains(Keywords::MENACE));
        upkeep(&mut g, active);
        settle(&mut g);
        for player in &g.state.players {
            assert_eq!(player.cards_drawn_this_turn, u64::from(active == P));
            assert_eq!(player.life, if active == P { 19 } else { 20 });
        }
    }
}

#[test]
fn wandermare_only_triggers_for_the_creature_spell_and_keeps_the_counter() {
    let mut g = scenario(P);
    let mare = summon(&mut g, "Wandermare");
    let name = "Curious Pair // Treats to Share";
    let pair = venture(&mut g, name, None, GREEN);
    settle(&mut g);
    assert_eq!(stats(&g, mare), (3, 3));
    replay(&mut g, pair, [0, 0, 0, 0, 1, 1]);
    assert_eq!(stats(&g, mare), (4, 4));
    summon(&mut g, name);
    finish_turn(&mut g);
    assert_eq!(g.counter_count(mare, CounterKind::PlusOne), 2);
}

#[test]
fn commanders_toughness_counts_friendly_knights_and_the_other_knight_can_stay_home() {
    let mut g = scenario(P);
    let commander = field(&mut g, "Wintermoor Commander");
    assert!(g.keywords(commander).contains(Keywords::DEATHTOUCH));
    assert_eq!(stats(&g, commander), (2, 1));
    let knight = field(&mut g, "Maraleaf Rider");
    let opposing = put(&mut g, Q, "Maraleaf Rider", Zone::Battlefield);
    let bear = field(&mut g, "Bear Cub");
    assert_eq!(stats(&g, commander), (2, 2));
    attack(&mut g, &[commander]);
    for id in [commander, opposing, bear] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    aim(&mut g, Target::Card(knight));
    settle(&mut g);
    assert!(g.keywords(knight).contains(Keywords::INDESTRUCTIBLE));
    finish_turn(&mut g);
    assert!(!g.keywords(knight).contains(Keywords::INDESTRUCTIBLE));
    g.move_object(knight, Zone::Hand);
    assert_eq!(stats(&g, commander), (2, 1));
}

#[test]
fn owl_reveals_at_most_one_artifact_or_enchantment_after_a_private_look() {
    let mut g = scenario(P);
    let below = put(&mut g, P, "Swiftfoot Boots", Zone::Library);
    let [land, artifact, enchantment, bear] = [
        "Forest",
        "Swiftfoot Boots",
        "Improbable Alliance",
        "Bear Cub",
    ]
    .map(|name| put(&mut g, P, name, Zone::Library));
    let owl = hand(&mut g, "Arcanist's Owl");
    hybrid_cast(
        &mut g,
        owl,
        Action::AnnounceCast { card: owl },
        [2, 2, 0, 0, 0, 0],
    );
    pass_pair(&mut g);
    assert!(g.keywords(owl).contains(Keywords::FLYING));
    pass_pair(&mut g);
    assert!(g.observe(Q).library_selection.is_none());
    assert_eq!(g.observe(P).library_selection.unwrap().remaining.len(), 4);
    for card in [below, land, bear] {
        reject(&mut g, Action::SelectLibrary { card });
    }
    for picked in [Some(artifact), Some(enchantment), None] {
        let mut child = g.clone();
        if let Some(card) = picked {
            branch(&mut child, Action::SelectLibrary { card });
        }
        let rng = child.state.rng;
        branch(&mut child, Action::FinishLibrarySelection);
        settle(&mut child);
        assert_ne!(child.state.rng, rng);
        assert_eq!(child.top_library_card(P), Some(below));
        for id in [artifact, enchantment] {
            assert_eq!(
                child.observe(Q).known_hand.contains(&child.object_ref(id)),
                Some(id) == picked
            );
            assert_eq!(
                child.object_view(id).zone,
                if Some(id) == picked {
                    Zone::Hand
                } else {
                    Zone::Library
                }
            );
        }
    }
}

#[test]
fn urge_uses_the_exact_public_choice_and_permits_later_casts_in_another_color() {
    let mut g = scenario(P);
    let card = hand(&mut g, "Covetous Urge");
    let land = put(&mut g, Q, "Forest", Zone::Hand);
    let hidden = put(&mut g, Q, "Shock", Zone::Hand);
    let grave = put(&mut g, Q, "Shock", Zone::Graveyard);
    hybrid_cast(
        &mut g,
        card,
        Action::AnnounceCast { card },
        [0, 3, 1, 0, 0, 0],
    );
    assert!(!g.observe(P).known_hand.contains(&g.object_ref(hidden)));
    pass_pair(&mut g);
    assert!(g.observe(P).known_hand.contains(&g.object_ref(hidden)));
    let pick = |id| Action::ChooseHandCard {
        object: Some(g.object_ref(id)),
    };
    for chosen in [hidden, grave] {
        let mut child = g.clone();
        reject(&mut child, pick(land));
        reject(&mut child, Action::ChooseHandCard { object: None });
        branch(&mut child, pick(chosen));
        settle(&mut child);
        assert_eq!(child.object_view(chosen).zone, Zone::Exile);
        finish_turn(&mut child);
        act(&mut child, Action::Pass);
        child.state.players[0].mana = GREEN;
        branch(&mut child, Action::AnnounceExile { card: chosen });
        aim(&mut child, Target::Player(Q));
        payment(&mut child, GREEN);
        settle(&mut child);
        assert_eq!(child.state.players[1].life, 18);
        assert_eq!(child.object_view(chosen).zone, Zone::Graveyard);
    }
}

#[test]
fn deathless_knight_returns_on_the_first_life_gain_this_turn_only() {
    let mut g = scenario(P);
    let card = hand(&mut g, "Deathless Knight");
    hybrid_cast(
        &mut g,
        card,
        Action::AnnounceCast { card },
        [0, 0, 2, 0, 2, 0],
    );
    settle(&mut g);
    assert!(g.keywords(card).contains(Keywords::HASTE));
    g.state.players[0].mana = [8; 6];
    g.move_object(card, Zone::Graveyard);
    for first in [true, false] {
        let gain = hand(&mut g, "Revitalize");
        cast(&mut g, gain, None);
        settle(&mut g);
        assert_eq!(
            g.object_view(card).zone,
            if first { Zone::Hand } else { Zone::Graveyard }
        );
        if first {
            g.move_object(card, Zone::Graveyard);
        }
    }
    finish_turn(&mut g);
    act(&mut g, Action::Pass);
    g.state.players[0].mana = [8; 6];
    let gain = hand(&mut g, "Revitalize");
    cast(&mut g, gain, None);
    pass_pair(&mut g);
    let mut stale = g.clone();
    stale.move_object(card, Zone::Exile);
    settle(&mut stale);
    assert_eq!(stale.object_view(card).zone, Zone::Exile);
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Hand);
}

#[test]
fn headhunter_pays_with_another_creature_or_an_artifact_and_hits_creatures_or_walkers() {
    let mut g = scenario(P);
    let hunter = field(&mut g, "Elite Headhunter");
    let creature = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let walker = put(&mut g, Q, "Oko, the Trickster", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 4);
    assert!(g.keywords(hunter).contains(Keywords::MENACE));
    reject(&mut g, activate(hunter, 0));
    let bear = field(&mut g, "Bear Cub");
    let artifact = food(&mut g);
    for black in 0..=3 {
        let mut child = g.clone();
        let cost = [0, 0, black, 3 - black, 0, 0];
        child.state.players[0].mana = cost;
        act(&mut child, activate(hunter, 0));
        hybrid_cost(&mut child, cost, true);
        reject(
            &mut child,
            Action::ChooseTarget {
                target: Target::Player(Q),
            },
        );
        let (recipient, offering) = if black % 2 == 0 {
            (creature, bear)
        } else {
            (walker, artifact)
        };
        aim(&mut child, Target::Card(recipient));
        let object = child.object_ref(hunter);
        reject(&mut child, Action::ChooseAdditionalCost { object });
        offer(&mut child, offering);
        payment(&mut child, cost);
        assert!(!child.on_battlefield(offering));
        settle(&mut child);
        if recipient == creature {
            assert_eq!(child.object_view(creature).damage, 2);
        } else {
            assert_eq!(child.counter_count(walker, CounterKind::Loyalty), 2);
        }
    }
}

#[test]
fn fireborn_pumps_stack_and_both_rider_abilities_expire_at_cleanup() {
    let mut g = scenario(P);
    let knight = field(&mut g, "Fireborn Knight");
    let rider = field(&mut g, "Resolute Rider");
    assert!(g.keywords(knight).contains(Keywords::DOUBLE_STRIKE));
    for (card, ability, cost) in [
        (knight, 0, [3, 0, 0, 1, 0, 0]),
        (knight, 0, [0, 0, 0, 4, 0, 0]),
        (rider, 0, [1, 0, 1, 0, 0, 0]),
        (rider, 1, [1, 0, 2, 0, 0, 0]),
    ] {
        g.state.players[0].mana = cost;
        act(&mut g, activate(card, ability));
        hybrid_cost(&mut g, cost, true);
        payment(&mut g, cost);
        settle(&mut g);
    }
    assert_eq!(stats(&g, knight), (4, 5));
    assert!(
        g.keywords(rider)
            .contains(Keywords::INDESTRUCTIBLE.union(Keywords::LIFELINK))
    );
    finish_turn(&mut g);
    assert_eq!(stats(&g, knight), (2, 3));
    assert!(!g.keywords(rider).contains(Keywords::INDESTRUCTIBLE));
    assert!(!g.keywords(rider).contains(Keywords::LIFELINK));
}

#[test]
fn loch_dragon_rummages_privately_on_entry_and_attack_but_only_after_a_discard() {
    let mut g = scenario(P);
    let dragon = hand(&mut g, "Loch Dragon");
    hybrid_cast(
        &mut g,
        dragon,
        Action::AnnounceCast { card: dragon },
        [0, 1, 0, 3, 0, 0],
    );
    pass_pair(&mut g);
    assert!(g.keywords(dragon).contains(Keywords::FLYING));
    let mut empty = g.clone();
    act(&mut empty, Action::Pass);
    branch(&mut empty, Action::Pass);
    assert_eq!(empty.state.pending, Pending::Priority);
    assert!(empty.state.stack.is_empty());
    assert!(empty.observe(P).effect_choice.is_none());
    assert_eq!(empty.state.players[0].cards_drawn_this_turn, 0);
    let drawn = put(&mut g, P, "Island", Zone::Library);
    let card = hand(&mut g, "Shock");
    pass_pair(&mut g);
    assert!(g.observe(Q).objects.iter().all(|o| o.id != card));
    branch(&mut g, Action::Discard { card });
    if g.legal_actions().contains(&Action::FinishEffectChoice) {
        act(&mut g, Action::FinishEffectChoice);
    }
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    g.state.objects[dragon as usize].summoning_sick = false;
    attack(&mut g, &[dragon]);
    pass_pair(&mut g);
    let choice = g.observe(P).effect_choice.unwrap();
    assert_eq!(choice.candidates, [g.object_ref(drawn)]);
    assert!(g.observe(Q).effect_choice.is_none());
    branch(&mut g, Action::DeclineEffectPayment);
    settle(&mut g);
    assert_eq!(g.object_view(drawn).zone, Zone::Hand);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
}

#[test]
fn bring_back_creates_two_humans_then_ranger_pumps_only_its_current_team() {
    let mut g = scenario(P);
    let rival = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let card = hand(&mut g, RANGER);
    hybrid_cast(
        &mut g,
        card,
        Action::AnnounceAdventure { card },
        [2, 0, 0, 0, 2, 0],
    );
    settle(&mut g);
    let team = our_tokens(&g, "Human");
    assert_eq!(team.len(), 2);
    for &human in &team {
        assert_eq!(stats(&g, human), (1, 1));
        assert_eq!(g.object_view(human).colors, 1);
    }
    assert_eq!(g.object_view(card).zone, Zone::Exile);
    hybrid_cast(
        &mut g,
        card,
        Action::AnnounceExile { card },
        [1, 0, 0, 0, 3, 0],
    );
    settle(&mut g);
    reject(&mut g, activate(card, 0));
    g.state.objects[card as usize].summoning_sick = false;
    use_ability(&mut g, card, 0, None);
    settle(&mut g);
    assert!(g.object_view(card).tapped);
    assert_eq!(stats(&g, card), (3, 3));
    for &human in &team {
        assert_eq!(stats(&g, human), (2, 2));
    }
    assert_eq!(stats(&g, rival), (2, 2));
    let late = field(&mut g, "Bear Cub");
    assert_eq!(stats(&g, late), (2, 2));
    finish_turn(&mut g);
    assert_eq!(stats(&g, card), (2, 2));
    for human in team {
        assert_eq!(stats(&g, human), (1, 1));
    }
}

#[test]
fn smasher_rejects_knights_and_walls_individually() {
    let mut g = scenario(P);
    let attacker = field(&mut g, "Rampart Smasher");
    assert_eq!(stats(&g, attacker), (5, 5));
    let [knight, wall, bear] = ["Wintermoor Commander", "Wall of Runes", "Bear Cub"]
        .map(|name| put(&mut g, Q, name, Zone::Battlefield));
    attack(&mut g, &[attacker]);
    pass_pair(&mut g);
    for blocker in [knight, wall] {
        reject(&mut g, Action::Block { attacker, blocker });
    }
    branch(
        &mut g,
        Action::Block {
            attacker,
            blocker: bear,
        },
    );
}

#[test]
fn snapper_counts_chosen_x_on_the_stack_and_draws_even_if_the_creature_spell_is_countered() {
    for x in [3, 4] {
        let mut g = scenario(P);
        field(&mut g, "Thunderous Snapper");
        let counter = put(&mut g, Q, "Essence Scatter", Zone::Hand);
        let card = hand(&mut g, "Shivan Devastator");
        act(&mut g, Action::AnnounceCast { card });
        act(&mut g, Action::ChooseX { value: x });
        payment(&mut g, [0, 0, 0, 1, 0, x]);
        assert_eq!(g.state.stack.len(), if x == 4 { 2 } else { 1 });
        act(&mut g, Action::Pass);
        cast(&mut g, counter, Some(Target::Spell(card)));
        settle(&mut g);
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, u64::from(x == 4));
    }
}
