//! Pauper payment routes and reductions with real spells on the stack.
use super::sacrifices::pay_flashback;
use crate::flows::{apply_raw_and_index, choose_targets, tokens};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;
fn hand(g: &mut Game, name: &str) -> CardId {
    put(g, P, name, Zone::Hand)
}
fn ally(g: &mut Game, name: &str) -> CardId {
    put(g, P, name, Zone::Battlefield)
}
fn enemy(g: &mut Game, name: &str) -> CardId {
    put(g, Q, name, Zone::Battlefield)
}
fn select(g: &mut Game, id: CardId) {
    let object = g.object_ref(id);
    apply_raw_and_index(g, Action::ChooseAdditionalCost { object });
}
fn reject_material(g: &mut Game, id: CardId) {
    let object = g.object_ref(id);
    reject(g, Action::ChooseAdditionalCost { object });
}
fn put_spell_on_stack(g: &mut Game) -> CardId {
    let spell = put(g, Q, "Grizzly Bears", Zone::Hand);
    cast(g, spell, None);
    act(g, Action::Pass);
    spell
}
fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn check_cost(g: &mut Game, generic: u32) {
    assert_eq!(g.mana_payment_domain().unwrap().generic, generic);
    pay(g);
    settle(g);
}
#[test]
fn sacrificing_artifacts_or_creatures_pays_for_burn_and_recast_draw() {
    for (name, damage) in [
        ("Artillerize", 5),
        ("Improvised Club", 4),
        ("Eviscerator's Insight", 0),
    ] {
        for material in ["Bone Saw", "Bear Cub"] {
            let mut g = scenario(P);
            let card = hand(&mut g, name);
            let wrong = ally(&mut g, "Forest");
            let foreign = enemy(&mut g, material);
            reject(&mut g, Action::AnnounceCast { card });
            let fuel = ally(&mut g, material);
            act(&mut g, Action::AnnounceCast { card });
            if damage != 0 {
                choose_targets(&mut g, &[Target::Player(Q)]);
            }
            for id in [wrong, foreign] {
                reject_material(&mut g, id);
            }
            select(&mut g, fuel);
            pay(&mut g);
            assert_eq!(g.object_view(fuel).zone, Zone::Graveyard);
            assert_eq!(g.object_view(card).zone, Zone::Stack);
            settle(&mut g);
            assert_eq!(g.state.players[1].life, 20 - damage);
            if damage == 0 {
                assert_eq!(g.hand_count(P), 2);
                reject(&mut g, Action::AnnounceFlashback { card });
                let other = ally(&mut g, "Bear Cub");
                act(&mut g, Action::AnnounceFlashback { card });
                pay_flashback(&mut g, &[other]);
                assert_eq!(g.object_view(other).zone, Zone::Graveyard);
                settle(&mut g);
                assert_eq!(g.object_view(card).zone, Zone::Exile);
                assert_eq!(g.hand_count(P), 4);
            }
        }
    }
}

#[test]
fn counterspell_costs_check_color_or_return_a_land() {
    for (name, valid, invalid, zone) in [
        ("Abjure", "Air Elemental", "Island", Zone::Graveyard),
        ("Deprive", "Island", "Air Elemental", Zone::Hand),
    ] {
        let mut g = scenario(Q);
        let card = hand(&mut g, name);
        let wrong = ally(&mut g, invalid);
        let foreign = enemy(&mut g, valid);
        let subject = put_spell_on_stack(&mut g);
        reject(&mut g, Action::AnnounceCast { card });
        let fuel = ally(&mut g, valid);
        act(&mut g, Action::AnnounceCast { card });
        choose_targets(&mut g, &[Target::Spell(subject)]);
        for id in [wrong, foreign] {
            reject_material(&mut g, id);
        }
        select(&mut g, fuel);
        pay(&mut g);
        assert_eq!(g.object_view(fuel).zone, zone);
        assert_eq!(g.object_view(subject).zone, Zone::Stack);
        settle(&mut g);
        assert_eq!(g.object_view(subject).zone, Zone::Graveyard);
    }
}

