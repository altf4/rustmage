//! OGW artifacts, lands and colorless spells using their actual printed definitions.
use crate::{
    iko::{aim, branch},
    support::*,
};
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const C: Mana = [0, 0, 0, 0, 0, 1];

fn card(g: &mut Game, owner: Player, name: &str, zone: Zone) -> CardId {
    spawn(g, owner, Card::from_name(name).unwrap(), zone)
}
fn permanent(g: &mut Game, name: &str) -> CardId {
    let id = card(g, P, name, Zone::Hand);
    cast(g, id, None);
    settle(g);
    assert!(g.on_battlefield(id), "{name}");
    id
}
fn land(g: &mut Game, name: &str, tapped: bool) -> CardId {
    let id = card(g, P, name, Zone::Hand);
    act(g, Action::PlayLand { card: id });
    settle(g);
    assert_eq!(g.object_view(id).tapped, tapped, "{name}");
    id
}
fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn start(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}
fn activate(g: &mut Game, id: CardId, ability: u16, target: Option<Target>) {
    act(g, start(id, ability));
    if let Some(t) = target {
        aim(g, t);
    }
    pay(g);
}
fn mana(card: CardId, ability: u16, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability,
        counter_payment: Counters::default(),
        production,
        payment: [0; 6],
    }
}
fn verify_tap(g: &Game, id: CardId, allowed: &[usize]) {
    for symbol in 0..6 {
        let mut b = g.clone();
        b.state.players[0].mana = [0; 6];
        let mut one = [0; 6];
        one[symbol] = 1;
        let tap = mana(id, 0, one);
        if allowed.contains(&symbol) {
            act(&mut b, tap.clone());
            assert!(b.object_view(id).tapped);
            assert_eq!(b.state.players[0].mana, one);
        }
        reject(&mut b, tap);
    }
}
fn attack(g: &mut Game, ids: &[CardId]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for &id in ids {
        act(g, Action::Attack { card: id });
    }
    act(g, Action::FinishAttackers);
}
fn equip(g: &mut Game, gear: CardId, wearer: CardId, n: u32) {
    g.state.players[0].mana = [0, 0, 0, 0, 0, n - 1];
    reject(g, start(gear, 0));
    g.state.players[0].mana[5] += 1;
    activate(g, gear, 0, Some(Target::Card(wearer)));
    settle(g);
    assert_eq!(g.object_view(gear).attached_to, Some(g.object_ref(wearer)));
    assert_eq!(g.state.players[0].mana, [0; 6]);
}

#[test]
fn claws_trigger_only_for_the_wearer_and_the_ally_arrives_attacking() {
    let mut g = scenario(P);
    let a = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let b = put(&mut g, P, "Kor Scythemaster", Zone::Battlefield);
    let claws = permanent(&mut g, "Captain's Claws");
    equip(&mut g, claws, a, 1);
    assert_eq!(stats(&g, a), (3, 2));
    equip(&mut g, claws, b, 1);
    assert_eq!(stats(&g, a), (2, 2));
    assert_eq!(stats(&g, b), (4, 1));
    let mut unrelated = g.clone();
    attack(&mut unrelated, &[a]);
    assert!(unrelated.state.stack.is_empty());
    attack(&mut g, &[a, b]);
    assert_eq!(g.state.stack.len(), 1);
    g.move_object(claws, Zone::Graveyard);
    settle(&mut g);
    let tokens: Vec<_> = g.controlled_token_ids(P).collect();
    let [kor] = tokens.as_slice() else {
        panic!("expected one Ally")
    };
    let view = g.object_view(*kor);
    assert!(view.is_token() && view.tapped && view.has_subtype("Ally") && view.has_subtype("Kor"));
    assert_eq!(
        (view.colors, view.power, view.toughness),
        (colors::WHITE, 1, 1)
    );
    assert!(g.state.attackers.iter().any(|a| a.card == *kor));
    assert_eq!(g.state.attackers.len(), 3);
    assert_eq!(stats(&g, b), (3, 1));
    assert!(g.object_view(b).keywords.contains(Keywords::FIRST_STRIKE));
}

