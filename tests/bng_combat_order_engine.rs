//! CR 508.1j. The order of attack costs determines which permanents see payment.
use crate::{forks::branch, support::*};
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;

fn select_attackers(g: &mut Game, attackers: &[CardId]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for &card in attackers {
        act(g, Action::Attack { card });
    }
}

fn lockdown_attack(g: &mut Game) -> (CardId, CardId, CardId) {
    let scavenger = put(g, P, "Battlefield Scavenger", Zone::Battlefield);
    let lockdown = put(g, P, "Temporary Lockdown", Zone::Hand);
    cast(g, lockdown, None);
    settle(g);
    assert_eq!(g.object_view(scavenger).zone, Zone::Exile);

    let serpent = put(g, P, "Floodtide Serpent", Zone::Battlefield);
    let walker = put(g, P, "Gust Walker", Zone::Battlefield);
    select_attackers(g, &[serpent, walker]);
    (scavenger, lockdown, walker)
}

#[test]
fn returning_lockdown_before_exertion_restores_the_scavenger_in_time() {
    let mut g = scenario(P);
    let draw = put(&mut g, P, "Island", Zone::Library);
    let (scavenger, lockdown, walker) = lockdown_attack(&mut g);
    act(&mut g, Action::FinishAttackers);
    act(&mut g, Action::ChooseAttackExert { exert: true });
    assert!(g.observe(P).exertions.is_none());
    let object = g.object_ref(lockdown);
    branch(&mut g, Action::ChooseAttackReturn { object });

    assert_eq!(g.object_view(lockdown).zone, Zone::Hand);
    assert!(g.on_battlefield(scavenger));
    assert_eq!(g.state.attackers.len(), 2);
    assert_eq!(
        g.state.stack.len() + g.state.ordering_triggers.len(),
        2,
        "both the returned Scavenger and the exerted Walker must trigger"
    );
    let id = g
        .state
        .ordering_triggers
        .iter()
        .find(|trigger| trigger.source.unwrap().object == g.object_ref(walker))
        .unwrap()
        .id;
    act(&mut g, Action::PutTrigger { id });
    assert_eq!(
        g.state.stack.last().unwrap().source.unwrap().object,
        g.object_ref(scavenger)
    );
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Discard { card: lockdown });
    settle(&mut g);
    assert_eq!(g.object_view(lockdown).zone, Zone::Graveyard);
    assert_eq!(g.object_view(draw).zone, Zone::Hand);
    assert_eq!(stats(&g, walker), (3, 3));
    assert!(g.keywords(walker).contains(Keywords::FLYING));
}

#[test]
fn exerting_before_returning_lockdown_only_triggers_the_walker() {
    let mut g = scenario(P);
    put(&mut g, P.other(), "Archangel of Tithes", Zone::Battlefield);
    let (scavenger, lockdown, walker) = lockdown_attack(&mut g);
    let before = g.snapshot();
    act(&mut g, Action::FinishAttackers);
    let choice = g.observe(P).attack_exert_choice.unwrap();
    assert_eq!(choice.attacker, g.object_ref(walker));
    let exert = |attacker, ability_line| Action::PayAttackExert {
        attacker,
        ability_line,
    };
    let pay = exert(choice.attacker, choice.ability_line);
    act(&mut g, Action::ChooseAttackExert { exert: true });
    reject(&mut g, pay.clone());
    branch(
        &mut g,
        Action::PayAttackCost {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    let mut stale = choice.attacker;
    stale.generation += 1;
    reject(&mut g, exert(stale, choice.ability_line));
    reject(&mut g, exert(choice.attacker, choice.ability_line + 1));
    branch(&mut g, pay.clone());
    reject(&mut g, pay);
    assert_eq!(g.observe(P).exertions.unwrap()[0].object, choice.attacker);
    assert_eq!(g.object_view(scavenger).zone, Zone::Exile);
    assert!(g.state.stack.is_empty());
    assert!(g.state.attackers.is_empty());
    let mut cancel = g.clone();
    branch(&mut cancel, Action::AbortAttackPayment);
    assert_eq!(cancel.snapshot(), before);

    let object = g.object_ref(lockdown);
    branch(&mut g, Action::ChooseAttackReturn { object });
    assert!(g.on_battlefield(scavenger));
    assert_eq!(g.state.attackers.len(), 2);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.stack[0].source.unwrap().object, choice.attacker);
    settle(&mut g);
    assert_eq!(g.object_view(lockdown).zone, Zone::Hand);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 0);
    assert_eq!(stats(&g, walker), (3, 3));
    assert!(g.keywords(walker).contains(Keywords::FLYING));
}

#[test]
fn enlist_can_tap_between_returns_and_uses_the_contributors_departure_power() {
    let mut g = scenario(P);
    put(&mut g, P.other(), "Archangel of Tithes", Zone::Battlefield);
    let [first, second] = [(); 2].map(|()| put(&mut g, P, "Floodtide Serpent", Zone::Battlefield));
    let attacker = put(&mut g, P, "Benalish Faithbonder", Zone::Battlefield);
    let courser = put(&mut g, P, "Nyxborn Courser", Zone::Battlefield);
    let anthem = put(&mut g, P, "Glorious Anthem", Zone::Battlefield);
    let contributor = g.object_ref(courser);
    let tap = Action::PayEnlist { contributor };
    let return_courser = Action::ChooseAttackReturn {
        object: contributor,
    };
    let return_anthem = Action::ChooseAttackReturn {
        object: g.object_ref(anthem),
    };
    select_attackers(&mut g, &[first, second, attacker]);
    let before = g.snapshot();
    act(&mut g, Action::FinishAttackers);
    act(
        &mut g,
        Action::ChooseEnlist {
            contributor: Some(contributor),
        },
    );
    reject(&mut g, tap.clone());
    branch(
        &mut g,
        Action::PayAttackCost {
            payment: [0, 0, 0, 0, 0, 3],
        },
    );
    let mut stale = contributor;
    stale.generation += 1;
    reject(&mut g, Action::PayEnlist { contributor: stale });
    reject(&mut g, return_courser.clone());

    // The contributor can leave only after it taps. Whether the Anthem
    // still boosts it when it leaves determines the enlist bonus.
    for (anthem_before_tap, anthem_before_courser) in [(true, true), (false, true), (false, false)]
    {
        let mut trial = g.clone();
        if anthem_before_tap {
            branch(&mut trial, return_anthem.clone());
            reject(&mut trial, return_courser.clone());
        }
        assert!(!trial.object_view(courser).tapped);
        branch(&mut trial, tap.clone());
        reject(&mut trial, tap.clone());
        assert!(trial.object_view(courser).tapped);
        assert_eq!(
            stats(&trial, courser).0,
            if anthem_before_tap { 2 } else { 3 }
        );
        assert!(trial.state.stack.is_empty());
        assert!(trial.state.attackers.is_empty());
        let mut cancel = trial.clone();
        branch(&mut cancel, Action::AbortAttackPayment);
        assert_eq!(cancel.snapshot(), before);

        if !anthem_before_tap && anthem_before_courser {
            branch(&mut trial, return_anthem.clone());
        }
        let power = if anthem_before_courser { 2 } else { 3 };
        assert_eq!(stats(&trial, courser).0, power);
        branch(&mut trial, return_courser.clone());
        if !anthem_before_courser {
            branch(&mut trial, return_anthem.clone());
        }
        assert_eq!(trial.object_view(courser).zone, Zone::Hand);
        assert_eq!(trial.object_view(anthem).zone, Zone::Hand);
        assert_eq!(trial.state.attackers.len(), 3);
        assert_eq!(trial.state.stack.len(), 1);
        assert_eq!(
            trial.state.stack[0].source.unwrap().object,
            trial.object_ref(attacker)
        );
        assert_eq!(stats(&trial, attacker), (1, 3));
        settle(&mut trial);
        assert_eq!(stats(&trial, attacker), (1 + power, 3));
    }
}