#[test]
fn tap_costs_check_control_color_count_and_flashback() {
    for (name, count, flashback) in [
        ("Shared Discovery", 4, false),
        ("Gaze of Justice", 3, false),
        ("Gaze of Justice", 3, true),
    ] {
        let mut g = scenario(P);
        let card = put(
            &mut g,
            P,
            name,
            if flashback {
                Zone::Graveyard
            } else {
                Zone::Hand
            },
        );
        let enter = if flashback {
            Action::AnnounceFlashback { card }
        } else {
            Action::AnnounceCast { card }
        };
        let foreign = enemy(&mut g, "Elite Vanguard");
        let tapped = ally(&mut g, "Elite Vanguard");
        g.state.objects[tapped as usize].tapped = true;
        let wrong = ally(&mut g, "Plains");
        let others: Vec<_> = (1..count).map(|_| ally(&mut g, "Elite Vanguard")).collect();
        let green = (count == 3).then(|| ally(&mut g, "Bear Cub"));
        reject(&mut g, enter.clone());
        let fourth = ally(
            &mut g,
            if count == 4 {
                "Bear Cub"
            } else {
                "Elite Vanguard"
            },
        );
        g.state.objects[fourth as usize].summoning_sick = true;
        act(&mut g, enter);
        if count == 3 {
            choose_targets(&mut g, &[Target::Card(foreign)]);
        }
        let mut fuel = others;
        fuel.push(fourth);
        for id in [foreign, tapped, wrong].into_iter().chain(green) {
            reject_material(&mut g, id);
        }
        pay_flashback(&mut g, &fuel);
        for &id in &fuel {
            assert!(g.object_view(id).tapped);
        }
        assert_eq!(g.object_view(foreign).zone, Zone::Battlefield);
        settle(&mut g);
        assert_eq!(
            g.object_view(card).zone,
            if flashback {
                Zone::Exile
            } else {
                Zone::Graveyard
            }
        );
        if count == 3 {
            assert_eq!(g.object_view(foreign).zone, Zone::Exile);
        } else {
            assert_eq!(g.hand_count(P), 3);
        }
    }
}

#[test]
fn purge_sacrifices_even_lands_and_exiles_only_matching_permanents() {
    for name in ["Bone Saw", "Bear Cub", "Doubling Season"] {
        let mut g = scenario(P);
        let card = hand(&mut g, "Angelic Purge");
        let land = ally(&mut g, "Plains");
        let victim = enemy(&mut g, name);
        act(&mut g, Action::AnnounceCast { card });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(land),
            },
        );
        choose_targets(&mut g, &[Target::Card(victim)]);
        reject_material(&mut g, victim);
        select(&mut g, land);
        pay(&mut g);
        assert_eq!(g.object_view(land).zone, Zone::Graveyard);
        settle(&mut g);
        assert_eq!(g.object_view(victim).zone, Zone::Exile);
    }
}
#[test]
fn creature_removal_accepts_both_payment_routes() {
    for (name, fee) in [
        ("Lash of the Balrog", 4),
        ("Lightning Axe", 5),
        ("Bone Shards", 0),
    ] {
        for alternative in [false, true] {
            let mut g = scenario(P);
            let body = ally(&mut g, "Bear Cub");
            let toss = hand(&mut g, "Forest");
            let card = hand(&mut g, name);
            let victim = enemy(&mut g, "Colossal Dreadmaw");
            act(&mut g, Action::AnnounceCast { card });
            if fee != 0 {
                let route = if alternative {
                    AdditionalCostRoute::Mana
                } else {
                    AdditionalCostRoute::Nonmana
                };
                let choice = g
                    .observe(P)
                    .cost_choices
                    .into_iter()
                    .find(|c| c.additional_cost_route == Some(route))
                    .unwrap();
                apply_raw_and_index(&mut g, Action::ChooseSpellCost { cost: choice.index });
            }
            choose_targets(&mut g, &[Target::Card(victim)]);
            let sacrifice = !alternative && fee != 5;
            let discard = if fee == 0 {
                alternative
            } else {
                fee == 5 && !alternative
            };
            if sacrifice || discard {
                reject_material(&mut g, victim);
                select(&mut g, if sacrifice { body } else { toss });
            }
            check_cost(&mut g, if alternative { fee } else { 0 });
            assert_eq!(
                g.object_view(body).zone,
                if sacrifice {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                }
            );
            assert_eq!(
                g.object_view(toss).zone,
                if discard { Zone::Graveyard } else { Zone::Hand }
            );
            if fee == 5 {
                assert_eq!(g.object_view(victim).damage, 5);
            } else {
                assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
            }
        }
    }
}
#[test]
fn discard_payments_produce_soldiers_or_reduce_toughness() {
    for name in ["Quarrel's End", "Waste Away"] {
        let mut g = scenario(P);
        let card = hand(&mut g, name);
        let victim = enemy(&mut g, "Colossal Dreadmaw");
        reject(&mut g, Action::AnnounceCast { card });
        let discard = hand(&mut g, "Forest");
        act(&mut g, Action::AnnounceCast { card });
        if name == "Waste Away" {
            choose_targets(&mut g, &[Target::Card(victim)]);
        }
        reject_material(&mut g, card);
        select(&mut g, discard);
        pay(&mut g);
        assert_eq!(g.object_view(discard).zone, Zone::Graveyard);
        settle(&mut g);
        if name == "Waste Away" {
            assert_eq!(stats(&g, victim), (1, 1));
            g.begin_step(Step::Cleanup);
            g.finish_cleanup();
            assert_eq!(stats(&g, victim), (6, 6));
        } else {
            assert_eq!(g.hand_count(P), 2);
            let [soldier] = tokens(&g, P, Card::from_catalogue_id(5241))
                .try_into()
                .unwrap();
            assert_eq!(stats(&g, soldier), (1, 1));
            assert!(!g.object_view(soldier).tapped);
        }
    }
}