#[test]
fn the_cloak_demands_two_blockers_and_loses_its_bonus_on_detachment() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let blockers = [(); 2].map(|_| put(&mut g, Q, "Grizzly Bears", Zone::Battlefield));
    let cloak = permanent(&mut g, "Chitinous Cloak");
    equip(&mut g, cloak, attacker, 3);
    assert_eq!(stats(&g, attacker), (4, 4));
    assert!(g.object_view(attacker).keywords.contains(Keywords::MENACE));
    let mut bare = g.clone();
    bare.move_object(cloak, Zone::Exile);
    assert_eq!(stats(&bare, attacker), (2, 2));
    assert!(
        !bare
            .object_view(attacker)
            .keywords
            .contains(Keywords::MENACE)
    );
    attack(&mut g, &[attacker]);
    passes(&mut g);
    act(
        &mut g,
        Action::Block {
            attacker,
            blocker: blockers[0],
        },
    );
    reject(&mut g, Action::FinishBlockers);
    act(
        &mut g,
        Action::Block {
            attacker,
            blocker: blockers[1],
        },
    );
    act(&mut g, Action::FinishBlockers);
}

#[test]
fn masterwork_counts_other_allies_and_kor_once_even_after_a_control_change() {
    let mut g = scenario(P);
    let host = put(&mut g, P, "Kor Sky Climber", Zone::Battlefield);
    let double = put(&mut g, P, "Kor Scythemaster", Zone::Battlefield);
    let ally = put(&mut g, P, "Tajuru Pathwarden", Zone::Battlefield);
    let unrelated = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    put(&mut g, Q, "Universal Automaton", Zone::Battlefield);
    let gear = permanent(&mut g, "Stoneforge Masterwork");
    equip(&mut g, gear, host, 2);
    assert_eq!(stats(&g, host), (5, 4));
    g.change_controller(g.object_ref(host), Q);
    assert_eq!(stats(&g, host), (5, 4));
    g.move_object(double, Zone::Graveyard);
    assert_eq!(stats(&g, host), (4, 3));
    equip(&mut g, gear, unrelated, 2);
    assert_eq!(stats(&g, host), (3, 2));
    assert_eq!(stats(&g, unrelated), (2, 2));
    assert_eq!(stats(&g, ally), (5, 4));
}

