//! Green Adventure, Food and combat play, through Lovestruck Beast.
use crate::gold_support::*;

const PAIR: &str = "Curious Pair // Treats to Share";

#[test]
fn footsteps_find_an_untapped_basic_and_giant_tracks_land_count_in_multiple_zones() {
    let mut g = scenario(P);
    field(&mut g, "Forest");
    let basic = put(&mut g, P, "Island", Zone::Library);
    let nonbasic = put(&mut g, P, "Ketria Triome", Zone::Library);
    let card = venture(
        &mut g,
        "Beanstalk Giant // Fertile Footsteps",
        None,
        [0, 0, 0, 0, 1, 2],
    );
    let before = g.state.rng;
    pass_pair(&mut g);
    assert!(g.observe(Q).search_choice.is_none());
    reject(&mut g, Action::ChooseSearch { card: nonbasic });
    branch(&mut g, Action::ChooseSearch { card: basic });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert_ne!(g.state.rng, before);
    assert!(g.on_battlefield(basic) && !g.object_view(basic).tapped);
    assert_eq!(stats(&g, card), (2, 2));
    replay(&mut g, card, [0, 0, 0, 0, 1, 6]);
    assert_eq!(stats(&g, card), (2, 2));
    g.move_object(basic, Zone::Hand);
    assert_eq!(stats(&g, card), (1, 1));
    act(&mut g, Action::PlayLand { card: basic });
    assert_eq!(stats(&g, card), (2, 2));
}

#[test]
fn treats_make_food_but_only_the_pair_triggers_innkeeper_and_squire() {
    let mut g = scenario(P);
    field(&mut g, "Edgewall Innkeeper");
    let squire = field(&mut g, "Garenbrig Squire");
    let pair = venture(&mut g, PAIR, None, GREEN);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    assert_eq!(stats(&g, squire), (2, 2));
    let [treat] = our_tokens(&g, "Food")[..] else {
        panic!("expected exactly one Food")
    };
    replay(&mut g, pair, [0, 0, 0, 0, 1, 1]);
    assert_eq!(stats(&g, pair), (1, 3));
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(stats(&g, squire), (3, 3));
    act(&mut g, activate(treat, 0));
    payment(&mut g, [0, 0, 0, 0, 0, 2]);
    assert!(!g.on_battlefield(treat));
    assert_eq!(g.state.players[0].life, 20);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 23);

    let counter = put(&mut g, Q, "Essence Scatter", Zone::Hand);
    let second = paid(&mut g, PAIR, [0, 0, 0, 0, 1, 1]);
    order(&mut g);
    assert_eq!(g.state.stack.len(), 3);
    act(&mut g, Action::Pass);
    cast(&mut g, counter, Some(Target::Spell(second)));
    settle(&mut g);
    assert_eq!(g.object_view(second).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
    assert_eq!(stats(&g, squire), (4, 4));
    finish_turn(&mut g);
    assert_eq!(stats(&g, squire), (2, 2));
}

#[test]
fn troll_makes_food_only_on_hand_cast_and_spends_all_three_only_on_its_owners_turn() {
    let mut g = scenario(P);
    let troll = summon(&mut g, "Feasting Troll King");
    assert_eq!(stats(&g, troll), (7, 6));
    assert!(
        g.keywords(troll)
            .contains(Keywords::VIGILANCE.union(Keywords::TRAMPLE))
    );
    let meals = our_tokens(&g, "Food");
    assert_eq!(meals.len(), 3);
    g.move_object(troll, Zone::Graveyard);
    let mut short = g.clone();
    short.move_object(meals[0], Zone::Exile);
    reject(&mut short, activate(troll, 0));
    let mut off_turn = g.clone();
    off_turn.state.active = Q;
    reject(&mut off_turn, activate(troll, 0));
    act(&mut g, activate(troll, 0));
    for meal in meals {
        offer(&mut g, meal);
    }
    if g.state.announcing.is_some() {
        pay(&mut g);
    }
    assert_eq!(g.object_view(troll).zone, Zone::Graveyard);
    assert!(our_tokens(&g, "Food").is_empty());
    settle(&mut g);
    assert!(g.on_battlefield(troll) && !g.object_view(troll).tapped);
    assert!(our_tokens(&g, "Food").is_empty());
}