#[test]
fn reserved_contributor_marks_a_wide_single_return_menu_as_partial() {
    let mut g = scenario(P);
    let serpent = put(&mut g, P, "Floodtide Serpent", Zone::Battlefield);
    let attacker = put(&mut g, P, "Benalish Faithbonder", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let contributor = Some(g.object_ref(bear));
    let returns = [(); 65].map(|()| {
        let id = put(&mut g, P, "Leyline of Anticipation", Zone::Battlefield);
        Action::ChooseAttackReturn {
            object: g.object_ref(id),
        }
    });
    select_attackers(&mut g, &[serpent, attacker]);
    let before = g.snapshot();
    act(&mut g, Action::FinishAttackers);
    act(&mut g, Action::ChooseEnlist { contributor });
    let menu = g.legal_action_space();
    assert!(menu.choices.contains(&returns[63]));
    assert!(!menu.choices.contains(&returns[64]));
    let mut raw = g.clone();
    act(&mut raw, returns[64].clone());
    assert_eq!(raw.state.attackers.len(), 2);
    assert!(menu.manual_actions && g.observe(P).manual_actions);
    assert!(!g.observe(P.other()).manual_actions);
    branch(&mut g, Action::AbortAttackPayment);
    assert_eq!(g.snapshot(), before);
}

#[test]
fn linked_enlist_marks_a_wide_release_menu_as_partial_even_on_a_small_board() {
    let mut g = scenario(P);
    let bodies = [(); 171].map(|()| put(&mut g, P, "Raging Goblin", Zone::Battlefield));
    let lockdown = put(&mut g, P, "Temporary Lockdown", Zone::Hand);
    cast(&mut g, lockdown, None);
    settle(&mut g);
    let serpent = put(&mut g, P, "Floodtide Serpent", Zone::Battlefield);
    let attacker = put(&mut g, P, "Benalish Faithbonder", Zone::Battlefield);
    select_attackers(&mut g, &[serpent, attacker]);
    let before = g.snapshot();
    act(&mut g, Action::FinishAttackers);
    let enlist = bodies.map(|id| Action::ChooseEnlist {
        contributor: Some(g.object_ref(id)),
    });
    let menu = g.legal_action_space();
    assert!(menu.choices.contains(&enlist[63]));
    assert!(!menu.choices.contains(&enlist[64]));
    let mut raw = g.clone();
    act(&mut raw, enlist[170].clone());
    branch(&mut raw, Action::AbortAttackPayment);
    assert_eq!(raw.snapshot(), before);
    assert!(menu.manual_actions && g.observe(P).manual_actions);
    assert!(!g.observe(P.other()).manual_actions);
}

#[test]
fn returning_lockdown_enables_a_summoning_sick_battlefield_contributor() {
    let mut g = scenario(P);
    let gallia = put(&mut g, P, "Gallia of the Endless Dance", Zone::Battlefield);
    let prison = put(&mut g, P, "Temporary Lockdown", Zone::Hand);
    cast(&mut g, prison, None);
    settle(&mut g);
    assert_eq!(g.object_view(gallia).zone, Zone::Exile);
    let satyr = put(&mut g, P, "Satyr Wayfinder", Zone::Hand);
    cast(&mut g, satyr, None);
    for _ in 0..4 {
        act(&mut g, Action::Pass);
    }
    act(&mut g, Action::FinishLibrarySelection);
    settle(&mut g);
    let other = put(&mut g, P, "Leyline of Anticipation", Zone::Battlefield);
    let serpent = put(&mut g, P, "Floodtide Serpent", Zone::Battlefield);
    let attacker = put(&mut g, P, "Benalish Faithbonder", Zone::Battlefield);
    select_attackers(&mut g, &[serpent, attacker]);
    let before = g.snapshot();
    act(&mut g, Action::FinishAttackers);
    let contributor = g.object_ref(satyr);
    let enlist = Action::ChooseEnlist {
        contributor: Some(contributor),
    };
    let mut barred = g.clone();
    put(
        &mut barred,
        P.other(),
        "Containment Priest",
        Zone::Battlefield,
    );
    reject(&mut barred, enlist.clone());
    assert!(g.legal_actions().contains(&enlist));
    branch(&mut g, enlist);
    reject(&mut g, Action::PayEnlist { contributor });
    let object = g.object_ref(other);
    reject(&mut g, Action::ChooseAttackReturn { object });
    let mut cancel = g.clone();
    branch(&mut cancel, Action::AbortAttackPayment);
    assert_eq!(cancel.snapshot(), before);
    let object = g.object_ref(prison);
    branch(&mut g, Action::ChooseAttackReturn { object });
    assert_eq!(g.object_ref(satyr), contributor);
    assert!(g.object_view(satyr).tapped);
    assert_eq!(stats(&g, satyr), (2, 2));
    settle(&mut g);
    assert_eq!(stats(&g, attacker), (3, 3));
}

#[test]
fn the_owner_cannot_pay_a_second_return_with_an_opponents_captive_audience() {
    let mut g = scenario(P);
    let audience = put(&mut g, P, "Captive Audience", Zone::Hand);
    cast(&mut g, audience, None);
    settle(&mut g);
    assert_eq!(g.object_view(audience).controller, P.other());
    let light = put(&mut g, P, "Banishing Light", Zone::Hand);
    cast(&mut g, light, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(audience),
        },
    );
    settle(&mut g);
    assert_eq!(g.object_view(audience).zone, Zone::Exile);

    let [first, second] = [(); 2].map(|()| put(&mut g, P, "Floodtide Serpent", Zone::Battlefield));
    select_attackers(&mut g, &[first]);
    reject(&mut g, Action::Attack { card: second });
    act(&mut g, Action::FinishAttackers);
    let object = g.object_ref(light);
    branch(&mut g, Action::ChooseAttackReturn { object });
    assert_eq!(g.state.attackers.len(), 1);
    let returned = g.object_view(audience);
    assert_eq!(returned.zone, Zone::Battlefield);
    assert_eq!(returned.owner, P);
    assert_eq!(returned.controller, P.other());
}

fn suspended_audience() -> (Game, ObjectRef, ObjectRef, [CardId; 4]) {
    let mut g = scenario(P.other());
    let audience = put(&mut g, P.other(), "Captive Audience", Zone::Hand);
    cast(&mut g, audience, None);
    settle(&mut g);
    assert_eq!(g.object_view(audience).controller, P);
    g.state.active = P;
    g.state.priority = P;
    let support = [
        "Starfield of Nyx",
        "Temur Ascendancy",
        "Leyline of Anticipation",
        "Leyline of Anticipation",
    ]
    .map(|name| put(&mut g, P, name, Zone::Battlefield));
    assert_eq!(stats(&g, audience), (7, 7));
    let field = put(&mut g, P, "Suspension Field", Zone::Hand);
    cast(&mut g, field, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(audience),
        },
    );
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.object_view(audience).zone, Zone::Exile);
    let object = g.object_ref(field);
    let exiled = g.object_ref(audience);
    (g, object, exiled, support)
}

#[test]
fn a_released_opposing_enchantment_can_pay_a_second_return_after_control_replacement() {
    let (mut two, object, exiled, support) = suspended_audience();
    let audience = exiled.card;
    let [first, second] =
        [(); 2].map(|()| put(&mut two, P, "Floodtide Serpent", Zone::Battlefield));
    for id in support {
        two.move_object(id, Zone::Hand);
    }
    select_attackers(&mut two, &[first]);
    branch(&mut two, Action::Attack { card: second });
    act(&mut two, Action::FinishAttackers);
    branch(&mut two, Action::ChooseAttackReturn { object });
    assert_eq!(two.object_view(audience).controller, P);
    reject(&mut two, Action::ChooseAttackReturn { object: exiled });
    let payment = two.object_ref(audience);
    branch(&mut two, Action::ChooseAttackReturn { object: payment });
    assert_eq!(two.object_view(audience).zone, Zone::Hand);
    assert_eq!(two.object_view(audience).owner, P.other());
    assert_eq!(two.state.attackers.len(), 2);
}