#[test]
fn tapped_duals_animate_without_losing_mana_and_fumarole_switches_repeatedly() {
    for (name, cost, allowed, pt, keyword) in [
        (
            "Hissing Quagmire",
            [0, 0, 1, 0, 1, 1],
            [2, 4],
            (2, 2),
            Keywords::DEATHTOUCH,
        ),
        (
            "Needle Spires",
            [1, 0, 0, 1, 0, 2],
            [0, 3],
            (2, 1),
            Keywords::DOUBLE_STRIKE,
        ),
        (
            "Wandering Fumarole",
            [0, 1, 0, 1, 0, 2],
            [1, 3],
            (1, 4),
            Keywords::NONE,
        ),
    ] {
        let mut g = scenario(P);
        let id = land(&mut g, name, true);
        g.state.objects[id as usize].tapped = false;
        g.state.objects[id as usize].summoning_sick = false;
        verify_tap(&g, id, &allowed);
        g.state.objects[id as usize].tapped = true;
        let mut short = cost;
        short[allowed[0]] = 0;
        short[5] += 1;
        g.state.players[0].mana = short;
        reject(&mut g, start(id, 1));
        g.state.players[0].mana = cost;
        activate(&mut g, id, 1, None);
        settle(&mut g);
        let view = g.object_view(id);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        assert_eq!(
            view.kinds & (LAND_KIND | CREATURE_KIND),
            LAND_KIND | CREATURE_KIND
        );
        assert!(view.has_subtype("Elemental") && view.tapped && view.keywords.contains(keyword));
        assert_eq!(view.colors, (1 << allowed[0]) | (1 << allowed[1]));
        assert_eq!(stats(&g, id), pt);
        g.state.objects[id as usize].tapped = false;
        verify_tap(&g, id, &allowed);
        if name == "Wandering Fumarole" {
            let origin = g.object_ref(id);
            for expected in [(4, 1), (1, 4)] {
                let flip = g.legal_actions().into_iter().find(|action| {
                    matches!(action, Action::AnnounceSelfGrantedAbility { source, .. } if *source == origin)
                }).unwrap();
                branch(&mut g, flip);
                if matches!(g.state.pending, Pending::PayCosts { .. }) {
                    pay(&mut g);
                }
                settle(&mut g);
                assert_eq!(stats(&g, id), expected);
            }
        }
        g.finish_cleanup();
        let view = g.object_view(id);
        assert_eq!(view.kinds & (LAND_KIND | CREATURE_KIND), LAND_KIND);
        assert_eq!(view.colors, 0);
        assert!(!view.has_subtype("Elemental"));
        assert!(
            !g.legal_actions()
                .iter()
                .any(|a| matches!(a, Action::AnnounceSelfGrantedAbility { .. }))
        );
    }
}

#[test]
fn wreckage_needs_an_empty_hand_and_three_external_mana_only_at_activation() {
    let mut g = scenario(P);
    let id = land(&mut g, "Sea Gate Wreckage", false);
    verify_tap(&g, id, &[5]);
    for mana in [[3, 0, 0, 0, 0, 0], [0, 0, 0, 0, 0, 2]] {
        g.state.players[0].mana = mana;
        reject(&mut g, start(id, 1));
    }
    g.state.players[0].mana = [0, 0, 0, 0, 0, 3];
    let hand = put(&mut g, P, "Forest", Zone::Hand);
    reject(&mut g, start(id, 1));
    g.move_object(hand, Zone::Graveyard);
    activate(&mut g, id, 1, None);
    assert!(g.object_view(id).tapped);
    put(&mut g, P, "Island", Zone::Hand);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(g.state.players[0].mana, [0; 6]);
}

#[test]
fn ruins_target_a_new_colorless_creature_of_either_side_and_recheck_color() {
    let mut g = scenario(P);
    let id = land(&mut g, "Ruins of Oran-Rief", true);
    let old = put(&mut g, Q, "Ornithopter", Zone::Battlefield);
    g.state.step = Step::End;
    for _ in 0..3 {
        passes(&mut g);
        if g.state.step == Step::Main1 {
            break;
        }
    }
    assert_eq!(g.state.active, Q);
    assert!(!g.object_view(old).entered_this_turn);
    g.state.objects[id as usize].tapped = false;
    g.state.players[1].mana = [0, 0, 0, 0, 1, 3];
    let fresh = put(&mut g, Q, "Hedron Crawler", Zone::Hand);
    cast(&mut g, fresh, None);
    settle(&mut g);
    let bear = put(&mut g, Q, "Grizzly Bears", Zone::Hand);
    cast(&mut g, bear, None);
    settle(&mut g);
    act(&mut g, Action::Pass);
    act(&mut g, start(id, 1));
    for wrong in [old, bear] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(wrong),
            },
        );
    }
    aim(&mut g, Target::Card(fresh));
    pay(&mut g);
    assert!(g.object_view(id).tapped);
    let mut colored = g.clone();
    colored.set_color_effects(&[fresh], colors::BLUE, AnimationDuration::EndOfTurn);
    settle(&mut colored);
    assert_eq!(colored.counter_count(fresh, CounterKind::PlusOne), 0);
    settle(&mut g);
    assert_eq!(g.counter_count(fresh, CounterKind::PlusOne), 1);
    let mut play = scenario(P);
    let source = land(&mut play, "Ruins of Oran-Rief", true);
    play.state.objects[source as usize].tapped = false;
    verify_tap(&play, source, &[5]);
    let mine = permanent(&mut play, "Hedron Crawler");
    activate(&mut play, source, 1, Some(Target::Card(mine)));
    settle(&mut play);
    assert_eq!(play.counter_count(mine, CounterKind::PlusOne), 1);
}