#[test]
fn dreams_requires_equal_discard_and_graveyard_target_counts() {
    let mut g = scenario(P);
    let card = hand(&mut g, "Restless Dreams");
    let first = hand(&mut g, "Island");
    let second = hand(&mut g, "Bear Cub");
    let a = put(&mut g, P, "Hill Giant", Zone::Graveyard);
    let b = put(&mut g, P, "Air Elemental", Zone::Graveyard);
    let foe = put(&mut g, Q, "Bear Cub", Zone::Graveyard);
    let land = put(&mut g, P, "Forest", Zone::Graveyard);
    act(&mut g, Action::AnnounceCast { card });
    reject(&mut g, Action::ChooseX { value: 3 });
    let mut zero = g.clone();
    act(&mut zero, Action::ChooseX { value: 0 });
    choose_targets(&mut zero, &[]);
    pay(&mut zero);
    settle(&mut zero);
    assert_eq!(zero.object_view(a).zone, Zone::Graveyard);
    assert_eq!(zero.object_view(first).zone, Zone::Hand);
    apply_raw_and_index(&mut g, Action::ChooseX { value: 2 });
    for id in [foe, land, second] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(a),
        },
    );
    reject(&mut g, Action::FinishTargets);
    choose_targets(&mut g, &[Target::Card(b)]);
    pay_flashback(&mut g, &[first, second]);
    for id in [first, second] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    let mut stale = g.clone();
    stale.move_object(b, Zone::Exile);
    settle(&mut stale);
    assert_eq!(stale.object_view(a).zone, Zone::Hand);
    assert_eq!(stale.object_view(b).zone, Zone::Exile);
    settle(&mut g);
    for id in [a, b] {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
    }
}
#[test]
fn tendrils_sacrifices_before_an_opponent_chooses_two_discards() {
    let mut g = scenario(P);
    let card = hand(&mut g, "Tendrils of Despair");
    let first = put(&mut g, Q, "Island", Zone::Hand);
    let second = put(&mut g, Q, "Bear Cub", Zone::Hand);
    let third = put(&mut g, Q, "Forest", Zone::Hand);
    let body = ally(&mut g, "Hill Giant");
    act(&mut g, Action::AnnounceCast { card });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    choose_targets(&mut g, &[Target::Player(Q)]);
    select(&mut g, body);
    pay(&mut g);
    assert_eq!(g.object_view(body).zone, Zone::Graveyard);
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    for id in [second, first] {
        apply_raw_and_index(&mut g, Action::Discard { card: id });
    }
    settle(&mut g);
    for id in [second, first] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(g.object_view(third).zone, Zone::Hand);
}
#[test]
fn betrayal_counts_creatures_sacrificed_together_and_allows_zero() {
    for count in 0..=2 {
        let mut g = scenario(P);
        let card = hand(&mut g, "Vicious Betrayal");
        let victim = enemy(&mut g, "Bear Cub");
        let wrong = ally(&mut g, "Bone Saw");
        let fuel = [ally(&mut g, "Hill Giant"), ally(&mut g, "Air Elemental")];
        act(&mut g, Action::AnnounceCast { card });
        choose_targets(&mut g, &[Target::Card(victim)]);
        for id in [wrong, victim] {
            reject_material(&mut g, id);
        }
        for &id in &fuel[..count] {
            select(&mut g, id);
            reject_material(&mut g, id);
            assert!(g.on_battlefield(id));
        }
        apply_raw_and_index(&mut g, Action::FinishAdditionalCostGroup);
        pay(&mut g);
        for &id in &fuel[..count] {
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        }
        settle(&mut g);
        let size = 2 + 2 * count as i128;
        assert_eq!(stats(&g, victim), (size, size));
        g.begin_step(Step::Cleanup);
        g.finish_cleanup();
        assert_eq!(stats(&g, victim), (2, 2));
    }
}