#[test]
fn witchstalker_makes_food_on_entry_and_pheasant_only_on_a_legal_flying_target() {
    let mut g = scenario(P);
    let wolf = summon(&mut g, "Fierce Witchstalker");
    assert_eq!(stats(&g, wolf), (4, 4));
    assert!(g.keywords(wolf).contains(Keywords::TRAMPLE));
    assert_eq!(our_tokens(&g, "Food").len(), 1);
    let dragon = put(&mut g, Q, "Shivan Dragon", Zone::Battlefield);
    g.add_counter(dragon, CounterKind::PlusOne, 1);
    let card = hand(&mut g, "Fell the Pheasant");
    act(&mut g, Action::AnnounceCast { card });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(wolf),
        },
    );
    aim(&mut g, Target::Card(dragon));
    pay(&mut g);
    let mut stale = g.clone();
    stale.move_object(dragon, Zone::Exile);
    settle(&mut stale);
    assert_eq!(our_tokens(&stale, "Food").len(), 1);
    settle(&mut g);
    assert_eq!(g.object_view(dragon).damage, 5);
    assert_eq!(our_tokens(&g, "Food").len(), 2);
}

#[test]
fn intruder_targets_only_after_sacrifice_and_welcome_home_creates_three_green_bears() {
    let mut g = scenario(P);
    let card = venture(
        &mut g,
        "Flaxen Intruder // Welcome Home",
        None,
        [0, 0, 0, 0, 2, 5],
    );
    settle(&mut g);
    let bears = our_tokens(&g, "Bear");
    assert_eq!(bears.len(), 3);
    for &bear in &bears {
        assert_eq!(stats(&g, bear), (2, 2));
        assert_eq!(g.object_view(bear).colors, 16);
    }
    replay(&mut g, card, GREEN);
    assert_eq!(stats(&g, card), (1, 2));
    let artifact = put(&mut g, Q, "Prophetic Prism", Zone::Battlefield);
    let enchantment = put(&mut g, Q, "Phyrexian Arena", Zone::Battlefield);
    g.state.objects[card as usize].summoning_sick = false;
    attack(&mut g, &[card]);
    unblocked(&mut g);
    assert_eq!(g.state.players[1].life, 19);
    pass_pair(&mut g);
    let mut declined = g.clone();
    branch(&mut declined, Action::DeclineEffectPayment);
    settle(&mut declined);
    assert!(declined.on_battlefield(card));
    assert!(declined.on_battlefield(artifact));
    let object = g.object_ref(card);
    branch(&mut g, Action::Sacrifice { object });
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(bears[0]),
        },
    );
    for target in [artifact, enchantment] {
        let mut hit = g.clone();
        aim(&mut hit, Target::Card(target));
        settle(&mut hit);
        assert_eq!(hit.object_view(target).zone, Zone::Graveyard);
    }
}

#[test]
fn shields_might_pumps_an_opposing_creature_but_a_stale_target_prevents_exile() {
    let mut g = scenario(P);
    let target = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let card = venture(
        &mut g,
        "Garenbrig Carver // Shield's Might",
        Some(Target::Card(target)),
        [0, 0, 0, 0, 1, 1],
    );
    let mut stale = g.clone();
    stale.move_object(target, Zone::Hand);
    settle(&mut stale);
    assert_eq!(stale.object_view(card).zone, Zone::Graveyard);
    reject(&mut stale, Action::AnnounceExile { card });
    settle(&mut g);
    assert_eq!(stats(&g, target), (4, 4));
    replay(&mut g, card, [0, 0, 0, 0, 1, 3]);
    assert_eq!(stats(&g, card), (3, 2));
    finish_turn(&mut g);
    assert_eq!(stats(&g, target), (2, 2));
}

#[test]
fn paladin_counts_green_mana_actually_spent_and_checks_blockers_current_power() {
    for green in [2, 3] {
        let mut g = scenario(P);
        let attacker = paid(&mut g, "Garenbrig Paladin", [0, 0, 0, 0, green, 5 - green]);
        settle(&mut g);
        assert_eq!(
            g.counter_count(attacker, CounterKind::PlusOne),
            u64::from(green == 3)
        );
        let small = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let large = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        g.state.objects[attacker as usize].summoning_sick = false;
        attack(&mut g, &[attacker]);
        pass_pair(&mut g);
        reject(
            &mut g,
            Action::Block {
                attacker,
                blocker: small,
            },
        );
        branch(
            &mut g,
            Action::Block {
                attacker,
                blocker: large,
            },
        );
    }
}

#[test]
fn giant_opportunity_handles_short_payment_decline_or_two_foods_as_one_cost() {
    for count in 1..=2 {
        let mut g = scenario(P);
        let meals = (0..count).map(|_| food(&mut g)).collect::<Vec<_>>();
        paid(&mut g, "Giant Opportunity", [0, 0, 0, 0, 1, 2]);
        pass_pair(&mut g);
        if count == 2 {
            let mut accepted = g.clone();
            for &meal in &meals {
                sacrifice(&mut accepted, meal);
            }
            settle(&mut accepted);
            assert!(our_tokens(&accepted, "Food").is_empty());
            let [giant] = our_tokens(&accepted, "Giant")[..] else {
                panic!("expected one Giant")
            };
            assert_eq!(stats(&accepted, giant), (7, 7));
            assert_eq!(accepted.object_view(giant).colors, 16);
            branch(&mut g, Action::DeclineEffectPayment);
        }
        settle(&mut g);
        assert!(our_tokens(&g, "Giant").is_empty());
        assert_eq!(our_tokens(&g, "Food").len(), count + 3);
        for meal in meals {
            assert!(g.on_battlefield(meal));
        }
    }
}