#[test]
fn crossroads_life_mana_cannot_fund_an_ordinary_colorless_or_colored_spell() {
    let mut g = scenario(P);
    let id = land(&mut g, "Corrupted Crossroads", false);
    verify_tap(&g, id, &[5]);
    g.state.players[0].mana = [0; 6];
    let opt = put(&mut g, P, "Opt", Zone::Hand);
    let artifact = card(&mut g, P, "Stoneforge Masterwork", Zone::Hand);
    reject(&mut g, mana(id, 1, C));
    for i in 0..5 {
        let mut b = g.clone();
        let mut one = [0; 6];
        one[i] = 1;
        act(&mut b, mana(id, 1, one));
        assert_eq!(b.state.players[0].life, 19);
        assert!(b.object_view(id).tapped);
        assert_eq!(
            b.observe(P).mana_lots[0].restriction,
            ManaRestrictionView::DevoidSpell
        );
        for card in [opt, artifact] {
            reject(&mut b, Action::AnnounceCast { card });
        }
        if i == 1 {
            let prophet = permanent(&mut b, "Prophet of Distortion");
            assert_eq!(stats(&b, prophet), (1, 2));
            assert_eq!(b.state.players[0].mana, [0; 6]);
            assert!(b.observe(P).mana_lots.is_empty());
        }
    }
    act(&mut g, mana(id, 0, C));
    cast(&mut g, artifact, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 20);
    assert!(g.on_battlefield(artifact));
}

#[test]
fn mirrorpool_sacrifices_as_a_cost_and_retargets_only_the_copy() {
    let mut g = scenario(P);
    let pool = land(&mut g, "Mirrorpool", true);
    g.state.objects[pool as usize].tapped = false;
    verify_tap(&g, pool, &[5]);
    let giant = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let shock = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Card(giant)));
    g.state.players[0].mana = [0, 0, 0, 3, 0, 0];
    reject(&mut g, start(pool, 1));
    g.state.players[0].mana = [0, 0, 0, 2, 0, 1];
    activate(&mut g, pool, 1, Some(Target::Spell(shock)));
    assert_eq!(g.object_view(pool).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    passes(&mut g);
    let mut same = g.clone();
    act(&mut same, Action::FinishStackTargets);
    settle(&mut same);
    assert_eq!(same.object_view(giant).zone, Zone::Graveyard);
    branch(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Player(Q),
        },
    );
    act(&mut g, Action::FinishStackTargets);
    settle(&mut g);
    assert_eq!(g.object_view(giant).damage, 2);
    assert_eq!(g.state.players[1].life, 18);
}

