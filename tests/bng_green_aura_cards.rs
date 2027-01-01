//! Bestow casting paths, layered grants and Auras with independent entry triggers.
use crate::{bng_green_inspired_cards::*, forks::*, support::*};
use rustmage::PaidCastOrigin;
use rustmage_core::{cards::*, engine::*};

fn bestow(g: &mut Game, card: CardId, host: CardId, cost: ManaCost) {
    let action = Action::AnnouncePrintedManaAlternative {
        object: g.object_ref(card),
        face: CastFace::Bestow,
        cost,
        origin: PaidCastOrigin::Ordinary,
        flash_surcharge: false,
    };
    let mut short = g.clone();
    short.state.players[0].mana = cost.colored;
    short.state.players[0].mana[5] = cost.generic - 1;
    reject(&mut short, action.clone());
    branch(g, action);
    reject(g, target(card));
    aim(g, Target::Card(host));
    pay(g);
    assert!(g.object_view(card).has_subtype("Aura"));
    assert!(!g.object_view(card).is_creature());
}

const CHROMANTICORE_KEYWORDS: Keywords = Keywords::FLYING
    .union(Keywords::FIRST_STRIKE)
    .union(Keywords::VIGILANCE)
    .union(Keywords::TRAMPLE)
    .union(Keywords::LIFELINK);

#[test]
fn chromanticore_keeps_flying_when_bestowed_from_the_library() {
    use ChoiceColor::*;
    let mut g = scenario(P);
    let host = put(&mut g, P, "Errant and Giada", Zone::Battlefield);
    let card = put(&mut g, P, "Chromanticore", Zone::Library);
    let cost = ManaCost::with_symbols(2, &[White, Blue, Black, Red, Green]);
    g.state.players[0].mana = cost.colored;
    g.state.players[0].mana[5] = cost.generic;
    assert!(g.observe(Q).known_library_top[0].is_none());
    bestow(&mut g, card, host, cost);
    assert_eq!(g.state.stack[0].cast.unwrap().origin, Zone::Library);
    assert_eq!(g.keywords(card), CHROMANTICORE_KEYWORDS);
    settle(&mut g);
    assert_eq!(g.object_view(card).attached_to, Some(g.object_ref(host)));
    assert_eq!(stats(&g, host), (6, 7));
    assert!(g.keywords(host).contains(CHROMANTICORE_KEYWORDS));
}

#[test]
fn three_bestow_costs_preserve_physical_identity_and_fall_back_on_a_stale_bearer() {
    use ChoiceColor::*;
    for (name, cost, pt, keywords) in [
        (
            "Chromanticore",
            ManaCost::with_symbols(2, &[White, Blue, Black, Red, Green]),
            (4, 4),
            CHROMANTICORE_KEYWORDS,
        ),
        (
            "Noble Quarry",
            ManaCost::with_symbols(5, &[Green]),
            (1, 1),
            Keywords::NONE,
        ),
        (
            "Nyxborn Wolf",
            ManaCost::with_symbols(4, &[Green]),
            (3, 1),
            Keywords::NONE,
        ),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let host = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let mut normal = g.clone();
        cast(&mut normal, card, None);
        settle(&mut normal);

        g.state.players[0].mana = cost.colored;
        g.state.players[0].mana[5] = cost.generic;
        bestow(&mut g, card, host, cost);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        let mut stale = g.clone();
        stale.move_object(host, Zone::Exile);
        stale.move_object(host, Zone::Battlefield);
        settle(&mut stale);
        assert_eq!(stats(&stale, host), (2, 2));

        settle(&mut g);
        assert_eq!(g.object_view(card).attached_to, Some(g.object_ref(host)));
        assert_eq!(stats(&g, host), (pt.0 + 2, pt.1 + 2));
        assert_eq!(g.keywords(host), keywords);
        let same = g.object_ref(card);
        g.move_object(host, Zone::Exile);
        g.state_based_actions();
        assert_eq!(g.object_ref(card), same);
        for branch in [&normal, &stale, &g] {
            assert!(branch.object_view(card).is_creature());
            assert!(!branch.object_view(card).has_subtype("Aura"));
            assert_eq!(stats(branch, card), pt);
            assert_eq!(branch.keywords(card), keywords);
            assert_eq!(branch.object_view(card).attached_to, None);
        }
    }
}