#[test]
fn a_released_opposing_enchantment_can_pay_enlist_after_control_replacement() {
    let (mut g, object, exiled, support) = suspended_audience();
    let audience = exiled.card;
    let first = put(&mut g, P, "Floodtide Serpent", Zone::Battlefield);
    let attacker = put(&mut g, P, "Benalish Faithbonder", Zone::Battlefield);
    select_attackers(&mut g, &[first, attacker]);
    act(&mut g, Action::FinishAttackers);
    let choice = Action::ChooseEnlist {
        contributor: Some(exiled),
    };
    let mut no_haste = g.clone();
    no_haste.move_object(support[1], Zone::Hand);
    put(
        &mut no_haste,
        P,
        "Leyline of Anticipation",
        Zone::Battlefield,
    );
    reject(&mut no_haste, choice.clone());
    branch(&mut g, choice);
    branch(&mut g, Action::ChooseAttackReturn { object });
    let returned = g.object_view(audience);
    assert_ne!(returned.reference, exiled);
    assert_eq!(returned.controller, P);
    assert_eq!(returned.owner, P.other());
    assert!(returned.tapped);
    assert_eq!(stats(&g, audience), (7, 7));
    assert_eq!(g.state.attackers.len(), 2);
}

#[test]
fn returning_a_type_changing_aura_can_restore_a_contributor() {
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let moon = put(&mut g, P, "Imprisoned in the Moon", Zone::Hand);
    cast(&mut g, moon, Some(Target::Card(bear)));
    settle(&mut g);
    assert_eq!(g.object_view(bear).kinds, LAND_KIND);
    let serpent = put(&mut g, P, "Floodtide Serpent", Zone::Battlefield);
    let attacker = put(&mut g, P, "Benalish Faithbonder", Zone::Battlefield);
    select_attackers(&mut g, &[serpent, attacker]);
    act(&mut g, Action::FinishAttackers);
    let contributor = g.object_ref(bear);
    let enlist = Action::ChooseEnlist {
        contributor: Some(contributor),
    };
    assert!(g.legal_actions().contains(&enlist));
    branch(&mut g, enlist);
    reject(&mut g, Action::PayEnlist { contributor });
    let object = g.object_ref(moon);
    branch(&mut g, Action::ChooseAttackReturn { object });
    assert!(g.object_view(bear).tapped);
    assert_eq!(g.object_ref(bear), contributor);
    settle(&mut g);
    assert_eq!(stats(&g, attacker), (3, 3));
}

#[test]
fn returning_both_type_changing_auras_can_restore_one_contributor_in_either_order() {
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let moons = [(); 2].map(|()| {
        let moon = put(&mut g, P, "Imprisoned in the Moon", Zone::Hand);
        cast(&mut g, moon, Some(Target::Card(bear)));
        settle(&mut g);
        assert_eq!(g.object_view(bear).kinds, LAND_KIND);
        g.object_ref(moon)
    });
    let [first, second] = [(); 2].map(|()| put(&mut g, P, "Floodtide Serpent", Zone::Battlefield));
    let attacker = put(&mut g, P, "Benalish Faithbonder", Zone::Battlefield);
    let contributor = g.object_ref(bear);
    let enlist = Action::ChooseEnlist {
        contributor: Some(contributor),
    };
    let mut short = g.clone();
    select_attackers(&mut short, &[first, attacker]);
    act(&mut short, Action::FinishAttackers);
    reject(&mut short, enlist.clone());

    select_attackers(&mut g, &[first, second, attacker]);
    let before = g.snapshot();
    act(&mut g, Action::FinishAttackers);
    assert!(g.legal_actions().contains(&enlist));
    branch(&mut g, enlist);
    for [a, b] in [moons, [moons[1], moons[0]]] {
        let mut trial = g.clone();
        branch(&mut trial, Action::ChooseAttackReturn { object: a });
        assert_eq!(trial.object_view(bear).kinds, LAND_KIND);
        reject(&mut trial, Action::PayEnlist { contributor });
        let mut cancel = trial.clone();
        branch(&mut cancel, Action::AbortAttackPayment);
        assert_eq!(cancel.snapshot(), before);
        branch(&mut trial, Action::ChooseAttackReturn { object: b });
        assert_eq!(trial.object_ref(bear), contributor);
        assert!(trial.object_view(bear).tapped);
        settle(&mut trial);
        assert_eq!(stats(&trial, attacker), (3, 3));
    }
}

#[test]
fn returned_attachment_can_enable_a_deferred_tap() {
    let mut g = scenario(P);
    // The first legal host does not enable the reserved tap.
    let other = put(&mut g, P.other(), "Hill Giant", Zone::Battlefield);
    let bearer = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let aura = put(&mut g, P, "Hammerhand", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(bearer)));
    for _ in 0..2 {
        act(&mut g, Action::Pass);
    }
    choose(&mut g, |action| {
        matches!(action, Action::ChooseTarget { .. })
    });
    settle(&mut g);
    let prison = put(&mut g, P, "Temporary Lockdown", Zone::Hand);
    cast(&mut g, prison, None);
    settle(&mut g);
    assert_eq!(g.object_view(aura).zone, Zone::Exile);
    g.state.objects[bearer as usize].summoning_sick = true;
    let serpent = put(&mut g, P, "Floodtide Serpent", Zone::Battlefield);
    let attacker = put(&mut g, P, "Benalish Faithbonder", Zone::Battlefield);
    select_attackers(&mut g, &[serpent, attacker]);
    let before = g.snapshot();
    act(&mut g, Action::FinishAttackers);
    let contributor = g.object_ref(bearer);
    let enlist = Action::ChooseEnlist {
        contributor: Some(contributor),
    };
    assert!(g.legal_actions().contains(&enlist));
    branch(&mut g, enlist);
    reject(&mut g, Action::PayEnlist { contributor });
    let object = g.object_ref(prison);
    branch(&mut g, Action::ChooseAttackReturn { object });
    let mut wrong_host = g.clone();
    let object = wrong_host.object_ref(other);
    branch(&mut wrong_host, Action::ChooseAuraAttachment { object });
    branch(&mut wrong_host, Action::AbortAttackPayment);
    assert_eq!(wrong_host.snapshot(), before);
    branch(
        &mut g,
        Action::ChooseAuraAttachment {
            object: contributor,
        },
    );
    assert_eq!(g.object_view(aura).attached_to, Some(contributor));
    assert!(g.object_view(bearer).tapped);
}