#[test]
fn mirrorpool_copies_only_a_friendly_creature_and_omits_counters() {
    let mut g = scenario(P);
    let id = card(&mut g, P, "Mirrorpool", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    g.add_counter(bear, CounterKind::PlusOne, 2);
    g.state.players[0].mana = [0, 0, 0, 0, 4, 0];
    reject(&mut g, start(id, 2));
    g.state.players[0].mana[5] = 1;
    act(&mut g, start(id, 2));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    aim(&mut g, Target::Card(bear));
    pay(&mut g);
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    let mut stale = g.clone();
    stale.move_object(bear, Zone::Exile);
    settle(&mut stale);
    assert_eq!(stale.controlled_token_ids(P).count(), 0);
    settle(&mut g);
    let copy = g.controlled_token_ids(P).next().unwrap();
    assert_eq!(g.object_view(copy).name(), "Bear Cub");
    assert_eq!(stats(&g, copy), (2, 2));
    assert_eq!(stats(&g, bear), (4, 4));
}

#[test]
fn deceiver_copies_other_creatures_only_and_bottoms_independently() {
    let mut g = scenario(P);
    let source = permanent(&mut g, "Deceiver of Form");
    let ours = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let theirs = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let top = put(&mut g, P, "Elvish Visionary", Zone::Library);
    let mut other = g.clone();
    other.state.active = Q;
    other.begin_step(Step::BeginCombat);
    other.prepare_triggers();
    assert!(other.state.stack.is_empty());
    g.begin_step(Step::BeginCombat);
    g.prepare_triggers();
    passes(&mut g);
    assert_eq!(
        g.observe(Q).last_library_reveal.unwrap().revealed.card,
        Card::from_name("Elvish Visionary").unwrap()
    );
    for accept in [true, false] {
        let mut b = g.clone();
        branch(&mut b, Action::ChooseOptional { accept });
        assert_eq!(stats(&b, source), (8, 8));
        assert_eq!(stats(&b, theirs), (2, 2));
        assert_eq!(stats(&b, ours), if accept { (1, 1) } else { (2, 2) });
        let mut keep = b.clone();
        act(&mut keep, Action::FinishLibrarySelection);
        assert_eq!(keep.state.players[0].library.last(), Some(&top));
        act(&mut b, Action::OrderLibraryBottom { card: top });
        assert_eq!(b.state.players[0].library.first(), Some(&top));
        assert_eq!(b.state.players[0].cards_drawn_this_turn, 0);
        b.finish_cleanup();
        assert_eq!(stats(&b, ours), (2, 2));
    }
}

#[test]
fn mimic_uses_other_colorless_creatures_even_if_they_leave_before_resolution() {
    let mut g = scenario(P);
    let mimic = permanent(&mut g, "Eldrazi Mimic");
    permanent(&mut g, "Grizzly Bears");
    assert_eq!(stats(&g, mimic), (2, 1));
    let drone = put(&mut g, P, "Warden of Geometries", Zone::Hand);
    cast(&mut g, drone, None);
    passes(&mut g);
    assert_eq!(stats(&g, drone), (2, 3));
    assert!(g.object_view(drone).keywords.contains(Keywords::VIGILANCE));
    g.add_counter(drone, CounterKind::PlusOne, 1);
    g.move_object(drone, Zone::Exile);
    passes(&mut g);
    let mut keep = g.clone();
    act(&mut keep, Action::ChooseOptional { accept: false });
    assert_eq!(stats(&keep, mimic), (2, 1));
    branch(&mut g, Action::ChooseOptional { accept: true });
    assert_eq!(stats(&g, mimic), (3, 4));
    g.finish_cleanup();
    assert_eq!(stats(&g, mimic), (2, 1));
}

#[test]
fn matter_reshaper_reveals_on_death_and_offers_only_small_permanents() {
    for (name, eligible) in [
        ("Vampire Nighthawk", true),
        ("Forest", true),
        ("Hill Giant", false),
        ("Shock", false),
    ] {
        let mut g = scenario(P);
        let id = permanent(&mut g, "Matter Reshaper");
        assert_eq!(stats(&g, id), (3, 2));
        let top = put(&mut g, P, name, Zone::Library);
        let kill = put(&mut g, P, "Murder", Zone::Hand);
        cast(&mut g, kill, Some(Target::Card(id)));
        passes(&mut g);
        passes(&mut g);
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        assert_eq!(
            g.observe(Q).last_library_reveal.unwrap().revealed.card,
            Card::from_name(name).unwrap()
        );
        if eligible {
            let mut deploy = g.clone();
            branch(&mut deploy, Action::SelectLibrary { card: top });
            act(&mut deploy, Action::FinishLibrarySelection);
            assert!(deploy.on_battlefield(top));
            act(&mut g, Action::FinishLibrarySelection);
        }
        assert_eq!(g.object_view(top).zone, Zone::Hand);
        assert!(g.observe(Q).known_hand.contains(&g.object_ref(top)));
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    }
}

#[test]
fn smasher_requires_a_discard_only_for_opposing_spells() {
    let mut g = scenario(P);
    let id = permanent(&mut g, "Reality Smasher");
    assert_eq!(stats(&g, id), (5, 5));
    assert!(
        g.object_view(id)
            .keywords
            .contains(Keywords::HASTE.union(Keywords::TRAMPLE))
    );
    let own = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, own, Some(Target::Card(id)));
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    let mut ability = g.clone();
    let enemy = card(&mut ability, Q, "Endbringer", Zone::Battlefield);
    act(&mut ability, Action::Pass);
    activate(&mut ability, enemy, 0, Some(Target::Card(id)));
    assert_eq!(ability.state.stack.len(), 1);
    settle(&mut ability);
    assert_eq!(ability.object_view(id).damage, 3);
    let murder = put(&mut g, Q, "Murder", Zone::Hand);
    let card = put(&mut g, Q, "Forest", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, murder, Some(Target::Card(id)));
    passes(&mut g);
    let mut no = g.clone();
    act(&mut no, Action::DeclineResolutionMana);
    settle(&mut no);
    assert!(no.on_battlefield(id));
    assert_eq!(no.object_view(card).zone, Zone::Hand);
    branch(&mut g, Action::Discard { card });
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
}

