//! Activated abilities interacting with tokens, graveyard mechanics, and triggers.
use crate::flows::{apply_raw_and_index, choose_targets, tokens};

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn exact_cost(g: &mut Game, payment: Mana, start: Action) {
    if let Some(i) = payment.iter().position(|x| *x > 0) {
        let mut short = payment;
        short[i] -= 1;
        g.state.players[0].mana = short;
        reject(g, start.clone());
    }
    g.state.players[0].mana = payment;
    apply_raw_and_index(g, start);
}

const Q: Player = Player::P1;
const W: Mana = [1, 0, 0, 0, 0, 0];
const U: Mana = [0, 1, 0, 0, 0, 0];
const R: Mana = [0, 0, 0, 1, 0, 0];
const G: Mana = [0, 0, 0, 0, 1, 0];
fn choose_material(g: &mut Game, id: CardId) {
    let object = g.object_ref(id);
    apply_raw_and_index(g, Action::ChooseAdditionalCost { object });
}
fn committed(g: &mut Game) {
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
    assert_eq!(g.state.stack.len(), 1);
}
fn aim(g: &mut Game, id: CardId) {
    choose_targets(g, &[Target::Card(id)]);
}
fn ally(g: &mut Game, name: &str) -> CardId {
    put(g, P, name, Zone::Battlefield)
}
fn enemy(g: &mut Game, name: &str) -> CardId {
    put(g, Q, name, Zone::Battlefield)
}
fn generic(n: u32) -> Mana {
    [0, 0, 0, 0, 0, n]
}
fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn make_mana(g: &mut Game, card: CardId, production: Mana) {
    apply_raw_and_index(
        g,
        Action::ActivateMana {
            card,
            ability: 0,
            production,
            payment: [0; 6],
            counter_payment: Counters::default(),
        },
    );
    assert!(g.object_view(card).tapped);
}
fn made(g: &Game, index: u16) -> Vec<CardId> {
    tokens(g, P, Card::from_catalogue_id(index))
}
fn enters(g: &mut Game, name: &str) -> CardId {
    let card = put(g, P, name, Zone::Hand);
    cast(g, card, None);
    settle(g);
    card
}
#[test]
fn token_activations_consume_their_printed_material() {
    for (name, mana, token) in [
        ("Centaur's Herald", [0, 0, 0, 0, 1, 2], 11421),
        ("Cirith Ungol Patrol", generic(1), 5246),
        ("Floodhound", generic(3), 5296),
        ("Selesnya Evangel", generic(1), 6979),
        ("Thraben Standard Bearer", [1, 0, 0, 0, 0, 1], 5241),
    ] {
        let mut g = scenario(P);
        let id = ally(&mut g, name);
        let top = put(&mut g, P, "Island", Zone::Library);
        let ally = ally(&mut g, "Bear Cub");
        let hand = put(&mut g, P, "Shock", Zone::Hand);
        exact_cost(&mut g, mana, activate(id, 0));
        match token {
            5246 | 6979 => choose_material(&mut g, ally),
            5241 => choose_material(&mut g, hand),
            _ => {}
        }
        committed(&mut g);
        settle(&mut g);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        let result = made(&g, token);
        assert_eq!(result.len(), 1);
        assert!(g.object_view(result[0]).is_token());
        assert!(!g.object_view(result[0]).tapped);
        if token == 11421 {
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
            assert_eq!(stats(&g, result[0]), (3, 3));
        } else {
            assert!(g.object_view(id).tapped);
        }
        match token {
            5246 => {
                assert_eq!(g.object_view(top).zone, Zone::Hand);
                assert_eq!(g.object_view(ally).zone, Zone::Graveyard);
            }
            6979 => assert!(g.object_view(ally).tapped),
            5241 => {
                assert_eq!(g.object_view(hand).zone, Zone::Graveyard);
                assert!(g.has_subtype(result[0], "Soldier"));
            }
            5296 => {
                exact_cost(&mut g, generic(2), activate(result[0], 0));
                pay(&mut g);
                settle(&mut g);
                assert_eq!(g.object_view(top).zone, Zone::Hand);
            }
            _ => {}
        }
    }
}
#[test]
fn graveyard_exile_makes_the_right_tokens_at_sorcery_speed() {
    for (name, payment, index, n, power, kw) in [
        (
            "Dauntless Cathar",
            [1, 0, 0, 0, 0, 1],
            5342,
            1,
            1,
            Keywords::FLYING,
        ),
        (
            "Fairgrounds Patrol",
            [1, 0, 0, 0, 0, 1],
            5266,
            1,
            1,
            Keywords::FLYING,
        ),
        (
            "Ghoulcaller's Accomplice",
            [0, 0, 1, 0, 0, 3],
            5258,
            1,
            2,
            Keywords::NONE,
        ),
        (
            "Mother Bear",
            [0, 0, 0, 0, 2, 3],
            5414,
            2,
            2,
            Keywords::NONE,
        ),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Graveyard);
        let live = ally(&mut g, name);
        reject(&mut g, activate(live, 0));
        g.state.step = Step::End;
        reject(&mut g, activate(card, 0));
        g.state.step = Step::Main1;
        exact_cost(&mut g, payment, activate(card, 0));
        pay(&mut g);
        assert_eq!(g.object_view(card).zone, Zone::Exile);
        assert!(made(&g, index).is_empty());
        settle(&mut g);
        let result = made(&g, index);
        assert_eq!(result.len(), n);
        for token in result {
            assert_eq!(stats(&g, token), (power, power));
            assert_eq!(g.keywords(token), kw);
            assert!(!g.object_view(token).tapped);
        }
    }
}
#[test]
fn enter_and_death_effects_pair_with_mana_and_creature_activations() {
    let mut g = scenario(P);
    let keeper = enters(&mut g, "Drey Keeper");
    let pair = made(&g, 5304);
    assert_eq!(pair.len(), 2);
    exact_cost(&mut g, [0, 0, 1, 0, 0, 3], activate(keeper, 0));
    pay(&mut g);
    settle(&mut g);
    for squirrel in pair {
        assert_eq!(stats(&g, squirrel), (2, 1));
        assert_eq!(g.keywords(squirrel), Keywords::MENACE);
    }
    assert_eq!(stats(&g, keeper), (2, 2));
    assert_eq!(g.keywords(keeper), Keywords::NONE);
    let mut g = scenario(P);
    let id = enters(&mut g, "Undercellar Myconid");
    assert_eq!(made(&g, 6979).len(), 1);
    g.state.objects[id as usize].summoning_sick = false;
    g.state.players[0].mana = [0; 6];
    make_mana(&mut g, id, R);
    assert_eq!(g.state.players[0].mana, R);
    let shock = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Card(id)));
    settle(&mut g);
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    assert_eq!(made(&g, 6979).len(), 2);
}
#[test]
fn rank_officer_offers_a_discard_then_converts_a_dead_creature() {
    let mut g = scenario(P);
    let officer = put(&mut g, P, "Rank Officer", Zone::Hand);
    let food = put(&mut g, P, "Bear Cub", Zone::Hand);
    cast(&mut g, officer, None);
    pass_pair(&mut g);
    pass_pair(&mut g);
    let mut declined = g.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    settle(&mut declined);
    assert!(made(&declined, 5258).is_empty());
    choose_material(&mut g, food);
    choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
    settle(&mut g);
    assert_eq!(made(&g, 5258).len(), 1);
    assert_eq!(g.object_view(food).zone, Zone::Graveyard);
    g.state.objects[officer as usize].summoning_sick = false;
    exact_cost(&mut g, [0, 0, 1, 0, 0, 1], activate(officer, 0));
    choose_material(&mut g, food);
    committed(&mut g);
    settle(&mut g);
    assert!(g.object_view(officer).tapped);
    assert_eq!(g.object_view(food).zone, Zone::Exile);
    assert_eq!(g.state.players[1].life, 18);
}
#[test]
fn madness_costs_cast_the_creature_and_leave_its_pump() {
    for (name, payment) in [
        ("Basking Rootwalla", [0; 6]),
        ("Hell Mongrel", [0, 0, 1, 0, 0, 2]),
    ] {
        let mut g = scenario(P);
        let outlet = ally(&mut g, "Putrid Imp");
        let id = put(&mut g, P, name, Zone::Hand);
        act(&mut g, activate(outlet, 0));
        choose_material(&mut g, id);
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(&mut g);
        }
        assert_eq!(g.object_view(id).zone, Zone::Exile);
        g.state.players[0].mana = payment;
        pass_pair(&mut g);
        let object = g.object_ref(id);
        apply_raw_and_index(
            &mut g,
            Action::CastExiledDuringResolution {
                object,
                face: CastFace::Normal,
            },
        );
        act(&mut g, Action::PayCosts { payment });
        if g.legal_actions().contains(&Action::FinishResolutionCasts) {
            act(&mut g, Action::FinishResolutionCasts);
        }
        assert_eq!(
            g.state.stack.last().unwrap().cast.unwrap().method,
            CastMethod::Madness
        );
        settle(&mut g);
        assert!(g.on_battlefield(id));
        if name == "Basking Rootwalla" {
            let cost = [0, 0, 0, 0, 1, 1];
            exact_cost(&mut g, cost, activate(id, 0));
            pay(&mut g);
            settle(&mut g);
            assert_eq!(stats(&g, id), (3, 3));
            g.state.players[0].mana = cost;
            reject(&mut g, activate(id, 0));
        } else {
            let hand = put(&mut g, P, "Island", Zone::Hand);
            act(&mut g, activate(id, 0));
            choose_material(&mut g, hand);
            committed(&mut g);
            settle(&mut g);
            assert_eq!(stats(&g, id), (5, 4));
            assert_eq!(g.object_view(hand).zone, Zone::Graveyard);
        }
    }
}
#[test]
fn unearth_grants_haste_and_replaces_departure() {
    for (name, price) in [
        ("Undead Leotau", [0, 0, 1, 0, 0, 2]),
        ("Vithian Stinger", [0, 0, 0, 1, 0, 1]),
    ] {
        let mut g = scenario(P);
        let id = put(&mut g, P, name, Zone::Graveyard);
        g.state.step = Step::End;
        reject(&mut g, activate(id, 1));
        g.state.step = Step::Main1;
        exact_cost(&mut g, price, activate(id, 1));
        pay(&mut g);
        settle(&mut g);
        assert!(g.object_view(id).exile_on_exit);
        assert!(g.keywords(id).contains(Keywords::HASTE));
        if name == "Undead Leotau" {
            exact_cost(&mut g, R, activate(id, 0));
            pay(&mut g);
            settle(&mut g);
            assert_eq!(stats(&g, id), (4, 3));
        } else {
            act(&mut g, activate(id, 0));
            choose_targets(&mut g, &[Target::Player(Q)]);
            pay(&mut g);
            settle(&mut g);
            assert!(g.object_view(id).tapped);
            assert_eq!(g.state.players[1].life, 19);
        }
        g.move_object(id, Zone::Hand);
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
}
#[test]
fn damage_checks_flying_at_resolution_across_both_sides() {
    for name in ["Krark-Clan Shaman", "Scattershot Archer", "Bloodfire Dwarf"] {
        let mut g = scenario(P);
        let id = ally(&mut g, name);
        let artifact = ally(&mut g, "Short Bow");
        let sky = [P, Q].map(|p| put(&mut g, p, "Air Elemental", Zone::Battlefield));
        let ground = [P, Q].map(|p| put(&mut g, p, "Bear Cub", Zone::Battlefield));
        exact_cost(
            &mut g,
            if name == "Bloodfire Dwarf" { R } else { [0; 6] },
            activate(id, 0),
        );
        if name == "Krark-Clan Shaman" {
            choose_material(&mut g, artifact);
        }
        committed(&mut g);
        settle(&mut g);
        let flying = name == "Scattershot Archer";
        for card in sky {
            assert_eq!(g.object_view(card).damage, i128::from(flying));
        }
        for card in ground {
            assert_eq!(g.object_view(card).damage, i128::from(!flying));
        }
        if flying {
            assert!(g.object_view(id).tapped);
        } else {
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        }
        if name == "Krark-Clan Shaman" {
            assert_eq!(g.object_view(artifact).zone, Zone::Graveyard);
        }
    }
}
#[test]
fn team_abilities_check_power_control_and_subtype() {
    for (name, cost, dp, dt, keyword) in [
        ("Myrkul's Invoker", generic(8), 2, 0, Keywords::MENACE),
        (
            "Steadfast Unicorn",
            [1, 0, 0, 0, 0, 3],
            1,
            1,
            Keywords::VIGILANCE,
        ),
        (
            "The Howling Commandos",
            generic(5),
            1,
            1,
            Keywords::VIGILANCE,
        ),
    ] {
        let mut g = scenario(P);
        let id = ally(&mut g, name);
        let soldier = ally(&mut g, "Ballynock Trapper");
        let cub = ally(&mut g, "Bear Cub");
        let foe = enemy(&mut g, "Bear Cub");
        if name == "Steadfast Unicorn" {
            g.state.active = Q;
            reject(&mut g, activate(id, 0));
            g.state.active = P;
        }
        exact_cost(&mut g, cost, activate(id, 0));
        pay(&mut g);
        settle(&mut g);
        assert_eq!(stats(&g, soldier), (2 + dp, 2 + dt));
        assert_eq!(g.keywords(soldier), keyword);
        assert_eq!(stats(&g, cub), (2 + dp, 2 + dt));
        assert_eq!(
            g.keywords(cub),
            if name == "The Howling Commandos" {
                Keywords::NONE
            } else {
                keyword
            }
        );
        assert_eq!(stats(&g, foe), (2, 2));
        assert_eq!(g.keywords(foe), Keywords::NONE);
    }
    let mut g = scenario(P);
    let lookout = ally(&mut g, "Goblin Lookout");
    let foe = enemy(&mut g, "Goblin Lookout");
    let cub = ally(&mut g, "Bear Cub");
    act(&mut g, activate(lookout, 0));
    choose_material(&mut g, lookout);
    committed(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(lookout).zone, Zone::Graveyard);
    assert_eq!(stats(&g, foe), (3, 2));
    assert_eq!(stats(&g, cub), (2, 2));
    let id = ally(&mut g, "Gustrider Exuberant");
    let big = ally(&mut g, "Ancient Brontodon");
    let foreign = enemy(&mut g, "Ancient Brontodon");
    act(&mut g, activate(id, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.keywords(big), Keywords::FLYING);
    assert_eq!(g.keywords(cub), Keywords::NONE);
    assert_eq!(g.keywords(foreign), Keywords::NONE);
}

#[test]
fn sacrifice_for_life_or_exploration_and_drain() {
    let mut g = scenario(P);
    let id = ally(&mut g, "Kheru Dreadmaw");
    reject(&mut g, activate(id, 0));
    let target = ally(&mut g, "Ancient Brontodon");
    exact_cost(&mut g, [0, 0, 0, 0, 1, 1], activate(id, 0));
    choose_material(&mut g, target);
    committed(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(target).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].life, 29);
    let id = ally(&mut g, "Scholar of Athreos");
    exact_cost(&mut g, [0, 0, 1, 0, 0, 2], activate(id, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 30);
    assert_eq!(g.state.players[1].life, 19);
    for name in ["Forest", "Shock"] {
        let mut g = scenario(P);
        let id = ally(&mut g, "Legion Vanguard");
        let creature = ally(&mut g, "Bear Cub");
        let top = put(&mut g, P, name, Zone::Library);
        exact_cost(&mut g, generic(1), activate(id, 0));
        choose_material(&mut g, creature);
        committed(&mut g);
        pass_pair(&mut g);
        if name == "Shock" {
            let object = g.object_ref(top);
            apply_raw_and_index(
                &mut g,
                Action::ChooseExplore {
                    object,
                    graveyard: true,
                },
            );
            assert_eq!(stats(&g, id), (3, 3));
            assert_eq!(g.object_view(top).zone, Zone::Graveyard);
        } else {
            assert_eq!(g.object_view(top).zone, Zone::Hand);
            assert_eq!(stats(&g, id), (2, 2));
        }
        assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
    }
}
#[test]
fn extra_land_entries_do_not_use_land_plays() {
    for name in ["Krosan Wayfarer", "Skyshroud Ranger"] {
        let mut g = scenario(P);
        let id = ally(&mut g, name);
        let land = put(&mut g, P, "Forest", Zone::Hand);
        let second = put(&mut g, P, "Island", Zone::Hand);
        let wrong = put(&mut g, P, "Shock", Zone::Hand);
        if name == "Skyshroud Ranger" {
            g.state.step = Step::End;
            reject(&mut g, activate(id, 0));
            g.state.step = Step::Main1;
        }
        act(&mut g, activate(id, 0));
        pay(&mut g);
        pass_pair(&mut g);
        assert!(g.observe(Q).actions.is_empty());
        let object = g.object_ref(wrong);
        reject(&mut g, Action::PutHandLand { object });
        let mut decline = g.clone();
        act(&mut decline, Action::DeclineHandEntry);
        assert_eq!(decline.object_view(land).zone, Zone::Hand);
        let object = g.object_ref(land);
        apply_raw_and_index(&mut g, Action::PutHandLand { object });
        settle(&mut g);
        assert!(g.on_battlefield(land) && !g.object_view(land).tapped);
        act(&mut g, Action::PlayLand { card: second });
        if name == "Krosan Wayfarer" {
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        } else {
            assert!(g.object_view(id).tapped);
        }
    }
}
#[test]
fn impulse_draw_opens_normal_casting_permissions() {
    for name in ["Chase Stein, Runaway", "Warehouse Thief"] {
        let mut g = scenario(P);
        let id = ally(&mut g, name);
        let fee = if name == "Warehouse Thief" {
            ally(&mut g, "Short Bow")
        } else {
            put(&mut g, P, "Island", Zone::Hand)
        };
        let top = put(&mut g, P, "Bear Cub", Zone::Library);
        exact_cost(
            &mut g,
            generic(if name == "Warehouse Thief" { 2 } else { 0 }),
            activate(id, 0),
        );
        choose_material(&mut g, fee);
        committed(&mut g);
        settle(&mut g);
        assert!(g.object_view(id).tapped);
        assert_eq!(g.object_view(fee).zone, Zone::Graveyard);
        assert_eq!(g.object_view(top).zone, Zone::Exile);
        reject(&mut g, Action::AnnounceExile { card: top });
        g.state.players[0].mana = [0, 0, 0, 0, 1, 1];
        apply_raw_and_index(&mut g, Action::AnnounceExile { card: top });
        pay(&mut g);
        settle(&mut g);
        assert!(g.on_battlefield(top));
    }
}
#[test]
fn mana_is_restricted_to_instants_and_sorceries() {
    let mut g = scenario(P);
    let id = ally(&mut g, "Pelargir Survivor");
    let wrong = put(&mut g, P, "Llanowar Elves", Zone::Hand);
    let spell = put(&mut g, P, "Shock", Zone::Hand);
    g.state.players[0].mana = [0; 6];
    make_mana(&mut g, id, G);
    reject(&mut g, Action::AnnounceCast { card: wrong });
    let id = ally(&mut g, "Pelargir Survivor");
    make_mana(&mut g, id, R);
    cast(&mut g, spell, Some(Target::Player(Q)));
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 18);
    let mut g = scenario(P);
    let id = ally(&mut g, "Pelargir Survivor");
    let cards = [0; 4].map(|_| put(&mut g, Q, "Opt", Zone::Library));
    exact_cost(&mut g, [0, 1, 0, 0, 0, 5], activate(id, 1));
    choose_targets(&mut g, &[Target::Player(Q)]);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.top_library_card(Q), Some(cards[0]));
    assert!(g.object_view(id).tapped);
}
#[test]
fn death_triggers_on_the_stack_precede_draws_and_damage() {
    let mut g = scenario(P);
    let id = ally(&mut g, "Marker Beetles");
    let target = enemy(&mut g, "Bear Cub");
    let top = put(&mut g, P, "Island", Zone::Library);
    exact_cost(&mut g, generic(2), activate(id, 0));
    pay(&mut g);
    aim(&mut g, target);
    pass_pair(&mut g);
    assert_eq!(stats(&g, target), (3, 3));
    assert_eq!(g.object_view(top).zone, Zone::Library);
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Hand);
    let mut g = scenario(P);
    let id = ally(&mut g, "Storm God's Oracle");
    for n in 1..=3 {
        exact_cost(&mut g, generic(1), activate(id, 0));
        pay(&mut g);
        pass_pair(&mut g);
        if n < 3 {
            assert_eq!(stats(&g, id), (1 + n, 3 - n));
        }
    }
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    choose_targets(&mut g, &[Target::Player(Q)]);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 17);
}
#[test]
fn spell_and_land_entries_untap_matching_permanents() {
    for (name, matching) in [
        ("Ballynock Trapper", "Serra Angel"),
        ("Cinder Pyromancer", "Hill Giant"),
        ("Merrow Levitator", "Air Elemental"),
        ("Lobber Crew", "Selesnya Evangel"),
        ("Stone-Seeder Hierophant", "Forest"),
        ("Zephyr Scribe", "Short Bow"),
    ] {
        let mut g = scenario(P);
        let id = ally(&mut g, name);
        let other = enemy(&mut g, "Bear Cub");
        let land = enemy(&mut g, "Island");
        g.state.objects[land as usize].tapped = true;
        let top = put(&mut g, P, "Shock", Zone::Library);
        let hand = put(&mut g, P, "Opt", Zone::Hand);
        let card = put(&mut g, P, matching, Zone::Hand);
        act(&mut g, activate(id, 0));
        match name {
            "Ballynock Trapper" | "Merrow Levitator" => aim(&mut g, other),
            "Cinder Pyromancer" => choose_targets(&mut g, &[Target::Player(Q)]),
            "Stone-Seeder Hierophant" => aim(&mut g, land),
            _ => {}
        }
        pay(&mut g);
        pass_pair(&mut g);
        if name == "Zephyr Scribe" {
            act(&mut g, Action::Discard { card: hand });
        }
        settle(&mut g);
        assert!(g.object_view(id).tapped);
        match name {
            "Ballynock Trapper" => assert!(g.object_view(other).tapped),
            "Merrow Levitator" => assert_eq!(g.keywords(other), Keywords::FLYING),
            "Cinder Pyromancer" | "Lobber Crew" => assert_eq!(g.state.players[1].life, 19),
            "Stone-Seeder Hierophant" => assert!(!g.object_view(land).tapped),
            _ => {
                assert_eq!(g.object_view(top).zone, Zone::Hand);
                assert_eq!(g.object_view(hand).zone, Zone::Graveyard);
            }
        }
        let wrong = put(&mut g, P, "Bear Cub", Zone::Hand);
        cast(&mut g, wrong, None);
        settle(&mut g);
        assert!(g.object_view(id).tapped);
        if matching == "Forest" {
            act(&mut g, Action::PlayLand { card });
        } else {
            cast(&mut g, card, None);
        }
        if matches!(
            name,
            "Ballynock Trapper" | "Cinder Pyromancer" | "Merrow Levitator"
        ) {
            pass_pair(&mut g);
            let mut skipped = g.clone();
            act(&mut skipped, Action::ChooseOptional { accept: false });
            settle(&mut skipped);
            assert!(skipped.object_view(id).tapped);
            apply_raw_and_index(&mut g, Action::ChooseOptional { accept: true });
        }
        settle(&mut g);
        assert!(!g.object_view(id).tapped, "{name}");
    }
}
#[test]
fn noncreature_spells_and_turn_ownership_update_power_and_keywords() {
    let mut g = scenario(P);
    let id = ally(&mut g, "Ingenious Skaab");
    let spell = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, spell, Some(Target::Player(Q)));
    settle(&mut g);
    assert_eq!(stats(&g, id), (3, 4));
    exact_cost(&mut g, U, activate(id, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, id), (4, 3));
    let id = ally(&mut g, "Spartan Veteran");
    assert_eq!(g.keywords(id), Keywords::FIRST_STRIKE);
    exact_cost(&mut g, generic(2), activate(id, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, id), (2, 1));
    g.state.active = Q;
    assert_eq!(g.keywords(id), Keywords::NONE);
}
#[test]
fn entry_choices_reorder_or_surveil_private_cards() {
    let mut g = scenario(P);
    let id = put(&mut g, P, "Bronze Walrus", Zone::Hand);
    let lower = put(&mut g, P, "Forest", Zone::Library);
    let top = put(&mut g, P, "Opt", Zone::Library);
    cast(&mut g, id, None);
    pass_pair(&mut g);
    pass_pair(&mut g);
    assert_eq!(g.observe(P).library_choice.unwrap().remaining.len(), 2);
    assert!(g.observe(Q).library_choice.is_none());
    act(
        &mut g,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    act(
        &mut g,
        Action::ArrangeLibrary {
            card: lower,
            destination: LibraryDestination::Top,
        },
    );
    settle(&mut g);
    assert_eq!(g.top_library_card(P), Some(lower));
    g.state.objects[id as usize].summoning_sick = false;
    g.state.players[0].mana = [0; 6];
    make_mana(&mut g, id, W);
    assert_eq!(g.state.players[0].mana, W);
    let mut g = scenario(P);
    let id = put(&mut g, P, "Purple Pentapus", Zone::Graveyard);
    let helper = ally(&mut g, "Bear Cub");
    let top = put(&mut g, P, "Island", Zone::Library);
    exact_cost(&mut g, [0, 0, 1, 0, 0, 2], activate(id, 0));
    choose_material(&mut g, helper);
    committed(&mut g);
    pass_pair(&mut g);
    pass_pair(&mut g);
    assert!(g.object_view(helper).tapped && g.object_view(id).tapped);
    assert!(g.observe(P).library_choice.unwrap().surveil);
    assert!(g.observe(Q).library_choice.is_none());
    apply_raw_and_index(
        &mut g,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Graveyard,
        },
    );
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Graveyard);
}
