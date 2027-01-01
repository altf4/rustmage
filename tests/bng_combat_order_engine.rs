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