#[test]
fn kozilek_refills_on_cast_then_counters_by_discarding_exact_mana_value() {
    let mut g = scenario(P);
    let big = card(&mut g, P, "Kozilek, the Great Distortion", Zone::Hand);
    let matching = put(&mut g, P, "Negate", Zone::Hand);
    g.state.players[0].mana = [9, 0, 0, 0, 0, 1];
    reject(&mut g, Action::AnnounceCast { card: big });
    g.state.players[0].mana = [8, 0, 0, 0, 0, 2];
    cast(&mut g, big, None);
    passes(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 6);
    assert_eq!(g.object_view(big).zone, Zone::Stack);
    settle(&mut g);
    assert_eq!(stats(&g, big), (12, 12));
    assert!(g.object_view(big).keywords.contains(Keywords::MENACE));
    let spell = put(&mut g, Q, "Mighty Leap", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, spell, Some(Target::Card(big)));
    act(&mut g, Action::Pass);
    act(&mut g, start(big, 0));
    reject(&mut g, Action::ChooseX { value: 1 });
    branch(&mut g, Action::ChooseX { value: 2 });
    aim(&mut g, Target::Spell(spell));
    pay(&mut g);
    act(&mut g, Action::ChooseCastCost { clause: 1 });
    let object = g.object_ref(matching);
    branch(&mut g, Action::ChooseAdditionalCost { object });
    settle(&mut g);
    assert_eq!(g.object_view(matching).zone, Zone::Graveyard);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    assert!(!g.object_view(big).keywords.contains(Keywords::FLYING));
}