#[test]
fn two_auras_released_together_can_enable_two_distinct_contributors() {
    for copies in 1..=2 {
        let mut g = scenario(P);
        let bearers = [(); 2].map(|()| put(&mut g, P, "Hill Giant", Zone::Battlefield));
        for &id in &bearers {
            g.state.objects[id as usize].summoning_sick = true;
        }
        let mut auras = Vec::new();
        for &id in &bearers[..copies] {
            let aura = put(&mut g, P, "Hammerhand", Zone::Battlefield);
            g.state.objects[aura as usize].attached_to = Some(g.object_ref(id));
            auras.push(aura);
        }
        let prison = put(&mut g, P, "Temporary Lockdown", Zone::Hand);
        cast(&mut g, prison, None);
        settle(&mut g);
        assert_eq!(g.state.exile_links.len(), copies);
        let serpent = put(&mut g, P, "Floodtide Serpent", Zone::Battlefield);
        let [first, second] =
            [(); 2].map(|()| put(&mut g, P, "Benalish Faithbonder", Zone::Battlefield));
        select_attackers(&mut g, &[serpent, first, second]);
        let before = g.snapshot();
        act(&mut g, Action::FinishAttackers);
        let [a, b] = bearers.map(|card| g.object_ref(card));
        let reserve = |contributor| Action::ChooseEnlist {
            contributor: Some(contributor),
        };
        branch(&mut g, reserve(a));
        if copies == 1 {
            reject(&mut g, reserve(b));
            continue;
        }
        assert!(g.legal_actions().contains(&reserve(b)));
        branch(&mut g, reserve(b));
        let object = g.object_ref(prison);
        branch(&mut g, Action::ChooseAttackReturn { object });
        let attach = |object| Action::ChooseAuraAttachment { object };
        branch(&mut g, attach(a));
        let mut stacked = g.clone();
        branch(&mut stacked, attach(a));
        branch(&mut g, attach(b));
        for game in [&mut stacked, &mut g] {
            if matches!(game.state.pending, Pending::EntryTimestamp { .. }) {
                choose(game, |act| {
                    matches!(act, Action::ChooseEntryTimestamp { .. })
                });
            }
        }
        branch(&mut stacked, Action::AbortAttackPayment);
        assert_eq!(stacked.snapshot(), before);
        assert_eq!(g.state.attackers.len(), 3);
        for contributor in [a, b] {
            assert!(g.object_view(contributor.card).tapped);
            assert!(
                auras
                    .iter()
                    .any(|&id| g.object_view(id).attached_to == Some(contributor))
            );
        }
    }
}

#[test]
fn contributors_can_become_eligible_on_different_returns() {
    let mut g = scenario(P);
    let pairs = [(); 2].map(|()| {
        let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let aura = put(&mut g, P, "Imprisoned in the Moon", Zone::Hand);
        cast(&mut g, aura, Some(Target::Card(bear)));
        settle(&mut g);
        assert_eq!(g.object_view(bear).kinds, LAND_KIND);
        (g.object_ref(bear), g.object_ref(aura))
    });
    let serpents = [(); 2].map(|()| put(&mut g, P, "Floodtide Serpent", Zone::Battlefield));
    let attackers = [(); 2].map(|()| put(&mut g, P, "Benalish Faithbonder", Zone::Battlefield));
    let mut short = g.clone();
    select_attackers(&mut short, &[serpents[0], attackers[0], attackers[1]]);
    act(&mut short, Action::FinishAttackers);
    act(
        &mut short,
        Action::ChooseEnlist {
            contributor: Some(pairs[0].0),
        },
    );
    reject(
        &mut short,
        Action::ChooseEnlist {
            contributor: Some(pairs[1].0),
        },
    );

    select_attackers(
        &mut g,
        &[serpents[0], serpents[1], attackers[0], attackers[1]],
    );
    let before = g.snapshot();
    act(&mut g, Action::FinishAttackers);
    for (contributor, _) in pairs {
        let enlist = Action::ChooseEnlist {
            contributor: Some(contributor),
        };
        assert!(g.legal_actions().contains(&enlist));
        branch(&mut g, enlist);
    }
    for [first, second] in [pairs, [pairs[1], pairs[0]]] {
        let mut trial = g.clone();
        reject(
            &mut trial,
            Action::PayEnlist {
                contributor: first.0,
            },
        );
        branch(&mut trial, Action::ChooseAttackReturn { object: first.1 });
        reject(
            &mut trial,
            Action::PayEnlist {
                contributor: second.0,
            },
        );
        branch(
            &mut trial,
            Action::PayEnlist {
                contributor: first.0,
            },
        );
        let mut cancel = trial.clone();
        branch(&mut cancel, Action::AbortAttackPayment);
        assert_eq!(cancel.snapshot(), before);
        branch(&mut trial, Action::ChooseAttackReturn { object: second.1 });
        for (contributor, _) in pairs {
            assert!(trial.object_view(contributor.card).tapped);
        }
        assert_eq!(trial.state.attackers.len(), 4);
    }
}

#[test]
fn a_returned_aura_can_leave_a_released_contributors_haste_source_alone() {
    let mut g = scenario(P);
    // Illegal hosts must not consume the budget for alternate attachments.
    for _ in 0..65 {
        put(&mut g, P.other(), "Forest", Zone::Battlefield);
    }
    // Gallia occupies the first legal host slot when the Aura comes back.
    let gallia = put(&mut g, P, "Gallia of the Endless Dance", Zone::Hand);
    let giant = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let satyr = put(&mut g, P, "Satyr Wayfinder", Zone::Battlefield);
    let aura = put(&mut g, P, "Kenrith's Transformation", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(giant)));
    settle(&mut g);
    let prison = put(&mut g, P, "Temporary Lockdown", Zone::Hand);
    cast(&mut g, prison, None);
    settle(&mut g);
    assert_eq!(g.object_view(aura).zone, Zone::Exile);
    assert_eq!(g.object_view(satyr).zone, Zone::Exile);
    cast(&mut g, gallia, None);
    settle(&mut g);
    let serpent = put(&mut g, P, "Floodtide Serpent", Zone::Battlefield);
    let attacker = put(&mut g, P, "Benalish Faithbonder", Zone::Battlefield);
    select_attackers(&mut g, &[serpent, attacker]);
    let before = g.snapshot();
    act(&mut g, Action::FinishAttackers);
    let contributor = Some(g.object_ref(satyr));
    branch(&mut g, Action::ChooseEnlist { contributor });
    let object = g.object_ref(prison);
    branch(&mut g, Action::ChooseAttackReturn { object });
    let mut lost_haste = g.clone();
    let object = g.object_ref(gallia);
    branch(&mut lost_haste, Action::ChooseAuraAttachment { object });
    assert!(!lost_haste.object_view(satyr).tapped);
    branch(&mut lost_haste, Action::AbortAttackPayment);
    assert_eq!(lost_haste.snapshot(), before);
    let object = g.object_ref(giant);
    branch(&mut g, Action::ChooseAuraAttachment { object });
    assert_eq!(g.object_view(aura).attached_to, Some(object));
    assert!(g.object_view(satyr).tapped);
    assert_eq!(g.state.attackers.len(), 2);
}

#[test]
fn only_a_skipped_distinct_creature_release_marks_attack_funding_partial() {
    fn link(g: &mut Game, source: ObjectRef, name: &str) {
        let id = put(g, P, name, Zone::Exile);
        g.state.exile_links.push(ExileLink {
            source,
            exiled: g.object_ref(id),
            return_zone: Zone::Battlefield,
            ability_origin: None,
        });
    }

    let mut g = scenario(P);
    let prisons = [(); 8].map(|()| {
        let id = put(&mut g, P, "Temporary Lockdown", Zone::Battlefield);
        let source = g.object_ref(id);
        for name in [
            "Brain Maggot",
            "Eidolon of Philosophy",
            "Gnarled Scarhide",
            "Hateful Eidolon",
            "Hypnotic Siren",
            "Nyxborn Rollicker",
            "Nyxborn Shieldmate",
            "Spirited Companion",
        ] {
            link(&mut g, source, name);
        }
        source
    });
    // The ninth Serpent needs an enchantment released by one of the eight Lockdowns.
    let serpents = [(); 9].map(|()| put(&mut g, P, "Floodtide Serpent", Zone::Battlefield));
    select_attackers(&mut g, &serpents);
    let funding = |g: &Game| {
        let mut partial = false;
        let payable = g.combat_tax_menu_fundable(P, 0, &mut partial);
        (payable, partial)
    };
    assert_eq!(funding(&g), (true, false));

    // Priest prevents all 64 releases. A second copy under the same source
    // reuses its projection, while another distinct creature needs a 65th.
    put(&mut g, P.other(), "Containment Priest", Zone::Battlefield);
    assert_eq!(funding(&g), (false, false));
    link(&mut g, prisons[0], "Spirited Companion");
    assert_eq!(funding(&g), (false, false));
    link(&mut g, prisons[0], "Nyxborn Eidolon");
    assert_eq!(funding(&g), (false, true));
}

