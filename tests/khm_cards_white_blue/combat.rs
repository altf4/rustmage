use crate::{support::*, until};
use rustmage_core::{cards::*, engine::*};

#[test]
fn each_printed_white_boast_requires_declaration_pays_one_white_and_one_more_and_resolves_once() {
    for name in [
        "Axgard Braggart",
        "Battershield Warrior",
        "Goldmaw Champion",
        "Usher of the Fallen",
    ] {
        let p = Player::P0;
        let mut g = scenario(p);
        let fighter = put(&mut g, p, name, Zone::Battlefield);
        let ally = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let boast = Action::AnnounceActivate {
            card: fighter,
            ability: 0,
            counter_payment: Counters::default(),
        };
        reject(&mut g, boast.clone());
        until(&mut g, |g| g.state.pending == Pending::Attackers);
        act(&mut g, Action::Attack { card: fighter });
        act(&mut g, Action::FinishAttackers);
        until(&mut g, |g| {
            g.actor() == Some(p) && g.state.pending == Pending::Priority
        });
        assert!(g.object_view(fighter).tapped);
        g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
        reject(&mut g, boast.clone());
        g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 1];
        act(&mut g, boast.clone());
        if name == "Goldmaw Champion" {
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(enemy),
                },
            );
        }
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        match name {
            "Axgard Braggart" => {
                assert!(!g.object_view(fighter).tapped);
                assert_eq!(g.object_view(fighter).counters.plus_one, 1);
            }
            "Battershield Warrior" => {
                assert_eq!(
                    (g.object_view(ally).power, g.object_view(ally).toughness),
                    (3, 3)
                );
                assert_eq!(g.object_view(enemy).power, 3);
                assert_eq!(g.object_view(fighter).power, 3);
            }
            "Goldmaw Champion" => assert!(g.object_view(enemy).tapped),
            _ => {
                let human = g
                    .observe(p)
                    .objects
                    .into_iter()
                    .find(|o| o.zone == Zone::Battlefield && o.is_token() && o.controller == p)
                    .unwrap();
                assert!(human.has_subtype("Human") && human.has_subtype("Warrior"));
                assert_eq!((human.colors, human.power, human.toughness), (1, 1, 1));
            }
        }
        g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 1];
        reject(&mut g, boast);
    }
}

#[test]
fn shieldmate_dies_for_its_last_controller_and_a_bounce_never_makes_the_warrior() {
    let p = Player::P1;
    let mut g = scenario(p);
    let shield = put(&mut g, p, "Beskir Shieldmate", Zone::Battlefield);
    let original = g.object_ref(shield);
    g.record_control(original, p.other(), None);
    let remove = put(&mut g, p, "Murder", Zone::Hand);
    let bounce = put(&mut g, p, "Depart the Realm", Zone::Hand);
    let mut alt = g.clone();
    cast(&mut alt, bounce, Some(Target::Card(shield)));
    settle(&mut alt);
    assert!(alt.observe(p).objects.iter().all(|o| !o.is_token()));
    cast(&mut g, remove, Some(Target::Card(shield)));
    settle(&mut g);
    let t = g
        .observe(p)
        .objects
        .into_iter()
        .find(|o| o.is_token())
        .unwrap();
    assert_eq!(
        (t.controller, t.colors, t.power, t.toughness),
        (p.other(), 1, 1, 1)
    );
    assert!(t.has_subtype("Human") && t.has_subtype("Warrior"));
}