#[test]
fn seer_exiles_a_revealed_nonland_and_draws_independently_on_departure() {
    let mut g = scenario(P);
    let land = put(&mut g, Q, "Wastes", Zone::Hand);
    let choice = put(&mut g, Q, "Negate", Zone::Hand);
    let seer = card(&mut g, P, "Thought-Knot Seer", Zone::Hand);
    cast(&mut g, seer, None);
    passes(&mut g);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    aim(&mut g, Target::Player(Q));
    passes(&mut g);
    for id in [land, choice] {
        assert!(g.observe(P).objects.iter().any(|o| o.id == id));
    }
    let pick = |id| Action::ChooseHandCard {
        object: Some(g.object_ref(id)),
    };
    let (bad, ok) = (pick(land), pick(choice));
    reject(&mut g, bad);
    branch(&mut g, ok);
    settle(&mut g);
    assert_eq!(g.object_view(choice).zone, Zone::Exile);
    assert_eq!(g.object_view(land).zone, Zone::Hand);
    assert_eq!(stats(&g, seer), (4, 4));
    let bounce = put(&mut g, P, "Unsummon", Zone::Hand);
    cast(&mut g, bounce, Some(Target::Card(seer)));
    passes(&mut g);
    aim(&mut g, Target::Player(Q));
    settle(&mut g);
    assert_eq!(g.object_view(seer).zone, Zone::Hand);
    assert_eq!(g.state.players[1].cards_drawn_this_turn, 1);
    assert_eq!(g.object_view(choice).zone, Zone::Exile);
}

#[test]
fn endbringer_untaps_for_an_opponent_and_prices_each_ability_separately() {
    let mut g = scenario(P);
    let id = card(&mut g, P, "Endbringer", Zone::Battlefield);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(stats(&g, id), (5, 5));
    g.state.players[0].mana = [4, 0, 0, 0, 0, 0];
    reject(&mut g, start(id, 1));
    let mut ping = g.clone();
    activate(&mut ping, id, 0, Some(Target::Player(Q)));
    settle(&mut ping);
    assert!(ping.object_view(id).tapped);
    assert_eq!(ping.state.players[1].life, 19);
    ping.state.step = Step::End;
    passes(&mut ping);
    assert_eq!(ping.state.active, Q);
    assert!(!ping.object_view(id).tapped);
    g.state.players[0].mana = C;
    reject(&mut g, start(id, 2));
    let mut attack_ban = g.clone();
    activate(&mut attack_ban, id, 1, Some(Target::Card(ally)));
    settle(&mut attack_ban);
    attack_ban.state.step = Step::Attackers;
    attack_ban.state.pending = Pending::Attackers;
    reject(&mut attack_ban, Action::Attack { card: ally });
    let mut block_ban = g.clone();
    activate(&mut block_ban, id, 1, Some(Target::Card(enemy)));
    settle(&mut block_ban);
    assert!(block_ban.object_view(id).tapped);
    attack(&mut block_ban, &[ally]);
    passes(&mut block_ban);
    reject(
        &mut block_ban,
        Action::Block {
            attacker: ally,
            blocker: enemy,
        },
    );
    g.state.players[0].mana[5] = 2;
    activate(&mut g, id, 2, None);
    settle(&mut g);
    assert!(g.object_view(id).tapped);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
}

#[test]
fn pathfinder_excludes_only_the_chosen_blocker_from_its_own_combat() {
    let mut g = scenario(P);
    let first = card(&mut g, P, "Kozilek's Pathfinder", Zone::Battlefield);
    let second = card(&mut g, P, "Kozilek's Pathfinder", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&g, first), (5, 5));
    g.state.players[0].mana = [1, 0, 0, 0, 0, 0];
    reject(&mut g, start(first, 0));
    g.state.players[0].mana = C;
    activate(&mut g, first, 0, Some(Target::Card(blocker)));
    settle(&mut g);
    attack(&mut g, &[first, second]);
    passes(&mut g);
    reject(
        &mut g,
        Action::Block {
            attacker: first,
            blocker,
        },
    );
    act(
        &mut g,
        Action::Block {
            attacker: second,
            blocker,
        },
    );
    act(
        &mut g,
        Action::Block {
            attacker: first,
            blocker: other,
        },
    );
    act(&mut g, Action::FinishBlockers);
}

