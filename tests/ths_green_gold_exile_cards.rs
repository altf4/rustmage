//! Exact linked objects and who may use them after a resolution.
use crate::{
    flows::advance,
    forks::{aim, branch},
    passes,
    support::*,
    ths_green_gold_cards::*,
};
use Zone::{Battlefield, Exile, Graveyard, Hand, Library};
use rustmage_core::{cards::*, engine::*};

fn walker(g: &mut Game, name: &str) -> CardId {
    let source = put(g, P, name, Hand);
    cast(g, source, None);
    settle(g);
    assert_eq!(g.counter_count(source, CounterKind::Loyalty), 3);
    source
}

fn next_main(g: &mut Game) {
    end(g);
    end(g);
    advance(g, |g| g.state.active == P && g.state.step == Step::Main1);
}

#[test]
fn ashen_rider_exiles_on_death_even_while_its_first_trigger_waits() {
    let mut g = scenario(Q);
    let rider = put(&mut g, Q, "Ashen Rider", Hand);
    let land = put(&mut g, P, "Forest", Battlefield);
    let own = put(&mut g, Q, "Mind Stone", Battlefield);
    let kill = put(&mut g, Q, "Murder", Hand);
    cast(&mut g, rider, None);
    passes(&mut g);
    assert!(g.keywords(rider).contains(Keywords::FLYING));
    assert_eq!(stats(&g, rider), (5, 5));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    branch(&mut g, target(land));
    cast(&mut g, kill, Some(Target::Card(rider)));
    passes(&mut g);
    assert_eq!(g.object_view(rider).zone, Graveyard);
    branch(&mut g, target(own));
    passes(&mut g);
    assert_eq!(g.object_view(own).zone, Exile);
    assert_eq!(g.object_view(land).zone, Battlefield);
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Exile);
}

#[test]
fn ashiok_connects_both_exile_abilities_and_deploys_an_exact_mana_value() {
    let mut g = scenario(P);
    let source = walker(&mut g, "Ashiok, Nightmare Weaver");
    let [top, wrong, land] =
        ["Bear Cub", "Hill Giant", "Forest"].map(|name| put(&mut g, Q, name, Library));
    let own = put(&mut g, P, "Grizzly Bears", Graveyard);
    let separate = put(&mut g, Q, "Grizzly Bears", Exile);
    act(&mut g, ability(source, 0));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    aim(&mut g, Target::Player(Q));
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    assert_eq!(g.counter_count(source, CounterKind::Loyalty), 5);
    settle(&mut g);
    for id in [top, wrong, land] {
        assert_eq!(g.object_view(id).zone, Exile);
    }
    reject(&mut g, ability(source, 1));
    next_main(&mut g);
    g.add_counter(source, CounterKind::Loyalty, 7);
    let hand = put(&mut g, Q, "Grizzly Bears", Hand);
    let dead = put(&mut g, Q, "Grizzly Bears", Graveyard);
    let gear = put(&mut g, Q, "Mind Stone", Graveyard);
    activate(&mut g, source, 2, &[]);
    settle(&mut g);
    assert_eq!(g.counter_count(source, CounterKind::Loyalty), 2);
    for id in [dead, hand, gear] {
        assert_eq!(g.object_view(id).zone, Exile);
    }
    assert_eq!(g.object_view(own).zone, Graveyard);
    next_main(&mut g);
    act(&mut g, ability(source, 1));
    reject(&mut g, Action::ChooseSourceCounterAmount { amount: 3 });
    branch(&mut g, Action::ChooseSourceCounterAmount { amount: 2 });
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    assert_eq!(g.object_view(source).zone, Graveyard);
    passes(&mut g);
    let select = |id| Action::ChooseLinkedExile {
        object: g.object_ref(id),
    };
    for id in [wrong, land, gear, separate] {
        reject(&mut g.clone(), select(id));
    }
    for id in [top, dead, hand] {
        let mut child = g.clone();
        branch(&mut child, select(id));
        settle(&mut child);
        let row = child.object_view(id);
        assert_eq!((row.zone, row.owner, row.controller), (Battlefield, Q, P));
        assert!(row.has_subtype("Bear") && row.has_subtype("Nightmare"));
        end(&mut child);
        assert_eq!(child.state.active, Q);
        assert!(child.has_subtype(id, "Nightmare") && child.has_subtype(id, "Bear"));
        child.move_object(id, Hand);
        child.move_object(id, Battlefield);
        assert!(!child.has_subtype(id, "Nightmare"));
    }
}