#[test]
fn the_second_committed_spell_drives_each_payoff_and_revitalize_gains_three_then_draws() {
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Clarion Spirit", Zone::Battlefield);
    put(&mut g, p, "Doomskar Oracle", Zone::Battlefield);
    let berserker = put(&mut g, p, "Bloodsky Berserker", Zone::Battlefield);
    let refresh = put(&mut g, p, "Revitalize", Zone::Hand);
    cast(&mut g, refresh, None);
    settle(&mut g);
    assert_eq!(
        (
            g.state.players[p.index()].life,
            g.state.players[p.index()].cards_drawn_this_turn
        ),
        (23, 1)
    );
    for _ in 0..2 {
        let zap = put(&mut g, p, "Shock", Zone::Hand);
        cast(&mut g, zap, Some(Target::Player(p.other())));
        until(&mut g, |g| {
            g.state.pending == Pending::Priority
                && g.state.stack.is_empty()
                && g.state.resolving.is_none()
        });
        assert_eq!(g.state.players[p.index()].life, 25);
        assert_eq!(g.object_view(berserker).counters.plus_one, 2);
        assert!(g.object_view(berserker).keywords.contains(Keywords::MENACE));
        let spirits: Vec<_> = g
            .observe(p)
            .objects
            .into_iter()
            .filter(|o| o.is_token())
            .collect();
        assert_eq!(spirits.len(), 1);
        assert!(spirits[0].has_subtype("Spirit") && spirits[0].keywords.contains(Keywords::FLYING));
        assert_eq!(
            (
                spirits[0].controller,
                spirits[0].power,
                spirits[0].toughness
            ),
            (p, 1, 1)
        );
    }
    until(&mut g, |g| {
        g.state.active == p.other() && g.state.step == Step::Main1
    });
    assert_eq!(g.object_view(berserker).power, 3);
    assert!(!g.object_view(berserker).keywords.contains(Keywords::MENACE));
}

#[test]
fn codespell_cleric_uses_its_own_cast_ordinal_despite_a_third_spell_in_response() {
    let p = Player::P0;
    let mut g = scenario(p);
    let recipient = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let cleric = put(&mut g, p, "Codespell Cleric", Zone::Hand);
    let mut first = g.clone();
    cast(&mut first, cleric, None);
    settle(&mut first);
    assert_eq!(first.object_view(recipient).counters.plus_one, 0);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, Some(Target::Player(p.other())));
    settle(&mut g);
    cast(&mut g, cleric, None);
    let third = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, third, Some(Target::Player(p.other())));
    let target = Action::ChooseTarget {
        target: Target::Card(recipient),
    };
    until(&mut g, |g| g.legal_actions().contains(&target));
    act(&mut g, target);
    settle(&mut g);
    assert_eq!(g.object_view(recipient).counters.plus_one, 1);
    assert!(g.object_view(cleric).keywords.contains(Keywords::VIGILANCE));
}

#[test]
fn raptor_and_story_seeker_deal_combat_damage_and_wings_untaps_with_a_temporary_bonus() {
    let p = Player::P1;
    let mut g = scenario(p);
    let raptor = put(&mut g, p, "Battlefield Raptor", Zone::Battlefield);
    let seeker = put(&mut g, p, "Story Seeker", Zone::Battlefield);
    assert!(
        g.object_view(raptor)
            .keywords
            .contains(Keywords::FLYING.union(Keywords::FIRST_STRIKE))
    );
    until(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::Attack { card: raptor });
    act(&mut g, Action::Attack { card: seeker });
    act(&mut g, Action::FinishAttackers);
    until(&mut g, |g| {
        g.state.step == Step::Main2 && g.actor() == Some(p)
    });
    assert_eq!(
        (
            g.state.players[p.index()].life,
            g.state.players[p.other().index()].life
        ),
        (22, 17)
    );
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 0];
    let wings = put(&mut g, p, "Wings of the Cosmos", Zone::Hand);
    cast(&mut g, wings, Some(Target::Card(seeker)));
    settle(&mut g);
    let view = g.object_view(seeker);
    assert_eq!((view.power, view.toughness, view.tapped), (3, 5, false));
    assert!(
        view.keywords
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
    until(&mut g, |g| {
        g.state.active == p.other() && g.state.step == Step::Main1
    });
    assert_eq!(
        (g.object_view(seeker).power, g.object_view(seeker).toughness),
        (2, 2)
    );
    assert!(!g.object_view(seeker).keywords.contains(Keywords::FLYING));
}