#[test]
fn great_henge_reduces_only_generic_costs_and_tracks_nontoken_entrants_even_if_they_leave() {
    let mut g = scenario(P);
    let giant = field(&mut g, "Hill Giant");
    field(&mut g, "Bear Cub");
    put(&mut g, Q, "Shivan Dragon", Zone::Battlefield);
    let card = hand(&mut g, "The Great Henge");
    let mut cap = g.clone();
    cap.add_counter(giant, CounterKind::PlusOne, 8);
    act(&mut cap, Action::AnnounceCast { card });
    reject(&mut cap, Action::PayCosts { payment: GREEN });
    payment(&mut cap, [0, 0, 0, 0, 2, 0]);
    act(&mut g, Action::AnnounceCast { card });
    reject(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 2, 3],
        },
    );
    payment(&mut g, [0, 0, 0, 0, 2, 4]);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    assert_eq!(g.counter_count(card, CounterKind::PlusOne), 0);
    g.state.players[0].mana = [0; 6];
    branch(&mut g, mana(card, 0, [0, 0, 0, 0, 2, 0]));
    assert_eq!(g.state.players[0].mana, [0, 0, 0, 0, 2, 0]);
    assert_eq!(g.state.players[0].life, 22);
    assert!(g.state.stack.is_empty());
    let bear = paid(&mut g, "Bear Cub", [0, 0, 0, 0, 2, 0]);
    pass_pair(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    let mut stale = g.clone();
    stale.move_object(bear, Zone::Hand);
    settle(&mut stale);
    assert_eq!(stale.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(stale.counter_count(bear, CounterKind::PlusOne), 0);
    settle(&mut g);
    assert_eq!(stats(&g, bear), (3, 3));
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    g.state.players[0].mana = GREEN;
    venture(&mut g, "Lovestruck Beast // Heart's Desire", None, GREEN);
    settle(&mut g);
    let [human] = our_tokens(&g, "Human")[..] else {
        panic!("expected one Human")
    };
    assert_eq!(stats(&g, human), (1, 1));
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
}

#[test]
fn appetite_only_asks_for_food_on_resolution_with_a_live_target() {
    for (spell, base, fed) in [("Insatiable Appetite", 5, 7), ("Pippin's Bravery", 4, 6)] {
        let mut g = scenario(P);
        let meal = food(&mut g);
        let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let card = hand(&mut g, spell);
        cast(&mut g, card, Some(Target::Card(bear)));
        let mut stale = g.clone();
        stale.move_object(bear, Zone::Hand);
        settle(&mut stale);
        assert!(stale.on_battlefield(meal));
        pass_pair(&mut g);
        assert_eq!(
            g.observe(P).effect_choice.unwrap().kind,
            EffectChoiceKind::Sacrifice
        );
        for accept in [false, true] {
            let mut child = g.clone();
            if accept {
                sacrifice(&mut child, meal);
            } else {
                branch(&mut child, Action::DeclineEffectPayment);
            }
            settle(&mut child);
            assert_eq!(child.on_battlefield(meal), !accept);
            let size = if accept { fed } else { base };
            assert_eq!(stats(&child, bear), (size, size));
            finish_turn(&mut child);
            assert_eq!(stats(&child, bear), (2, 2));
        }
    }
}

#[test]
fn keeper_draws_once_for_simultaneous_nonhuman_hits_and_again_in_another_damage_step() {
    for count in 0..=2 {
        let mut g = scenario(P);
        field(&mut g, "Keeper of Fables");
        let human = field(&mut g, "Garenbrig Squire");
        let mut attackers = vec![human];
        for _ in 0..count {
            attackers.push(field(&mut g, "Bear Cub"));
        }
        attack(&mut g, &attackers);
        unblocked(&mut g);
        settle(&mut g);
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            if count == 0 { 0 } else { 1 }
        );
    }
    let mut g = scenario(P);
    field(&mut g, "Keeper of Fables");
    let double = field(&mut g, "Bear Cub");
    g.add_counter(double, CounterKind::DoubleStrike, 1);
    attack(&mut g, &[double]);
    unblocked(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    pass_pair(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
}

#[test]
fn transformation_removes_types_flying_and_abilities_until_detachment_but_preserves_counters() {
    let mut g = scenario(P);
    let dragon = put(&mut g, Q, "Shivan Dragon", Zone::Battlefield);
    g.add_counter(dragon, CounterKind::PlusOne, 1);
    let aura = hand(&mut g, "Kenrith's Transformation");
    cast(&mut g, aura, Some(Target::Card(dragon)));
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    let elk = g.object_view(dragon);
    assert_eq!(
        (elk.colors, elk.kinds, elk.power, elk.toughness),
        (16, 1, 4, 4)
    );
    assert!(elk.has_subtype("Elk") && !elk.has_subtype("Dragon"));
    assert!(!elk.keywords.contains(Keywords::FLYING));
    act(&mut g, Action::Pass);
    reject(&mut g, activate(dragon, 0));
    g.move_object(aura, Zone::Graveyard);
    let view = g.object_view(dragon);
    assert!(view.has_subtype("Dragon") && !view.has_subtype("Elk"));
    assert_eq!((view.colors, view.power, view.toughness), (8, 6, 6));
    assert!(view.keywords.contains(Keywords::FLYING));
    act(&mut g, activate(dragon, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, dragon), (7, 6));
}

#[test]
fn hearts_desire_enables_beast_at_declaration_only() {
    let mut g = scenario(P);
    let beast = venture(&mut g, "Lovestruck Beast // Heart's Desire", None, GREEN);
    settle(&mut g);
    let [human] = our_tokens(&g, "Human")[..] else {
        panic!("expected one Human")
    };
    assert_eq!(g.object_view(human).colors, 1);
    assert_eq!(stats(&g, human), (1, 1));
    replay(&mut g, beast, [0, 0, 0, 0, 1, 2]);
    assert_eq!(stats(&g, beast), (5, 5));
    g.state.objects[beast as usize].summoning_sick = false;
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    let mut absent = g.clone();
    absent.add_counter(human, CounterKind::PlusOne, 1);
    put(&mut absent, Q, "Edgewall Innkeeper", Zone::Battlefield);
    reject(&mut absent, Action::Attack { card: beast });
    branch(&mut g, Action::Attack { card: beast });
    act(&mut g, Action::FinishAttackers);
    g.move_object(human, Zone::Exile);
    unblocked(&mut g);
    assert_eq!(g.state.players[1].life, 15);
}

#[test]
fn goose_feeds_its_mana_ability_before_casting_and_can_instead_tap_to_make_more_food() {
    let mut g = scenario(P);
    let goose = summon(&mut g, "Gilded Goose");
    assert_eq!(stats(&g, goose), (0, 2));
    assert!(g.keywords(goose).contains(Keywords::FLYING));
    let [meal] = our_tokens(&g, "Food")[..] else {
        panic!("expected one Food")
    };
    let start = Action::AnnounceCast {
        card: hand(&mut g, "Opt"),
    };
    g.state.players[0].mana = [0; 6];
    reject(&mut g, start.clone());
    reject(&mut g, activate(goose, 0));
    g.state.objects[goose as usize].summoning_sick = false;
    let mut no_food = g.clone();
    no_food.move_object(meal, Zone::Exile);
    reject(&mut no_food, start.clone());
    let mut make = g.clone();
    make.state.players[0].mana = [0, 0, 0, 0, 1, 1];
    act(&mut make, activate(goose, 0));
    payment(&mut make, [0, 0, 0, 0, 1, 1]);
    settle(&mut make);
    assert!(make.object_view(goose).tapped);
    assert_eq!(our_tokens(&make, "Food").len(), 2);
    reject(&mut make, start.clone());
    let tap_for_food_mana = |game: &mut Game| {
        branch(
            game,
            Action::AnnounceMana {
                card: goose,
                ability: 1,
                counter_payment: Counters::default(),
                production: [0; 6],
            },
        );
        offer(game, meal);
        pay(game);
    };
    // Choosing green cannot fund Opt. Commit that choice on a separate branch.
    let mut casting = g.clone();
    reject(&mut casting, start.clone());
    tap_for_food_mana(&mut casting);
    let mut wrong = casting.clone();
    branch(&mut wrong, Action::ChooseMana { production: GREEN });
    reject(&mut wrong, start.clone());
    branch(&mut casting, Action::ChooseMana { production: BLUE });
    branch(&mut casting, start);
    payment(&mut casting, BLUE);
    assert_eq!(casting.state.stack.len(), 1);
    assert!(casting.object_view(goose).tapped);
    assert!(our_tokens(&casting, "Food").is_empty());

    // At ordinary priority there is no payment constraining the color.
    tap_for_food_mana(&mut g);
    for i in 0..5 {
        let mut child = g.clone();
        let mut production = [0; 6];
        production[i] = 1;
        branch(&mut child, Action::ChooseMana { production });
        assert_eq!(child.state.players[0].mana, production);
        assert!(child.object_view(goose).tapped);
        assert!(our_tokens(&child, "Food").is_empty());
    }
    reject(
        &mut g,
        Action::ChooseMana {
            production: [0, 0, 0, 0, 0, 1],
        },
    );
}