#[test]
fn psychic_intrusion_can_choose_through_a_graveyard_lock_and_is_bound_to_the_exiled_object() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Psychic Intrusion", Hand);
    let in_hand = put(&mut g, Q, "Shock", Hand);
    let land = put(&mut g, Q, "Forest", Hand);
    let dead = put(&mut g, Q, "Shock", Graveyard);
    let own = put(&mut g, P, "Shock", Graveyard);
    put(&mut g, Q, "Underworld Cerberus", Battlefield);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    aim(&mut g, Target::Player(Q));
    pay(&mut g);
    assert!(!g.observe(P).known_hand.contains(&g.object_ref(in_hand)));
    passes(&mut g);
    assert!(g.observe(P).known_hand.contains(&g.object_ref(in_hand)));
    let pick = |id| Action::ChooseHandCard {
        object: Some(g.object_ref(id)),
    };
    for id in [land, own] {
        reject(&mut g.clone(), pick(id));
    }
    for id in [in_hand, dead] {
        let mut c = g.clone();
        reject(&mut c, Action::ChooseHandCard { object: None });
        branch(&mut c, pick(id));
        settle(&mut c);
        assert_eq!(c.object_view(id).zone, Exile);
        end(&mut c);
        act(&mut c, Action::Pass);
        c.state.players[P.index()].mana = [0, 0, 0, 0, 1, 0];
        let mut stale = c.clone();
        stale.move_object(id, Hand);
        stale.move_object(id, Exile);
        reject(&mut stale, Action::AnnounceExile { card: id });
        branch(&mut c, Action::AnnounceExile { card: id });
        aim(&mut c, Target::Player(Q));
        pay(&mut c);
        settle(&mut c);
        assert_eq!(c.state.players[Q.index()].life, 18);
        assert_eq!(c.object_view(id).zone, Graveyard);
        assert_eq!(c.state.players[P.index()].mana, [0; 6]);
    }
}

#[test]
fn triad_taps_for_each_mode_and_distinguishes_owner_from_controller() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Triad of Fates", Battlefield);
    let body = put(&mut g, Q, "Bear Cub", Battlefield);
    let other = put(&mut g, Q, "Hill Giant", Battlefield);
    g.change_controller(g.object_ref(body), P);
    let before = g.object_ref(body);
    for index in [1, 2] {
        reject(&mut g, ability(source, index));
    }
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 1];
    act(&mut g, ability(source, 0));
    reject(&mut g, target(source));
    aim(&mut g, Target::Card(body));
    pay(&mut g);
    settle(&mut g);
    assert!(g.object_view(source).tapped);
    assert_eq!(g.counter_count(body, CounterKind::Fate), 1);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    g.state.objects[source as usize].tapped = false;
    for (index, mana) in [(1, [1, 0, 0, 0, 0, 0]), (2, [0, 0, 1, 0, 0, 0])] {
        let mut c = g.clone();
        c.state.players[P.index()].mana = mana;
        act(&mut c, ability(source, index));
        reject(&mut c, target(other));
        branch(&mut c, target(body));
        pay(&mut c);
        assert!(c.object_view(source).tapped);
        assert_eq!(c.state.players[P.index()].mana, [0; 6]);
        let mut expired = c.clone();
        expired.set_counters(body, Counters::default());
        settle(&mut expired);
        assert_eq!(expired.object_ref(body), before);
        assert_eq!(expired.hand_count(P), 0);
        settle(&mut c);
        assert_ne!(c.object_ref(body), before);
        assert_eq!(c.counter_count(body, CounterKind::Fate), 0);
        assert_eq!(c.hand_count(Q), 0);
        if index == 1 {
            assert_eq!(c.object_view(body).zone, Battlefield);
            assert_eq!(c.object_view(body).controller, Q);
            assert_eq!(c.hand_count(P), 0);
        } else {
            assert_eq!(c.object_view(body).zone, Exile);
            assert_eq!(c.hand_count(P), 2);
        }
    }
}

#[test]
fn xenagos_counts_at_resolution_splits_mana_or_creates_a_hasty_satyr() {
    let mut g = scenario(P);
    let source = walker(&mut g, "Xenagos, the Reveler");
    let mut token = g.clone();
    activate(&mut token, source, 1, &[]);
    settle(&mut token);
    assert_eq!(token.counter_count(source, CounterKind::Loyalty), 3);
    let satyrs = token
        .observe(P)
        .objects
        .into_iter()
        .filter(|r| r.zone == Battlefield && r.is_token() && r.has_subtype("Satyr"))
        .collect::<Vec<_>>();
    assert_eq!(satyrs.len(), 1);
    let satyr = &satyrs[0];
    assert_eq!((satyr.power, satyr.toughness, satyr.controller), (2, 2, P));
    assert!(satyr.keywords.contains(Keywords::HASTE));
    assert_eq!(satyr.colors, colors::RED | colors::GREEN);
    attackers(&mut token, &[satyr.id]);
    let mut zero = g.clone();
    zero.state.players[P.index()].mana = [0; 6];
    activate(&mut zero, source, 0, &[]);
    settle(&mut zero);
    assert_eq!(zero.state.players[P.index()].mana, [0; 6]);
    g.state.players[P.index()].mana = [0; 6];
    put(&mut g, Q, "Hill Giant", Battlefield);
    for _ in 0..2 {
        put(&mut g, P, "Bear Cub", Battlefield);
    }
    activate(&mut g, source, 0, &[]);
    assert_eq!(g.counter_count(source, CounterKind::Loyalty), 4);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    put(&mut g, P, "Hill Giant", Battlefield);
    passes(&mut g);
    reject(
        &mut g,
        Action::ChooseMana {
            production: [0, 0, 3, 0, 0, 0],
        },
    );
    reject(
        &mut g,
        Action::ChooseMana {
            production: [0, 0, 0, 2, 0, 0],
        },
    );
    let output = [0, 0, 0, 1, 2, 0];
    branch(&mut g, Action::ChooseMana { production: output });
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].mana, output);
}