#[test]
fn burnt_offering_uses_sacrificed_mana_value_for_a_black_red_split() {
    let mut g = scenario(P);
    let body = ally(&mut g, "Hill Giant");
    let card = hand(&mut g, "Burnt Offering");
    g.state.players[0].mana = [0, 0, 1, 0, 0, 0];
    act(&mut g, Action::AnnounceCast { card });
    select(&mut g, body);
    pay(&mut g);
    assert_eq!(g.object_view(body).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    passes(&mut g);
    reject(
        &mut g,
        Action::ChooseMana {
            production: [0, 0, 0, 3, 0, 0],
        },
    );
    reject(
        &mut g,
        Action::ChooseMana {
            production: [0, 0, 0, 3, 1, 0],
        },
    );
    for black in 0..=4 {
        let mut branch = g.clone();
        let production = [0, 0, black, 4 - black, 0, 0];
        apply_raw_and_index(&mut branch, Action::ChooseMana { production });
        settle(&mut branch);
        assert_eq!(branch.state.players[0].mana, production);
    }
}
#[test]
fn lore_checks_its_casters_dragon() {
    for dragon in [true, false] {
        let mut g = scenario(P);
        enemy(&mut g, "Shivan Dragon");
        ally(&mut g, if dragon { "Shivan Dragon" } else { "Bear Cub" });
        let card = hand(&mut g, "Draconic Lore");
        act(&mut g, Action::AnnounceCast { card });
        check_cost(&mut g, if dragon { 3 } else { 5 });
        assert_eq!(g.hand_count(P), 3);
    }
}
#[test]
fn inspired_fire_scales_with_cards_already_drawn() {
    for (drawn, generic) in [(0, 3), (2, 1), (5, 0)] {
        let mut g = scenario(P);
        for _ in 0..drawn {
            g.draw(P);
        }
        g.draw(Q);
        let card = hand(&mut g, "Inspired Fire");
        let victim = enemy(&mut g, "Colossal Dreadmaw");
        act(&mut g, Action::AnnounceCast { card });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(Q),
            },
        );
        choose_targets(&mut g, &[Target::Card(victim)]);
        check_cost(&mut g, generic);
        assert_eq!(g.object_view(victim).damage, 4);
    }
}
#[test]
fn rebuttal_checks_the_three_artifact_threshold_before_countering() {
    for count in [2, 3, 4] {
        let mut g = scenario(Q);
        for _ in 0..count {
            ally(&mut g, "Bone Saw");
        }
        enemy(&mut g, "Bone Saw");
        let card = hand(&mut g, "Stoic Rebuttal");
        let subject = put_spell_on_stack(&mut g);
        act(&mut g, Action::AnnounceCast { card });
        choose_targets(&mut g, &[Target::Spell(subject)]);
        check_cost(&mut g, if count < 3 { 1 } else { 0 });
        assert_eq!(g.object_view(subject).zone, Zone::Graveyard);
    }
}
#[test]
fn wall_off_counts_opposing_creatures_and_creates_a_defender() {
    for (count, price) in [(0, 3), (2, 1), (4, 0)] {
        let mut g = scenario(P);
        ally(&mut g, "Bear Cub");
        for _ in 0..count {
            enemy(&mut g, "Hill Giant");
        }
        let card = hand(&mut g, "Wall Off");
        act(&mut g, Action::AnnounceCast { card });
        check_cost(&mut g, price);
        assert_eq!(g.state.players[0].life, 24);
        let [wall] = tokens(&g, P, Card::from_catalogue_id(5390))
            .try_into()
            .unwrap();
        assert_eq!(stats(&g, wall), (0, 4));
        assert!(g.keywords(wall).contains(Keywords::DEFENDER));
    }
}
#[test]
fn bounce_discounts_only_a_tapped_creature_and_draws() {
    for (name, tapped, price) in [
        ("Bear Cub", true, 1),
        ("Bear Cub", false, 3),
        ("Bone Saw", true, 3),
    ] {
        let mut g = scenario(P);
        let card = hand(&mut g, "Fantastic Bounce");
        let victim = enemy(&mut g, name);
        let land = enemy(&mut g, "Island");
        g.state.objects[victim as usize].tapped = tapped;
        act(&mut g, Action::AnnounceCast { card });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(land),
            },
        );
        choose_targets(&mut g, &[Target::Card(victim)]);
        check_cost(&mut g, price);
        assert_eq!(g.object_view(victim).zone, Zone::Hand);
        assert_eq!(g.hand_count(P), 1);
    }
}
#[test]
fn thing_swing_discounts_a_controlled_hero_and_deals_twice_its_power() {
    for (name, price) in [("Spider-Girl, Legacy Hero", 1), ("Bear Cub", 3)] {
        let mut g = scenario(P);
        let body = ally(&mut g, name);
        let opponent = enemy(&mut g, "Colossal Dreadmaw");
        let card = hand(&mut g, "Thing Swing");
        act(&mut g, Action::AnnounceCast { card });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(opponent),
            },
        );
        choose_targets(&mut g, &[Target::Card(body), Target::Card(opponent)]);
        check_cost(&mut g, price);
        assert_eq!(g.object_view(opponent).damage, 4);
        assert_eq!(g.object_view(body).damage, 0);
    }
}