#[test]
fn quarry_requires_every_able_blocker_for_itself_or_its_bearer() {
    for attached in [false, true] {
        let mut g = scenario(P);
        let attacker = if attached {
            let host = put(&mut g, P, "Bear Cub", Zone::Battlefield);
            let aura = put(&mut g, P, "Noble Quarry", Zone::Hand);
            bestow(
                &mut g,
                aura,
                host,
                ManaCost::with_symbols(5, &[ChoiceColor::Green]),
            );
            settle(&mut g);
            assert_eq!(stats(&g, host), (3, 3));
            host
        } else {
            put(&mut g, P, "Noble Quarry", Zone::Battlefield)
        };
        let other = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let unable = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        g.state.objects[unable as usize].tapped = true;
        let blockers: Vec<_> = (0..65)
            .map(|_| put(&mut g, Q, "Bear Cub", Zone::Battlefield))
            .collect();
        g.state.step = Step::Attackers;
        g.state.pending = Pending::Attackers;
        for card in [attacker, other] {
            act(&mut g, Action::Attack { card });
        }
        act(&mut g, Action::FinishAttackers);
        passes(&mut g);
        for &blocker in &blockers[..64] {
            act(&mut g, Action::Block { blocker, attacker });
        }
        reject(&mut g, Action::FinishBlockers);
        let mut wrong = g.clone();
        let blocker = blockers[64];
        let divert = Action::Block {
            blocker,
            attacker: other,
        };
        if wrong.legal_actions().contains(&divert) {
            act(&mut wrong, divert);
            reject(&mut wrong, Action::FinishBlockers);
        } else {
            reject(&mut wrong, divert);
        }
        branch(&mut g, Action::Block { blocker, attacker });
        branch(&mut g, Action::FinishBlockers);
        assert_eq!(g.state.blocks.len(), 65);
    }
}