#[test]
fn xenagos_ultimate_offers_exactly_the_eligible_subset_of_seven() {
    let mut g = scenario(P);
    let source = walker(&mut g, "Xenagos, the Reveler");
    let unrelated = put(&mut g, P, "Grizzly Bears", Exile);
    let untouched = put(&mut g, P, "Bear Cub", Library);
    let [a, b, land, spell, artifact, third, other] = [
        "Soul Warden",
        "Bear Cub",
        "Forest",
        "Shock",
        "Mind Stone",
        "Hill Giant",
        "Island",
    ]
    .map(|name| put(&mut g, P, name, Library));
    reject(&mut g, ability(source, 2));
    g.add_counter(source, CounterKind::Loyalty, 3);
    activate(&mut g, source, 2, &[]);
    assert_eq!(g.object_view(source).zone, Graveyard);
    passes(&mut g);
    for id in [a, b, land, spell, artifact, third, other] {
        assert_eq!(g.object_view(id).zone, Exile);
    }
    assert_eq!(g.object_view(untouched).zone, Library);
    let mut none = g.clone();
    branch(&mut none, Action::FinishEffectChoice);
    settle(&mut none);
    assert_eq!(none.object_view(land).zone, Exile);
    for id in [artifact, spell, unrelated] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseEffectObject { object });
    }
    for id in [b, land, a] {
        let object = g.object_ref(id);
        branch(&mut g, Action::ChooseEffectObject { object });
        assert_eq!(g.object_view(id).zone, Exile);
    }
    branch(&mut g, Action::FinishEffectChoice);
    settle(&mut g);
    for id in [a, b, land] {
        assert_eq!(g.object_view(id).zone, Battlefield);
    }
    for id in [third, other, artifact, spell, unrelated] {
        assert_eq!(g.object_view(id).zone, Exile);
    }
    assert_eq!(g.state.players[P.index()].life, 21);
    let extra = put(&mut g, P, "Swamp", Hand);
    branch(&mut g, Action::PlayLand { card: extra });
    assert_eq!(g.object_view(extra).zone, Battlefield);
}

#[test]
fn pyxis_hides_both_tops_from_everyone_but_reveals_nonpermanents_when_sacrificed() {
    let mut g = scenario(P);
    let vault = put(&mut g, P, "Pyxis of Pandemonium", Battlefield);
    let land = put(&mut g, P, "Island", Library);
    let bear = put(&mut g, Q, "Bear Cub", Library);
    activate(&mut g, vault, 0, &[]);
    settle(&mut g);
    assert!(g.object_view(vault).tapped);
    for id in [land, bear] {
        assert_eq!(g.object_view(id).zone, Exile);
        for viewer in [P, Q] {
            assert!(!g.can_view_hideaway(viewer, g.object_ref(id)));
        }
    }
    let spell = put(&mut g, P, "Shock", Library);
    let other = put(&mut g, Q, "Divination", Library);
    g.state.objects[vault as usize].tapped = false;
    activate(&mut g, vault, 0, &[]);
    settle(&mut g);
    for viewer in [P, Q] {
        assert_eq!(g.observe(viewer).face_down_exile_links.len(), 4);
    }
    g.state.objects[vault as usize].tapped = false;
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 6];
    reject(&mut g, ability(vault, 1));
    g.state.players[P.index()].mana[5] = 7;
    activate(&mut g, vault, 1, &[]);
    assert_eq!(g.object_view(vault).zone, Graveyard);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    settle(&mut g);
    for (id, owner) in [(land, P), (bear, Q)] {
        assert_eq!(g.object_view(id).zone, Battlefield);
        assert_eq!(g.object_view(id).controller, owner);
    }
    for id in [spell, other] {
        assert_eq!(g.object_view(id).zone, Exile);
        assert!(!g.exiled_face_down(g.object_ref(id)));
    }
}
