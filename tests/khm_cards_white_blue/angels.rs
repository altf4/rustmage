use crate::{support::*, until};
use rustmage_core::{cards::*, engine::*};
fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}
fn object(g: &Game, card: CardId) -> Action {
    Action::ChooseEffectObject {
        object: g.object_ref(card),
    }
}
fn reach(g: &mut Game, action: &Action) {
    until(g, |g| g.legal_actions().contains(action));
}
fn two(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
#[test]
fn divine_gambit_gives_the_exiled_permanents_controller_the_private_hand_decision() {
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Divine Gambit", Zone::Hand);
    let ours = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let theirs = put(&mut g, q, "Goldvein Pick", Zone::Battlefield);
    let hand = put(&mut g, q, "Hill Giant", Zone::Hand);
    let invalid = put(&mut g, q, "Murder", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(ours));
    act(&mut g, target(theirs));
    pay(&mut g);
    two(&mut g);
    assert_eq!(g.object_view(theirs).zone, Zone::Exile);
    assert_eq!(g.actor(), Some(q));
    assert!(g.observe(p).effect_choice.is_none());
    let bad = g.object_ref(invalid);
    reject(&mut g, Action::PutHandPermanent { object: bad });
    let mut kept = g.clone();
    act(&mut kept, Action::DeclineHandEntry);
    settle(&mut kept);
    assert_eq!(kept.object_view(hand).zone, Zone::Hand);
    let exact = g.object_ref(hand);
    act(&mut g, Action::PutHandPermanent { object: exact });
    settle(&mut g);
    assert_eq!(g.object_view(hand).zone, Zone::Battlefield);
}
#[test]
fn protector_excludes_angels_and_releases_all_its_chosen_creatures_together() {
    let p = Player::P1;
    let mut g = scenario(p);
    let a = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let b = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let angel = put(&mut g, p, "Mistwalker", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let protector = put(&mut g, p, "Glorious Protector", Zone::Hand);
    cast(&mut g, protector, None);
    reach(&mut g, &Action::FinishEffectChoice);
    assert!(
        g.object_view(protector)
            .keywords
            .contains(Keywords::FLASH.union(Keywords::FLYING))
    );
    for id in [angel, other, protector] {
        let pick = object(&g, id);
        reject(&mut g, pick);
    }
    for id in [a, b] {
        let pick = object(&g, id);
        act(&mut g, pick);
    }
    act(&mut g, Action::FinishEffectChoice);
    settle(&mut g);
    assert!(
        [a, b]
            .into_iter()
            .all(|id| g.object_view(id).zone == Zone::Exile)
    );
    let bounce = put(&mut g, p, "Unsummon", Zone::Hand);
    cast(&mut g, bounce, Some(Target::Card(protector)));
    settle(&mut g);
    assert!(
        [a, b]
            .into_iter()
            .all(|id| g.object_view(id).zone == Zone::Battlefield)
    );
}
#[test]
fn a_skald_exiles_one_creature_for_an_artifact_or_enchantment_and_a_shepherd_returns_a_small_permanent()
 {
    let p = Player::P0;
    let mut g = scenario(p);
    let target_card = put(&mut g, p, "Goldvein Pick", Zone::Graveyard);
    let creature = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let skald = put(&mut g, p, "Master Skald", Zone::Hand);
    cast(&mut g, skald, None);
    two(&mut g);
    reject(&mut g, target(creature));
    act(&mut g, target(target_card));
    for _ in 0..20 {
        if g.object_view(target_card).zone == Zone::Hand {
            break;
        }
        choose(&mut g, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::ChooseResolutionCost { .. }
                    | Action::PayResolutionMana { .. }
            ) || matches!(a,Action::ChooseEffectObject{object}|Action::SelectResolutionExile{object}|Action::ChooseAdditionalCost{object} if object.card==creature)
        });
    }
    assert_eq!(g.object_view(creature).zone, Zone::Exile);
    assert_eq!(g.object_view(target_card).zone, Zone::Hand);
    let land = put(&mut g, p, "Forest", Zone::Graveyard);
    let spell = put(&mut g, p, "Opt", Zone::Graveyard);
    let expensive = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let shep = put(&mut g, p, "Shepherd of the Cosmos", Zone::Hand);
    cast(&mut g, shep, None);
    two(&mut g);
    for bad in [spell, expensive] {
        reject(&mut g, target(bad));
    }
    act(&mut g, target(land));
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Battlefield);
    assert!(g.object_view(shep).keywords.contains(Keywords::FLYING));
}
#[test]
fn marshal_excludes_itself_and_shares_the_exiles_type_while_righteous_valkyrie_recounts_life() {
    let p = Player::P1;
    let mut g = scenario(p);
    let donor = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let ally = put(&mut g, p, "Mistwalker", Zone::Battlefield);
    let army = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let marshal = put(&mut g, p, "Resplendent Marshal", Zone::Hand);
    cast(&mut g, marshal, None);
    let choice = object(&g, donor);
    reach(&mut g, &choice);
    act(&mut g, choice);
    settle(&mut g);
    assert_eq!(
        (
            g.object_view(marshal).counters.plus_one,
            g.object_view(ally).counters.plus_one,
            g.object_view(army).counters.plus_one
        ),
        (0, 1, 0)
    );
    let second = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let kill = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, kill, Some(Target::Card(marshal)));
    let choice = object(&g, second);
    reach(&mut g, &choice);
    let selfpick = object(&g, marshal);
    reject(&mut g, selfpick);
    act(&mut g, choice);
    settle(&mut g);
    assert_eq!(
        (
            g.object_view(ally).counters.plus_one,
            g.object_view(army).counters.plus_one
        ),
        (2, 1)
    );
    let mut g = scenario(p);
    let observer = put(&mut g, p, "Righteous Valkyrie", Zone::Battlefield);
    g.state.players[p.index()].life = 23;
    let wrong = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    cast(&mut g, wrong, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 23);
    let entrant = put(&mut g, p, "Mistwalker", Zone::Hand);
    cast(&mut g, entrant, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 27);
    assert_eq!((stats(&g, entrant), stats(&g, observer)), ((3, 6), (4, 6)));
}
#[test]
fn sigrid_resolves_during_combat_and_stalwart_has_two_distinct_prices() {
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(q);
    let attacker = put(&mut g, q, "Hill Giant", Zone::Battlefield);
    let bench = put(&mut g, q, "Grizzly Bears", Zone::Battlefield);
    let sigrid = put(&mut g, p, "Sigrid, God-Favored", Zone::Hand);
    until(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    until(&mut g, |g| {
        g.actor() == Some(p) && g.state.pending == Pending::Priority
    });
    g.state.players[p.index()].mana = [8; 6];
    cast(&mut g, sigrid, None);
    two(&mut g);
    reject(&mut g, target(bench));
    act(&mut g, target(attacker));
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    settle(&mut g);
    assert!(
        g.object_view(sigrid)
            .keywords
            .contains(Keywords::FIRST_STRIKE.union(Keywords::FLASH))
    );
    assert_eq!(g.object_view(attacker).zone, Zone::Exile);
    let kill = put(&mut g, q, "Murder", Zone::Hand);
    g.state.players[q.index()].mana = [0, 0, 2, 0, 0, 1];
    if g.actor() != Some(q) {
        act(&mut g, Action::Pass);
    }
    cast(&mut g, kill, Some(Target::Card(sigrid)));
    settle(&mut g);
    assert_eq!(g.object_view(attacker).zone, Zone::Battlefield);
    let mut g = scenario(p);
    let angel = put(&mut g, p, "Stalwart Valkyrie", Zone::Hand);
    let card = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let mut normal = g.clone();
    normal.state.players[p.index()].mana = [1, 0, 0, 0, 0, 3];
    cast(&mut normal, angel, None);
    settle(&mut normal);
    assert_eq!(normal.object_view(card).zone, Zone::Graveyard);
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 1];
    reject(&mut g, Action::AnnounceCast { card: angel });
    choose(
        &mut g,
        |a| matches!(a,Action::AnnouncePrintedManaAndGraveyardExile{object,..} if object.card==angel),
    );
    let cost = g.object_ref(card);
    for _ in 0..12 {
        if g.state.pending == Pending::Priority && g.object_view(angel).zone == Zone::Stack {
            break;
        }
        choose(&mut g, |a| {
            matches!(
                a,
                Action::BeginOrderedCosts | Action::ChooseCastCost { .. } | Action::PayCosts { .. }
            ) || matches!(a,Action::ChooseAdditionalCost{object} if *object==cost)
        });
    }
    assert_eq!(g.object_view(card).zone, Zone::Exile);
    settle(&mut g);
    assert_eq!(stats(&g, angel), (3, 2));
    assert!(g.object_view(angel).keywords.contains(Keywords::FLYING));
}
#[test]
fn epiphany_creates_two_flying_blue_birds_and_inserts_an_extra_turn_after_this_one() {
    let p = Player::P1;
    let mut g = scenario(p);
    let epiphany = put(&mut g, p, "Alrund's Epiphany", Zone::Hand);
    cast(&mut g, epiphany, None);
    settle(&mut g);
    assert_eq!(g.object_view(epiphany).zone, Zone::Exile);
    let observation = g.observe(p);
    let birds: Vec<_> = observation
        .objects
        .iter()
        .filter(|o| o.zone == Zone::Battlefield && o.is_token() && o.has_subtype("Bird"))
        .collect();
    assert_eq!(birds.len(), 2);
    assert!(
        birds
            .iter()
            .all(|o| (o.power, o.toughness, o.colors) == (1, 1, 2)
                && o.keywords.contains(Keywords::FLYING))
    );
    let turn = g.state.turn;
    until(&mut g, |g| {
        g.state.turn > turn && g.state.step == Step::Main1 && g.state.pending == Pending::Priority
    });
    assert_eq!(g.state.active, p);
}