#[test]
fn starbreaker_can_spare_a_bestowed_wolf_and_loses_it_when_the_bearer_leaves() {
    let mut g = scenario(P);
    let host = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let wolf = put(&mut g, P, "Nyxborn Wolf", Zone::Hand);
    bestow(
        &mut g,
        wolf,
        host,
        ManaCost::with_symbols(4, &[ChoiceColor::Green]),
    );
    settle(&mut g);
    let star = put(&mut g, P, "Setessan Starbreaker", Zone::Hand);
    cast(&mut g, star, None);
    passes(&mut g);
    reject(&mut g, target(host));
    aim(&mut g, Target::Card(wolf));
    let mut detached = g.clone();
    detached.move_object(host, Zone::Exile);
    detached.state_based_actions();
    settle(&mut detached);
    assert_eq!(stats(&detached, wolf), (3, 1));
    assert_eq!(detached.object_view(wolf).zone, Zone::Battlefield);
    passes(&mut g);
    for accept in [true, false] {
        let mut choice = g.clone();
        branch(&mut choice, Action::ChooseOptional { accept });
        assert_eq!(
            choice.object_view(wolf).zone,
            if accept {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(stats(&choice, host), if accept { (2, 2) } else { (5, 3) });
    }
}

#[test]
fn endurance_protects_its_own_team_and_suppresses_later_opposing_grants() {
    let mut g = scenario(P);
    let bears: Vec<_> = (0..40)
        .map(|_| put(&mut g, P, "Bear Cub", Zone::Battlefield))
        .collect();
    let archer = put(&mut g, Q, "Bassara Tower Archer", Zone::Battlefield);
    let boar = play(&mut g, P, "Archetype of Endurance", None);
    let mut team = bears;
    team.push(boar);
    for &id in &team {
        assert!(g.keywords(id).contains(Keywords::HEXPROOF));
    }
    assert!(!g.keywords(archer).contains(Keywords::HEXPROOF));
    assert!(g.keywords(archer).contains(Keywords::REACH));
    let growth = put(&mut g, Q, "Giant Growth", Zone::Hand);
    act(&mut g, Action::Pass);
    let mut protected = g.clone();
    act(&mut protected, Action::AnnounceCast { card: growth });
    reject(&mut protected, target(boar));
    reject(&mut protected, target(team[39]));
    aim(&mut protected, Target::Card(archer));

    let rival = put(&mut g, Q, "Archetype of Endurance", Zone::Battlefield);
    for &id in &team {
        assert!(!g.keywords(id).contains(Keywords::HEXPROOF));
    }
    assert!(!g.keywords(rival).contains(Keywords::HEXPROOF));
    cast(&mut g, growth, Some(Target::Card(boar)));
    g.move_object(rival, Zone::Exile);
    settle(&mut g);
    assert_eq!(stats(&g, boar), (6, 5));
    assert!(g.keywords(boar).contains(Keywords::HEXPROOF));
    g.move_object(boar, Zone::Exile);
    assert!(g.keywords(archer).contains(Keywords::HEXPROOF));
    assert!(!g.keywords(team[39]).contains(Keywords::HEXPROOF));
}

#[test]
fn wolves_count_the_aura_controllers_pack_including_changelings() {
    let mut g = scenario(P);
    let host = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let changeling = put(&mut g, P, "Universal Automaton", Zone::Battlefield);
    for _ in 0..40 {
        put(&mut g, Q, "Nyxborn Wolf", Zone::Battlefield);
    }
    let aura = put(&mut g, P, "Raised by Wolves", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(host)));
    passes(&mut g);
    assert_eq!(stats(&g, host), (3, 3));
    let mut gone = g.clone();
    gone.move_object(aura, Zone::Exile);
    settle(&mut gone);
    assert_eq!(tokens(&gone).len(), 2);
    assert_eq!(stats(&gone, host), (2, 2));
    settle(&mut g);
    let pack = tokens(&g);
    assert_eq!(pack.len(), 2);
    for &id in &pack {
        let view = g.object_view(id);
        assert_eq!(
            (view.colors, view.controller, view.kinds),
            (colors::GREEN, P, CREATURE_KIND)
        );
        assert!(view.has_subtype("Wolf"));
        assert_eq!(stats(&g, id), (2, 2));
    }
    assert_eq!(stats(&g, host), (5, 5));
    g.move_object(changeling, Zone::Graveyard);
    assert_eq!(stats(&g, host), (4, 4));
    g.state.objects[pack[0] as usize].controller = Q;
    assert_eq!(stats(&g, host), (3, 3));
    g.state.objects[aura as usize].controller = Q;
    assert_eq!(stats(&g, host), (43, 43));
}

#[test]
fn enlightenment_tracks_its_last_bearer_and_only_bounces_for_friendly_entries() {
    let mut g = scenario(P);
    let host = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let aura = put(&mut g, P, "Ephara's Enlightenment", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(host)));
    passes(&mut g);
    assert!(g.keywords(host).contains(Keywords::FLYING));
    assert_eq!(stats(&g, host), (2, 2));
    let mut gone = g.clone();
    gone.move_object(aura, Zone::Exile);
    settle(&mut gone);
    assert!(!gone.keywords(host).contains(Keywords::FLYING));
    assert_eq!(stats(&gone, host), (3, 3));
    settle(&mut g);
    assert_eq!(stats(&g, host), (3, 3));
    act(&mut g, Action::Pass);
    play(&mut g, Q, "Fleetfeather Cockatrice", None);
    let creature = put(&mut g, P, "Bear Cub", Zone::Hand);
    cast(&mut g, creature, None);
    passes(&mut g);
    let mut stale = g.clone();
    stale.move_object(aura, Zone::Exile);
    passes(&mut stale);
    if stale
        .legal_actions()
        .contains(&Action::ChooseOptional { accept: true })
    {
        branch(&mut stale, Action::ChooseOptional { accept: true });
    }
    assert_eq!(stale.object_view(aura).zone, Zone::Exile);
    passes(&mut g);
    for accept in [true, false] {
        let mut choice = g.clone();
        branch(&mut choice, Action::ChooseOptional { accept });
        assert_eq!(
            choice.object_view(aura).zone,
            if accept {
                Zone::Hand
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(choice.keywords(host).contains(Keywords::FLYING), !accept);
        assert_eq!(stats(&choice, host), (3, 3));
    }
}