#[test]
fn wastes_are_basic_and_only_controlled_lands_of_that_name_grow_the_walker() {
    let mut g = scenario(P);
    let walker = permanent(&mut g, "Walker of the Wastes");
    assert_eq!(stats(&g, walker), (4, 4));
    assert!(g.object_view(walker).keywords.contains(Keywords::TRAMPLE));
    let first = land(&mut g, "Wastes", false);
    assert!(g.object_view(first).card.is_basic_land());
    verify_tap(&g, first, &[5]);
    put(&mut g, P, "Forest", Zone::Battlefield);
    put(&mut g, Q, "Wastes", Zone::Battlefield);
    let second = put(&mut g, P, "Wastes", Zone::Battlefield);
    assert_eq!(stats(&g, walker), (6, 6));
    g.change_controller(g.object_ref(second), Q);
    assert_eq!(stats(&g, walker), (5, 5));
    g.move_object(first, Zone::Graveyard);
    assert_eq!(stats(&g, walker), (4, 4));
}

#[test]
fn spatial_contortion_needs_colorless_and_ends_at_cleanup_or_zero_toughness() {
    for (name, expected) in [("Serra Angel", Some((7, 1))), ("Hill Giant", None)] {
        let mut g = scenario(P);
        let victim = put(&mut g, Q, name, Zone::Battlefield);
        let spell = card(&mut g, P, "Spatial Contortion", Zone::Hand);
        g.state.players[0].mana = [1, 1, 0, 0, 0, 0];
        reject(&mut g, Action::AnnounceCast { card: spell });
        g.state.players[0].mana = [1, 0, 0, 0, 0, 1];
        cast(&mut g, spell, Some(Target::Card(victim)));
        settle(&mut g);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        if let Some(pt) = expected {
            assert_eq!(stats(&g, victim), pt);
            g.finish_cleanup();
            assert_eq!(stats(&g, victim), (4, 4));
        } else {
            assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn warping_wail_exiles_by_either_stat_and_rechecks_both() {
    for name in ["Ancient Crab", "Kor Scythemaster"] {
        let mut g = scenario(P);
        let id = card(&mut g, P, "Warping Wail", Zone::Hand);
        let victim = put(&mut g, Q, name, Zone::Battlefield);
        let wrong = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        act(&mut g, Action::AnnounceCast { card: id });
        act(&mut g, Action::ChooseMode { mode: 0 });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(wrong),
            },
        );
        aim(&mut g, Target::Card(victim));
        pay(&mut g);
        let mut changed = g.clone();
        changed.add_counter(victim, CounterKind::PlusOne, 1);
        settle(&mut changed);
        assert!(changed.on_battlefield(victim));
        settle(&mut g);
        assert_eq!(g.object_view(victim).zone, Zone::Exile);
    }
}

#[test]
fn warping_wail_counters_only_sorceries_or_creates_an_immediate_mana_source() {
    let mut g = scenario(P);
    let sorcery = put(&mut g, P, "Divination", Zone::Hand);
    let instant = put(&mut g, P, "Shock", Zone::Hand);
    let id = card(&mut g, P, "Warping Wail", Zone::Hand);
    cast(&mut g, sorcery, None);
    cast(&mut g, instant, Some(Target::Player(Q)));
    act(&mut g, Action::AnnounceCast { card: id });
    let mut create = g.clone();
    branch(&mut g, Action::ChooseMode { mode: 1 });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Spell(instant),
        },
    );
    aim(&mut g, Target::Spell(sorcery));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    assert_eq!(g.state.players[1].life, 18);
    act(&mut create, Action::ChooseMode { mode: 2 });
    pay(&mut create);
    passes(&mut create);
    let scion = create.controlled_token_ids(P).next().unwrap();
    let o = create.object_view(scion);
    assert_eq!((o.power, o.toughness, o.colors), (1, 1, 0));
    assert!(o.has_subtype("Eldrazi") && o.has_subtype("Scion"));
    create.state.players[0].mana = [0; 6];
    branch(&mut create, mana(scion, 0, C));
    assert!(!create.on_battlefield(scion));
    assert_eq!(create.state.players[0].mana, C);
}