#[test]
fn a_wide_return_cannot_hide_a_later_direct_payment() {
    let mut g = scenario(P);
    let prison = put(&mut g, P, "Temporary Lockdown", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let moon = put(&mut g, P, "Imprisoned in the Moon", Zone::Hand);
    cast(&mut g, moon, Some(Target::Card(bear)));
    settle(&mut g);
    // While Moon remains, projected entrants need their individual
    // replacement checks. The first return exceeds the 64-form allowance.
    let source = g.object_ref(prison);
    for card in Card::ALL
        .into_iter()
        .filter(|card| {
            card.kind_mask() == CREATURE_KIND
                && matches!(card.info().mana_cost, "{W}" | "{U}" | "{B}" | "{R}" | "{G}")
        })
        .take(65)
    {
        let id = spawn(&mut g, P.other(), card, Zone::Exile);
        g.state.exile_links.push(ExileLink {
            source,
            exiled: g.object_ref(id),
            return_zone: Zone::Battlefield,
            ability_origin: None,
        });
    }
    assert_eq!(g.state.exile_links.len(), 65);
    put(&mut g, P.other(), "Archangel of Tithes", Zone::Battlefield);
    let serpent = put(&mut g, P, "Floodtide Serpent", Zone::Battlefield);
    let attacker = put(&mut g, P, "Benalish Faithbonder", Zone::Battlefield);
    select_attackers(&mut g, &[serpent, attacker]);
    act(&mut g, Action::FinishAttackers);
    let contributor = Some(g.object_ref(bear));
    let menu = g.legal_action_space();
    assert!(menu.manual_actions && !g.observe(P.other()).manual_actions);
    branch(&mut g, Action::ChooseEnlist { contributor });
    assert!(g.observe(P).manual_actions && !g.observe(P.other()).manual_actions);
    branch(
        &mut g,
        Action::PayAttackCost {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    assert!(g.observe(P).manual_actions && !g.observe(P.other()).manual_actions);
    let object = g.object_ref(moon);
    branch(&mut g, Action::ChooseAttackReturn { object });
    assert!(g.object_view(bear).tapped);
    assert!(g.on_battlefield(prison));
}

#[test]
fn simultaneous_release_supplies_its_own_enlist_haste_provider() {
    for gallia in [false, true] {
        let mut g = scenario(P);
        let satyr = put(&mut g, P, "Satyr Wayfinder", Zone::Battlefield);
        if gallia {
            put(&mut g, P, "Gallia of the Endless Dance", Zone::Battlefield);
        }
        let prison = put(&mut g, P, "Temporary Lockdown", Zone::Hand);
        cast(&mut g, prison, None);
        settle(&mut g);
        let serpent = put(&mut g, P, "Floodtide Serpent", Zone::Battlefield);
        let attacker = put(&mut g, P, "Benalish Faithbonder", Zone::Battlefield);
        select_attackers(&mut g, &[serpent, attacker]);
        act(&mut g, Action::FinishAttackers);
        let enlist = Action::ChooseEnlist {
            contributor: Some(g.object_ref(satyr)),
        };
        if !gallia {
            reject(&mut g, enlist);
            continue;
        }
        assert!(g.legal_actions().contains(&enlist));
        branch(&mut g, enlist);
        let object = g.object_ref(prison);
        branch(&mut g, Action::ChooseAttackReturn { object });
        assert!(g.object_view(satyr).tapped);
        assert_eq!(stats(&g, satyr), (2, 2));
        let id = g
            .state
            .ordering_triggers
            .iter()
            .find(|t| t.source.unwrap().object == g.object_ref(satyr))
            .unwrap()
            .id;
        act(&mut g, Action::PutTrigger { id });
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        assert_eq!(stats(&g, attacker), (3, 3));
    }
}

#[test]
fn separate_releases_can_supply_a_contributor_and_its_haste_grant_in_either_order() {
    let mut g = scenario(P);
    let [(first, gallia), (second, satyr)] = ["Gallia of the Endless Dance", "Satyr Wayfinder"]
        .map(|name| {
            let body = put(&mut g, P, name, Zone::Battlefield);
            let prison = put(&mut g, P, "Temporary Lockdown", Zone::Hand);
            cast(&mut g, prison, None);
            settle(&mut g);
            assert_eq!(g.object_view(body).zone, Zone::Exile);
            (g.object_ref(prison), g.object_ref(body))
        });
    let [a, b] = [(); 2].map(|()| put(&mut g, P, "Floodtide Serpent", Zone::Battlefield));
    let attacker = put(&mut g, P, "Benalish Faithbonder", Zone::Battlefield);
    let enlist = Action::ChooseEnlist {
        contributor: Some(satyr),
    };
    let mut short = g.clone();
    select_attackers(&mut short, &[a, attacker]);
    act(&mut short, Action::FinishAttackers);
    reject(&mut short, enlist.clone());

    select_attackers(&mut g, &[a, b, attacker]);
    let before = g.snapshot();
    act(&mut g, Action::FinishAttackers);
    for name in ["Containment Priest", "Authority of the Consuls"] {
        let mut barred = g.clone();
        put(&mut barred, P.other(), name, Zone::Battlefield);
        reject(&mut barred, enlist.clone());
    }
    assert!(g.legal_actions().contains(&enlist));
    // Both public release batches grow together. Charge an exact enlist
    // proposal independently of the indexed menu's other contributors.
    for count in [40, 171] {
        let mut wide = g.clone();
        for _ in 0..count {
            for source in [first, second] {
                let id = put(&mut wide, P.other(), "Bear Cub", Zone::Exile);
                wide.state.exile_links.push(ExileLink {
                    source,
                    exiled: wide.object_ref(id),
                    return_zone: Zone::Battlefield,
                    ability_origin: None,
                });
            }
        }
        Game::limit_next_legality_check(2000 * wide.state.objects.len());
        assert_eq!(
            wide.check_work(|| wide.visit_requested_actions(Some(&enlist), |a| a == enlist)),
            Some(true),
            "enlist with {count} other entrants in each batch"
        );
    }
    branch(&mut g, enlist);
    for [early, late] in [[first, second], [second, first]] {
        let mut trial = g.clone();
        branch(&mut trial, Action::ChooseAttackReturn { object: early });
        reject(&mut trial, Action::PayEnlist { contributor: satyr });
        if early == second {
            let contributor = trial.object_ref(satyr.card);
            assert_ne!(contributor, satyr);
            reject(&mut trial, Action::PayEnlist { contributor });
        }
        let mut cancel = trial.clone();
        branch(&mut cancel, Action::AbortAttackPayment);
        assert_eq!(cancel.snapshot(), before);
        branch(&mut trial, Action::ChooseAttackReturn { object: late });
        assert_ne!(trial.object_ref(gallia.card), gallia);
        assert_ne!(trial.object_ref(satyr.card), satyr);
        assert!(trial.object_view(satyr.card).tapped);
        assert!(!trial.object_view(gallia.card).tapped);
        assert_eq!(stats(&trial, satyr.card), (2, 2));
        assert_eq!(trial.state.attackers.len(), 3);
    }
}

#[test]
fn released_enchantment_can_enlist_as_a_hasty_creature() {
    let mut g = scenario(P);
    let tempest = put(&mut g, P, "Dragon Tempest", Zone::Battlefield);
    let prison = put(&mut g, P, "Temporary Lockdown", Zone::Hand);
    cast(&mut g, prison, None);
    settle(&mut g);
    put(&mut g, P, "Starfield of Nyx", Zone::Battlefield);
    put(&mut g, P, "Temur Ascendancy", Zone::Battlefield);
    for _ in 0..2 {
        put(&mut g, P, "Leyline of Anticipation", Zone::Battlefield);
    }
    // Lockdown leaves first. Starfield sees four enchantments when Priest
    // checks the replacement, and five once Tempest is on the battlefield.
    put(&mut g, P.other(), "Containment Priest", Zone::Battlefield);
    let serpent = put(&mut g, P, "Floodtide Serpent", Zone::Battlefield);
    let attacker = put(&mut g, P, "Benalish Faithbonder", Zone::Battlefield);
    select_attackers(&mut g, &[serpent, attacker]);
    act(&mut g, Action::FinishAttackers);
    let enlist = Action::ChooseEnlist {
        contributor: Some(g.object_ref(tempest)),
    };
    let mut barred = g.clone();
    put(&mut barred, P, "Leyline of Anticipation", Zone::Battlefield);
    reject(&mut barred, enlist.clone());
    assert!(g.legal_actions().contains(&enlist));
    branch(&mut g, enlist);
    let object = g.object_ref(prison);
    branch(&mut g, Action::ChooseAttackReturn { object });
    assert!(g.object_view(tempest).tapped);
    assert_eq!(stats(&g, tempest), (2, 2));
    settle(&mut g);
    assert_eq!(stats(&g, attacker), (3, 3));
}

#[test]
fn enlist_can_tap_a_hasty_creature_released_by_the_attack_return() {
    let mut g = scenario(P);
    let own = put(&mut g, P, "Monastery Swiftspear", Zone::Battlefield);
    let opposing = put(&mut g, P.other(), "Monastery Swiftspear", Zone::Battlefield);
    let sick = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let lockdown = put(&mut g, P, "Temporary Lockdown", Zone::Hand);
    cast(&mut g, lockdown, None);
    settle(&mut g);
    for id in [own, opposing, sick] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    let serpent = put(&mut g, P, "Floodtide Serpent", Zone::Battlefield);
    let attacker = put(&mut g, P, "Benalish Faithbonder", Zone::Battlefield);
    select_attackers(&mut g, &[serpent, attacker]);
    let before = g.snapshot();
    act(&mut g, Action::FinishAttackers);
    let enlist = |contributor| Action::ChooseEnlist {
        contributor: Some(contributor),
    };
    for id in [opposing, sick] {
        let invalid = g.object_ref(id);
        reject(&mut g, enlist(invalid));
    }
    let contributor = g.object_ref(own);
    for name in ["Authority of the Consuls", "Containment Priest"] {
        let mut blocked = g.clone();
        put(&mut blocked, P.other(), name, Zone::Battlefield);
        reject(&mut blocked, enlist(contributor));
    }
    assert!(
        g.legal_actions().contains(&enlist(contributor)),
        "returning Lockdown can supply the untapped hasty contributor before enlist is paid"
    );
    branch(&mut g, enlist(contributor));
    reject(&mut g, Action::PayEnlist { contributor });
    let mut cancel = g.clone();
    branch(&mut cancel, Action::AbortAttackPayment);
    assert_eq!(cancel.snapshot(), before);
    let object = g.object_ref(lockdown);
    branch(&mut g, Action::ChooseAttackReturn { object });
    assert_eq!(g.object_view(lockdown).zone, Zone::Hand);
    assert_ne!(g.object_ref(own), contributor);
    for id in [own, opposing, sick] {
        assert!(g.on_battlefield(id));
        assert_eq!(g.object_view(id).tapped, id == own);
    }
    assert_eq!(g.state.attackers.len(), 2);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(
        g.state.stack[0].source.unwrap().object,
        g.object_ref(attacker)
    );
    settle(&mut g);
    assert_eq!(stats(&g, attacker), (2, 3));
}

#[test]
fn linked_enlist_needs_the_right_release_and_can_pay_between_returns() {
    let mut base = scenario(P);
    let [(first, own), (second, other)] = [(); 2].map(|()| {
        let creature = put(&mut base, P, "Monastery Swiftspear", Zone::Battlefield);
        let prison = put(&mut base, P, "Temporary Lockdown", Zone::Hand);
        cast(&mut base, prison, None);
        settle(&mut base);
        assert_eq!(base.object_view(creature).zone, Zone::Exile);
        (base.object_ref(prison), base.object_ref(creature))
    });
    let serpent = put(&mut base, P, "Floodtide Serpent", Zone::Battlefield);
    let [a, b] = [(); 2].map(|()| put(&mut base, P, "Benalish Faithbonder", Zone::Battlefield));
    let enlist = |contributor| Action::ChooseEnlist {
        contributor: Some(contributor),
    };
    let mut one = base.clone();
    select_attackers(&mut one, &[serpent, a, b]);
    act(&mut one, Action::FinishAttackers);
    assert!(one.legal_actions().contains(&enlist(other)));
    branch(&mut one, enlist(own));
    reject(&mut one, enlist(own));
    reject(&mut one, enlist(other));
    act(&mut one, Action::ChooseEnlist { contributor: None });
    reject(&mut one, Action::ChooseAttackReturn { object: second });
    branch(&mut one, Action::ChooseAttackReturn { object: first });
    settle(&mut one);
    assert_eq!(stats(&one, a), (2, 3));
    assert_eq!(stats(&one, b), (1, 3));

    let mut two = base;
    let extra = put(&mut two, P, "Floodtide Serpent", Zone::Battlefield);
    select_attackers(&mut two, &[serpent, extra, a, b]);
    let before = two.snapshot();
    act(&mut two, Action::FinishAttackers);
    branch(&mut two, enlist(own));
    branch(&mut two, enlist(other));
    branch(&mut two, Action::ChooseAttackReturn { object: first });
    for contributor in [own, other] {
        reject(&mut two, Action::PayEnlist { contributor });
    }
    let contributor = two.object_ref(own.card);
    assert_ne!(contributor, own);
    branch(&mut two, Action::PayEnlist { contributor });
    assert!(two.object_view(own.card).tapped);
    assert_eq!(two.object_view(other.card).zone, Zone::Exile);
    let mut cancel = two.clone();
    branch(&mut cancel, Action::AbortAttackPayment);
    assert_eq!(cancel.snapshot(), before);
    branch(&mut two, Action::ChooseAttackReturn { object: second });
    assert!(two.object_view(other.card).tapped);
    choose(&mut two, |action| {
        matches!(action, Action::PutTrigger { .. })
    });
    assert_eq!(two.state.stack.len(), 2);
    settle(&mut two);
    for attacker in [a, b] {
        assert_eq!(stats(&two, attacker), (2, 3));
    }
}

#[test]
fn a_linked_enlist_must_keep_its_haste_source_until_the_tap() {
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let prison = put(&mut g, P, "Temporary Lockdown", Zone::Hand);
    cast(&mut g, prison, None);
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Exile);
    let ascendancy = put(&mut g, P, "Temur Ascendancy", Zone::Battlefield);
    let [first, second] = [(); 2].map(|()| put(&mut g, P, "Floodtide Serpent", Zone::Battlefield));
    let attacker = put(&mut g, P, "Benalish Faithbonder", Zone::Battlefield);
    select_attackers(&mut g, &[first, second, attacker]);
    act(&mut g, Action::FinishAttackers);
    let contributor = Some(g.object_ref(bear));
    branch(&mut g, Action::ChooseEnlist { contributor });
    let remove_haste = Action::ChooseAttackReturn {
        object: g.object_ref(ascendancy),
    };

    // Check the proposed departure while the creature is still in exile.
    reject(&mut g, remove_haste.clone());
    let object = g.object_ref(prison);
    branch(&mut g, Action::ChooseAttackReturn { object });
    assert!(g.on_battlefield(bear));
    assert!(g.keywords(bear).contains(Keywords::HASTE));
    assert!(!g.object_view(bear).tapped);
    // The returned creature is still reserved until enlist has been paid.
    reject(&mut g, remove_haste.clone());
    let contributor = g.object_ref(bear);
    branch(&mut g, Action::PayEnlist { contributor });
    assert!(g.object_view(bear).tapped);
    branch(&mut g, remove_haste);
    assert!(!g.keywords(bear).contains(Keywords::HASTE));
    assert_eq!(g.state.attackers.len(), 3);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(stats(&g, attacker), (3, 3));
}

#[test]
fn a_released_copy_can_enlist_only_with_a_hasty_model() {
    for (copier, original, hasty) in [
        ("Clever Impersonator", "Bear Cub", "Monastery Swiftspear"),
        ("Mirrormade", "Ornithopter", "Gingerbrute"),
    ] {
        let mut g = scenario(P);
        let first = put(&mut g, P, original, Zone::Battlefield);
        let copy = put(&mut g, P, copier, Zone::Hand);
        cast(&mut g, copy, None);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        let object = Some(g.object_ref(first));
        act(&mut g, Action::ChooseEntryCopy { object });
        settle(&mut g);
        assert_eq!(g.object_view(copy).name, original);
        let prison = put(&mut g, P, "Temporary Lockdown", Zone::Hand);
        cast(&mut g, prison, None);
        settle(&mut g);
        for card in [first, copy] {
            assert_eq!(g.object_view(card).zone, Zone::Exile);
        }
        let serpent = put(&mut g, P, "Floodtide Serpent", Zone::Battlefield);
        let attacker = put(&mut g, P, "Benalish Faithbonder", Zone::Battlefield);
        let enlist = Action::ChooseEnlist {
            contributor: Some(g.object_ref(copy)),
        };
        let mut no_model = g.clone();
        select_attackers(&mut no_model, &[serpent, attacker]);
        act(&mut no_model, Action::FinishAttackers);
        reject(&mut no_model, enlist.clone());

        let model = put(&mut g, P.other(), hasty, Zone::Battlefield);
        let mut tapped = g.clone();
        put(
            &mut tapped,
            P.other(),
            "Authority of the Consuls",
            Zone::Battlefield,
        );
        select_attackers(&mut tapped, &[serpent, attacker]);
        act(&mut tapped, Action::FinishAttackers);
        reject(&mut tapped, enlist.clone());

        select_attackers(&mut g, &[serpent, attacker]);
        act(&mut g, Action::FinishAttackers);
        branch(&mut g, enlist);
        let object = g.object_ref(prison);
        branch(&mut g, Action::ChooseAttackReturn { object });
        assert!(g.state.attackers.is_empty());
        let object = Some(g.object_ref(model));
        branch(&mut g, Action::ChooseEntryCopy { object });
        let entrant = g.object_view(copy);
        assert_eq!(entrant.name, hasty);
        assert_eq!(entrant.controller, P);
        assert!(entrant.tapped);
        assert!(!g.object_view(model).tapped);
        assert!(!g.object_view(first).tapped);
        assert_eq!(g.state.attackers.len(), 2);
        assert_eq!(g.state.stack.len(), 1);
        settle(&mut g);
        assert_eq!(stats(&g, attacker), (2, 3));
    }
}

fn lockdown(g: &mut Game) -> ObjectRef {
    let prison = put(g, P, "Temporary Lockdown", Zone::Hand);
    cast(g, prison, None);
    settle(g);
    g.object_ref(prison)
}

// Impersonator has mana value two while copying Bear Cub, so Lockdown
// exiles both. It can choose a new model only after the prison leaves.
fn locked_copy(g: &mut Game) -> (ObjectRef, ObjectRef) {
    let bear = put(g, P, "Bear Cub", Zone::Battlefield);
    let copy = put(g, P, "Clever Impersonator", Zone::Hand);
    cast(g, copy, None);
    act(g, Action::Pass);
    act(g, Action::Pass);
    let object = Some(g.object_ref(bear));
    act(g, Action::ChooseEntryCopy { object });
    settle(g);
    assert_eq!(g.object_view(copy).name, "Bear Cub");
    let first = lockdown(g);
    assert_eq!(g.object_view(copy).zone, Zone::Exile);
    (first, g.object_ref(copy))
}

fn separate_copy_releases(
    g: &mut Game,
    provider: &str,
) -> (ObjectRef, ObjectRef, ObjectRef, CardId) {
    let (first, copy) = locked_copy(g);
    let body = put(g, P, provider, Zone::Battlefield);
    let second = lockdown(g);
    assert_eq!(g.object_view(body).zone, Zone::Exile);
    (first, second, copy, body)
}

#[test]
fn a_released_copy_cannot_use_different_models_for_enlist_and_a_second_return() {
    let mut g = scenario(P);
    let (prison, copy) = locked_copy(&mut g);
    let leyline = put(
        &mut g,
        P.other(),
        "Leyline of Anticipation",
        Zone::Battlefield,
    );
    let goblin = put(&mut g, P.other(), "Raging Goblin", Zone::Battlefield);
    let [a, b] = [(); 2].map(|()| put(&mut g, P, "Floodtide Serpent", Zone::Battlefield));
    let attacker = put(&mut g, P, "Benalish Faithbonder", Zone::Battlefield);
    let enlist = Action::ChooseEnlist {
        contributor: Some(copy),
    };

    // Either payment is possible on its own.
    let mut one = g.clone();
    select_attackers(&mut one, &[a, attacker]);
    act(&mut one, Action::FinishAttackers);
    branch(&mut one, enlist.clone());
    branch(&mut one, Action::ChooseAttackReturn { object: prison });
    let object = Some(one.object_ref(goblin));
    branch(&mut one, Action::ChooseEntryCopy { object });
    assert!(one.object_view(copy.card).tapped);

    select_attackers(&mut g, &[a, b, attacker]);
    act(&mut g, Action::FinishAttackers);
    let mut two = g.clone();
    act(&mut two, Action::ChooseEnlist { contributor: None });
    branch(&mut two, Action::ChooseAttackReturn { object: prison });
    let object = Some(two.object_ref(leyline));
    branch(&mut two, Action::ChooseEntryCopy { object });
    let object = two.object_ref(copy.card);
    branch(&mut two, Action::ChooseAttackReturn { object });
    assert_eq!(two.state.attackers.len(), 3);

    // One Impersonator cannot be a Goblin and a Leyline at once.
    assert!(!g.legal_actions().contains(&enlist));
    reject(&mut g, enlist);
}

#[test]
fn one_released_enchantment_creature_can_enlist_then_pay_the_second_return() {
    let mut g = scenario(P);
    let (prison, copy) = locked_copy(&mut g);
    // The first hasty model is insufficient. The Courser can do both.
    let goblin = put(&mut g, P.other(), "Raging Goblin", Zone::Battlefield);
    let courser = put(&mut g, P.other(), "Nyxborn Courser", Zone::Battlefield);
    let samut = put(&mut g, P, "Samut, Voice of Dissent", Zone::Battlefield);
    put(&mut g, P.other(), "Archangel of Tithes", Zone::Battlefield);
    let [a, b] = [(); 2].map(|()| put(&mut g, P, "Floodtide Serpent", Zone::Battlefield));
    let attacker = put(&mut g, P, "Benalish Faithbonder", Zone::Battlefield);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 3];
    select_attackers(&mut g, &[a, b, attacker]);
    let before = g.snapshot();
    act(&mut g, Action::FinishAttackers);
    let enlist = Action::ChooseEnlist {
        contributor: Some(copy),
    };
    let mut sick = g.clone();
    sick.move_object(samut, Zone::Hand);
    reject(&mut sick, enlist.clone());
    branch(&mut g, enlist);
    reject(&mut g, Action::ChooseAttackReturn { object: prison });
    branch(
        &mut g,
        Action::PayAttackCost {
            payment: [0, 0, 0, 0, 0, 3],
        },
    );
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    branch(&mut g, Action::ChooseAttackReturn { object: prison });
    // One return is still due. Choosing the Goblin leaves no enchantment,
    // so resuming payment immediately restores the declaration checkpoint.
    let mut wrong = g.clone();
    let object = Some(wrong.object_ref(goblin));
    branch(&mut wrong, Action::ChooseEntryCopy { object });
    assert_eq!(wrong.snapshot(), before);
    reject(&mut wrong, Action::AbortAttackPayment);

    let object = Some(g.object_ref(courser));
    branch(&mut g, Action::ChooseEntryCopy { object });
    let contributor = g.object_ref(copy.card);
    assert_ne!(contributor, copy);
    assert_eq!(g.object_view(copy.card).controller, P);
    assert_eq!(g.object_view(copy.card).name, "Nyxborn Courser");
    let payment = Action::ChooseAttackReturn {
        object: contributor,
    };
    reject(&mut g, payment.clone());
    branch(&mut g, Action::PayEnlist { contributor });
    assert!(g.object_view(copy.card).tapped);
    // The Courser can still pay the final return. Explicitly aborting here
    // must also undo the enlist tap, its trigger and the three mana spent.
    let mut cancel = g.clone();
    branch(&mut cancel, Action::AbortAttackPayment);
    assert_eq!(cancel.snapshot(), before);
    branch(&mut g, payment);
    assert_eq!(g.object_view(copy.card).zone, Zone::Hand);
    assert_eq!(g.object_view(copy.card).name, "Clever Impersonator");
    assert!(!g.object_view(courser).tapped);
    assert_eq!(g.state.attackers.len(), 3);
    settle(&mut g);
    assert_eq!(stats(&g, attacker), (3, 3));
}

#[test]
fn a_return_cannot_remove_haste_if_the_copy_must_enlist_and_pay_another_return() {
    let mut g = scenario(P);
    let (prison, copy) = locked_copy(&mut g);
    put(&mut g, P.other(), "Raging Goblin", Zone::Battlefield);
    let courser = put(&mut g, P.other(), "Nyxborn Courser", Zone::Battlefield);
    let haste = put(&mut g, P, "Temur Ascendancy", Zone::Battlefield);
    let [a, b, c] = [(); 3].map(|()| put(&mut g, P, "Floodtide Serpent", Zone::Battlefield));
    let attacker = put(&mut g, P, "Benalish Faithbonder", Zone::Battlefield);
    select_attackers(&mut g, &[a, b, c, attacker]);
    act(&mut g, Action::FinishAttackers);
    branch(
        &mut g,
        Action::ChooseEnlist {
            contributor: Some(copy),
        },
    );
    let lose_haste = Action::ChooseAttackReturn {
        object: g.object_ref(haste),
    };
    reject(&mut g, lose_haste.clone());
    branch(&mut g, Action::ChooseAttackReturn { object: prison });
    let object = Some(g.object_ref(courser));
    branch(&mut g, Action::ChooseEntryCopy { object });
    let contributor = g.object_ref(copy.card);
    reject(&mut g, lose_haste.clone());
    branch(&mut g, Action::PayEnlist { contributor });
    branch(&mut g, lose_haste);
    branch(
        &mut g,
        Action::ChooseAttackReturn {
            object: contributor,
        },
    );
    assert_eq!(g.state.attackers.len(), 4);
    settle(&mut g);
    assert_eq!(stats(&g, attacker), (3, 3));
}

#[test]
fn a_released_copy_can_wait_for_a_haste_grant_from_another_release() {
    let mut g = scenario(P);
    let (first, second, copy, gallia) =
        separate_copy_releases(&mut g, "Gallia of the Endless Dance");
    let model = put(&mut g, P.other(), "Satyr Wayfinder", Zone::Battlefield);
    let [a, b] = [(); 2].map(|()| put(&mut g, P, "Floodtide Serpent", Zone::Battlefield));
    let attacker = put(&mut g, P, "Benalish Faithbonder", Zone::Battlefield);
    let enlist = Action::ChooseEnlist {
        contributor: Some(copy),
    };
    let mut short = g.clone();
    select_attackers(&mut short, &[a, attacker]);
    act(&mut short, Action::FinishAttackers);
    reject(&mut short, enlist.clone());

    select_attackers(&mut g, &[a, b, attacker]);
    let before = g.snapshot();
    act(&mut g, Action::FinishAttackers);
    assert!(g.legal_actions().contains(&enlist));
    branch(&mut g, enlist);
    for copy_first in [true, false] {
        let mut trial = g.clone();
        if !copy_first {
            branch(&mut trial, Action::ChooseAttackReturn { object: second });
        }
        branch(&mut trial, Action::ChooseAttackReturn { object: first });
        let object = Some(trial.object_ref(model));
        branch(&mut trial, Action::ChooseEntryCopy { object });
        assert_eq!(trial.object_view(copy.card).name, "Satyr Wayfinder");
        assert_ne!(trial.object_ref(copy.card), copy);
        if copy_first {
            let contributor = trial.object_ref(copy.card);
            reject(&mut trial, Action::PayEnlist { contributor });
            let mut cancel = trial.clone();
            branch(&mut cancel, Action::AbortAttackPayment);
            assert_eq!(cancel.snapshot(), before);
            branch(&mut trial, Action::ChooseAttackReturn { object: second });
        }
        assert!(trial.object_view(copy.card).tapped);
        assert!(!trial.object_view(model).tapped);
        assert!(!trial.object_view(gallia).tapped);
        assert_eq!(stats(&trial, copy.card), (2, 2));
        assert_eq!(trial.state.attackers.len(), 3);
    }
}

#[test]
fn an_exiled_hasty_model_must_return_before_the_enlisted_copy() {
    let mut g = scenario(P);
    let (first, second, copy, goblin) = separate_copy_releases(&mut g, "Raging Goblin");
    let stale = g.object_ref(goblin);
    let [a, b] = [(); 2].map(|()| put(&mut g, P, "Floodtide Serpent", Zone::Battlefield));
    let attacker = put(&mut g, P, "Benalish Faithbonder", Zone::Battlefield);
    select_attackers(&mut g, &[a, b, attacker]);
    let before = g.snapshot();
    act(&mut g, Action::FinishAttackers);
    let enlist = Action::ChooseEnlist {
        contributor: Some(copy),
    };
    let mut barred = g.clone();
    put(
        &mut barred,
        P.other(),
        "Authority of the Consuls",
        Zone::Battlefield,
    );
    reject(&mut barred, enlist.clone());
    assert!(g.legal_actions().contains(&enlist));
    branch(&mut g, enlist);
    reject(&mut g, Action::ChooseAttackReturn { object: first });
    branch(&mut g, Action::ChooseAttackReturn { object: second });
    branch(&mut g, Action::ChooseAttackReturn { object: first });
    reject(
        &mut g,
        Action::ChooseEntryCopy {
            object: Some(stale),
        },
    );
    let mut wrong = g.clone();
    let object = Some(wrong.object_ref(attacker));
    branch(&mut wrong, Action::ChooseEntryCopy { object });
    branch(&mut wrong, Action::AbortAttackPayment);
    assert_eq!(wrong.snapshot(), before);
    let object = Some(g.object_ref(goblin));
    branch(&mut g, Action::ChooseEntryCopy { object });
    assert!(g.object_view(copy.card).tapped);
    assert_eq!(g.object_view(copy.card).name, "Raging Goblin");
    assert!(!g.object_view(goblin).tapped);
    assert_eq!(g.state.attackers.len(), 3);
    settle(&mut g);
    assert_eq!(stats(&g, attacker), (2, 3));
}
