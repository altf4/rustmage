//! Played interactions for SOI cards that share earlier catalogue definitions.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn play(g: &mut Game, name: &str, target: Option<CardId>) -> CardId {
    let id = put(g, P, name, Zone::Hand);
    g.state.players[P.index()].mana = [8; 6];
    cast(g, id, target.map(Target::Card));
    settle(g);
    id
}

fn aim(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

fn activate(g: &mut Game, card: CardId) {
    act(
        g,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
}

#[test]
fn crow_mills_on_entry_and_death_enabling_the_two_flying_spirits() {
    let mut g = scenario(P);
    let top =
        ["Island", "Plains", "Swamp", "Mountain"].map(|name| put(&mut g, P, name, Zone::Library));
    let crow = play(&mut g, "Crow of Dark Tidings", None);
    assert!(g.keywords(crow).contains(Keywords::FLYING));
    for id in &top[2..] {
        assert_eq!(g.object_view(*id).zone, Zone::Graveyard);
    }
    assert_eq!(g.top_library_card(P), Some(top[1]));
    play(&mut g, "Throttle", Some(crow));
    assert_eq!(g.object_view(crow).zone, Zone::Graveyard);
    for id in &top[..2] {
        assert_eq!(g.object_view(*id).zone, Zone::Graveyard);
    }
    assert_eq!(g.state.players[P.index()].library.len(), 8);
    assert_eq!(g.state.players[Q.index()].library.len(), 8);

    let emissary = play(&mut g, "Emissary of the Sleepless", None);
    assert!(g.keywords(emissary).contains(Keywords::FLYING));
    let tokens: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 1);
    let spirit = tokens[0];
    assert!(g.has_subtype(spirit, "Spirit"));
    assert!(g.keywords(spirit).contains(Keywords::FLYING));
    assert_eq!(stats(&g, spirit), (1, 1));
    let geist = play(&mut g, "Apothecary Geist", None);
    assert!(g.keywords(geist).contains(Keywords::FLYING));
    assert_eq!(g.state.players[P.index()].life, 23);
}

#[test]
fn mad_prophet_can_tap_immediately_and_discards_before_the_draw() {
    let mut g = scenario(P);
    let prophet = play(&mut g, "Mad Prophet", None);
    assert!(g.keywords(prophet).contains(Keywords::HASTE));
    let discard = put(&mut g, P, "Wicker Witch", Zone::Hand);
    let top = put(&mut g, P, "Vampire Noble", Zone::Library);
    activate(&mut g, prophet);
    let object = g.object_ref(discard);
    act(&mut g, Action::ChooseAdditionalCost { object });
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    assert!(g.object_view(prophet).tapped);
    assert_eq!(g.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(g.top_library_card(P), Some(top));
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Hand);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn investigator_entries_and_confront_the_unknown_count_the_newest_clue() {
    let mut g = scenario(P);
    let clues = |g: &Game| {
        g.controlled_token_ids(P)
            .filter(|&id| g.has_subtype(id, "Clue"))
            .count()
    };
    let inspector = play(&mut g, "Thraben Inspector", None);
    assert_eq!(clues(&g), 1);
    play(&mut g, "Drownyard Explorers", None);
    assert_eq!(clues(&g), 2);
    play(&mut g, "Confront the Unknown", Some(inspector));
    assert_eq!(clues(&g), 3);
    assert_eq!(stats(&g, inspector), (4, 5));
    g.finish_cleanup();
    assert_eq!(stats(&g, inspector), (1, 2));
}

#[test]
fn prowess_and_pyre_hound_differ_on_artifacts_and_cleanup() {
    for (name, keyword, base, prowess) in [
        ("Niblis of Dusk", Keywords::FLYING, (2, 1), true),
        ("Sanguinary Mage", Keywords::NONE, (1, 3), true),
        ("Pyre Hound", Keywords::TRAMPLE, (2, 3), false),
    ] {
        let mut g = scenario(P);
        let unit = play(&mut g, name, None);
        assert_eq!(g.keywords(unit), keyword, "{name}");
        let enemy = put(&mut g, Q, "Kessig Dire Swine", Zone::Battlefield);
        let ally = play(&mut g, "Devilthorn Fox", None);
        assert_eq!(stats(&g, unit), base, "{name}");
        play(&mut g, "Magnifying Glass", None);
        let bonus = i128::from(prowess);
        assert_eq!(stats(&g, unit), (base.0 + bonus, base.1 + bonus), "{name}");
        play(&mut g, "Ethereal Guidance", None);
        assert_eq!(stats(&g, ally), (5, 2));
        assert_eq!(stats(&g, enemy), (6, 6));
        assert_eq!(
            stats(&g, unit),
            (base.0 + bonus + 3, base.1 + bonus + 2),
            "{name}"
        );
        play(&mut g, "Throttle", Some(enemy));
        assert_eq!(stats(&g, enemy), (2, 2));
        assert_eq!(
            stats(&g, unit),
            (base.0 + bonus + 4, base.1 + bonus + 3),
            "{name}"
        );
        g.finish_cleanup();
        assert_eq!(stats(&g, enemy), (6, 6));
        assert_eq!(stats(&g, ally), (3, 1));
        let lasting = if prowess { 0 } else { 2 };
        assert_eq!(
            g.counter_count(unit, CounterKind::PlusOne),
            lasting,
            "{name}"
        );
        assert_eq!(
            stats(&g, unit),
            (base.0 + i128::from(lasting), base.1 + i128::from(lasting)),
            "{name}"
        );
    }
}

#[test]
fn mentor_and_provisioner_require_another_matching_ally() {
    for (name, tribe, other, lasting) in [
        ("Stromkirk Mentor", "Vampire Noble", "Stoic Builder", true),
        (
            "Intrepid Provisioner",
            "Stoic Builder",
            "Vampire Noble",
            false,
        ),
    ] {
        let mut g = scenario(P);
        let ally = put(&mut g, P, tribe, Zone::Battlefield);
        let wrong = put(&mut g, P, other, Zone::Battlefield);
        let enemy = put(&mut g, Q, tribe, Zone::Battlefield);
        let unit = put(&mut g, P, name, Zone::Hand);
        cast(&mut g, unit, None);
        passes(&mut g);
        for invalid in [unit, wrong, enemy] {
            reject(&mut g, aim(invalid));
        }
        act(&mut g, aim(ally));
        settle(&mut g);
        assert_eq!(g.keywords(unit).contains(Keywords::TRAMPLE), !lasting);
        assert_eq!(
            g.counter_count(ally, CounterKind::PlusOne),
            u64::from(lasting)
        );
        assert_eq!(stats(&g, ally), if lasting { (4, 3) } else { (4, 5) });
        g.finish_cleanup();
        assert_eq!(stats(&g, ally), if lasting { (4, 3) } else { (2, 3) });
    }
}

#[test]
fn duelist_attacks_immediately_and_puncturing_light_checks_blocker_power() {
    let mut g = scenario(P);
    let excluded = put(&mut g, Q, "Seagraf Skaab", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Vampire Noble", Zone::Battlefield);
    let large = put(&mut g, P, "Stromkirk Mentor", Zone::Battlefield);
    let duelist = put(&mut g, P, "Voldaren Duelist", Zone::Hand);
    cast(&mut g, duelist, None);
    passes(&mut g);
    act(&mut g, aim(excluded));
    settle(&mut g);
    g.begin_step(Step::BeginCombat);
    g.prepare_triggers();
    passes(&mut g);
    for card in [duelist, large] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    passes(&mut g);
    reject(
        &mut g,
        Action::Block {
            blocker: excluded,
            attacker: duelist,
        },
    );
    act(
        &mut g,
        Action::Block {
            blocker,
            attacker: duelist,
        },
    );
    act(&mut g, Action::FinishBlockers);
    g.state.players[P.index()].mana = [1, 0, 0, 0, 0, 1];
    let card = put(&mut g, P, "Puncturing Light", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    reject(&mut g, aim(large));
    reject(&mut g, aim(excluded));
    act(&mut g, aim(blocker));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
    assert!(g.on_battlefield(large));
}

#[test]
fn vessel_of_nascency_can_take_a_planeswalker_or_decline_but_never_take_a_battle() {
    let mut g = scenario(P);
    let battle = put(
        &mut g,
        P,
        "Invasion of Gobakhan // Lightshield Array",
        Zone::Library,
    );
    let walker = put(&mut g, P, "Jace, Wielder of Mysteries", Zone::Library);
    let vessel = play(&mut g, "Vessel of Nascency", None);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 1, 1];
    activate(&mut g, vessel);
    pay(&mut g);
    assert_eq!(g.object_view(vessel).zone, Zone::Graveyard);
    passes(&mut g);
    for seat in [P, Q] {
        let selection = g.observe(seat).library_selection.unwrap();
        assert!(selection.public);
        assert_eq!(selection.remaining.len(), 4);
    }
    reject(&mut g, Action::SelectLibrary { card: battle });
    let mut decline = g.clone();
    act(&mut decline, Action::FinishLibrarySelection);
    settle(&mut decline);
    assert_eq!(decline.object_view(walker).zone, Zone::Graveyard);
    act(&mut g, Action::SelectLibrary { card: walker });
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(&mut g, Action::FinishLibrarySelection);
    }
    settle(&mut g);
    assert_eq!(g.object_view(walker).zone, Zone::Hand);
    for branch in [g, decline] {
        assert_eq!(branch.object_view(battle).zone, Zone::Graveyard);
        assert_eq!(branch.state.players[P.index()].library.len(), 6);
    }
}
