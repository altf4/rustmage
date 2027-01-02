//! Word substitutions affect a permanent's own rules before type and ability changes.
use crate::{
    forks::{aim, branch},
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

fn rules() -> fixture_rules::Guard {
    const WORDS: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::PERMANENT)),
            &[Instruction::ChangeTargetTextUntilCleanup],
        ),
        ..CardRules::EMPTY
    };
    const TYPE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::PERMANENT)),
            &[Instruction::SetFixedBasicLandTypeUntilCleanup(
                BasicLandType::Forest,
            )],
        ),
        ..CardRules::EMPTY
    };
    fixture_rules::activate(&[
        (Card::from_name("Shock").unwrap(), &WORDS),
        (Card::from_name("Lightning Strike").unwrap(), &TYPE),
    ])
}

fn change(g: &mut Game, id: CardId) {
    let spell = put(g, P, "Shock", Zone::Hand);
    act(g, Action::AnnounceCast { card: spell });
    aim(g, Target::Card(id));
    pay(g);
    passes(g);
    assert_eq!(
        g.state.pending,
        Pending::ResolutionTextChange {
            player: P,
            recipient: g.object_ref(id)
        }
    );
}

#[test]
fn all_forty_public_word_pairs_are_available_even_without_a_matching_word() {
    let _rules = rules();
    let mut g = scenario(P);
    let bear = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    change(&mut g, bear);
    assert!(g.observe(Q).actions.is_empty());
    let menu: Vec<_> = g
        .legal_actions()
        .into_iter()
        .filter(|a| !matches!(a, Action::Concede))
        .collect();
    assert_eq!(menu.len(), 40);
    let mut expected = Vec::new();
    for from in ChoiceColor::ALL {
        for to in ChoiceColor::ALL {
            let action = Action::ReplaceColorWord { from, to };
            if from == to {
                reject(&mut g, action);
            } else {
                expected.push(action);
            }
        }
    }
    for from in BasicLandType::ALL {
        for to in BasicLandType::ALL {
            let action = Action::ReplaceLandWord { from, to };
            if from == to {
                reject(&mut g, action);
            } else {
                expected.push(action);
            }
        }
    }
    assert_eq!(menu, expected);
    for action in menu {
        let json = serde_json::to_string(&action).unwrap();
        assert_eq!(serde_json::from_str::<Action>(&json).unwrap(), action);
        let mut child = g.clone();
        branch(&mut child, action);
        assert_eq!(stats(&child, bear), (2, 2));
        assert_eq!(child.object_view(bear).colors, colors::GREEN);
        assert!(child.state.stack.is_empty());
    }
}

#[test]
fn the_same_name_and_new_intrinsic_mana_reach_both_funding_and_manual_taps() {
    use BasicLandType::*;
    let _rules = rules();
    let mut g = scenario(P);
    let land = put(&mut g, P, "Plains", Zone::Battlefield);
    let reference = g.object_ref(land);
    change(&mut g, land);
    branch(
        &mut g,
        Action::ReplaceLandWord {
            from: Plains,
            to: Island,
        },
    );
    assert_eq!(g.object_view(land).name, "Plains");
    assert_eq!(g.object_ref(land), reference);
    assert!(g.has_subtype(land, "Island"));
    assert!(!g.has_subtype(land, "Plains"));
    let white = put(&mut g, P, "Savannah Lions", Zone::Hand);
    let blue = put(&mut g, P, "Opt", Zone::Hand);
    g.state.players[0].mana = [0; 6];
    reject(&mut g, Action::AnnounceCast { card: white });
    let mut sibling = g.clone();
    branch(&mut g, Action::AnnounceCast { card: blue });
    branch(&mut g, Action::TapMana { card: land });
    assert_eq!(g.state.players[0].mana, [0, 1, 0, 0, 0, 0]);
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    let ordinary = put(&mut sibling, P, "Plains", Zone::Battlefield);
    let spell = put(&mut sibling, P, "Merfolk Trickster", Zone::Hand);
    assert!(sibling.has_subtype(ordinary, "Plains"));
    reject(&mut sibling, Action::AnnounceCast { card: spell });
    branch(&mut sibling, Action::TapMana { card: ordinary });
    branch(&mut sibling, Action::TapMana { card: land });
    assert_eq!(sibling.state.players[0].mana, [1, 1, 0, 0, 0, 0]);
}

#[test]
fn substitutions_compose_before_type_setters_and_reset_on_departure_or_cleanup() {
    use BasicLandType::*;
    let _rules = rules();
    let mut g = scenario(P);
    let land = put(&mut g, P, "Highland Forest", Zone::Battlefield);
    change(&mut g, land);
    branch(
        &mut g,
        Action::ReplaceLandWord {
            from: Forest,
            to: Mountain,
        },
    );
    assert!(g.has_subtype(land, "Mountain"));
    assert!(!g.has_subtype(land, "Forest"));
    assert!(g.printed_abilities_available(land));
    change(&mut g, land);
    branch(
        &mut g,
        Action::ReplaceLandWord {
            from: Mountain,
            to: Plains,
        },
    );
    assert!(g.has_subtype(land, "Plains"));
    assert!(!g.has_subtype(land, "Mountain"));
    let mut blink = g.clone();
    blink.move_object(land, Zone::Exile);
    blink.move_object(land, Zone::Battlefield);
    assert!(blink.object_view(land).text_changes.is_empty());
    assert!(blink.has_subtype(land, "Mountain"));
    let spell = put(&mut g, P, "Lightning Strike", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(land)));
    settle(&mut g);
    assert!(g.has_subtype(land, "Forest"));
    assert!(!g.has_subtype(land, "Plains"));
    assert!(!g.printed_abilities_available(land));
    g.state.step = Step::Cleanup;
    g.finish_cleanup();
    assert!(g.object_view(land).text_changes.is_empty());
    assert!(g.has_subtype(land, "Mountain"));
    assert!(g.has_subtype(land, "Forest"));
}

#[test]
fn a_single_substitution_changes_all_three_land_words_but_not_another_creature() {
    use BasicLandType::*;
    let _rules = rules();
    let mut g = scenario(P);
    let leviathan = put(&mut g, P, "Stormtide Leviathan", Zone::Battlefield);
    let spy = put(&mut g, P, "Merfolk Spy", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut g, Q, "Plains", Zone::Battlefield);
    assert!(g.has_subtype(land, "Island"));
    change(&mut g, leviathan);
    branch(
        &mut g,
        Action::ReplaceLandWord {
            from: Island,
            to: Swamp,
        },
    );
    assert!(g.has_subtype(land, "Swamp"));
    assert!(!g.has_subtype(land, "Island"));
    crate::flows::advance(&mut g, |g| g.state.pending == Pending::Attackers);
    reject(&mut g, Action::Attack { card: spy });
    branch(&mut g, Action::Attack { card: leviathan });
    act(&mut g, Action::FinishAttackers);
    crate::flows::advance(&mut g, |g| g.state.pending == Pending::Blockers);
    reject(
        &mut g,
        Action::Block {
            attacker: leviathan,
            blocker,
        },
    );
}

#[test]
fn an_auras_grant_uses_the_providers_words_and_not_the_bearers() {
    use ChoiceColor::*;
    let _rules = rules();
    let mut g = scenario(P);
    let bearer = put(&mut g, P, "Nacatl Outlander", Zone::Battlefield);
    let aura = put(&mut g, P, "Shield of Duty and Reason", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(bearer)));
    settle(&mut g);
    change(&mut g, bearer);
    branch(
        &mut g,
        Action::ReplaceColorWord {
            from: Blue,
            to: Black,
        },
    );
    assert_eq!(
        g.keywords(bearer).protection_colors(),
        colors::GREEN | colors::BLUE | colors::BLACK
    );
    change(&mut g, aura);
    branch(
        &mut g,
        Action::ReplaceColorWord {
            from: Blue,
            to: Red,
        },
    );
    assert_eq!(
        g.keywords(bearer).protection_colors(),
        colors::GREEN | colors::RED | colors::BLACK
    );
    g.move_object(aura, Zone::Graveyard);
    assert_eq!(g.keywords(bearer).protection_colors(), colors::BLACK);
    g.state.step = Step::Cleanup;
    g.finish_cleanup();
    assert_eq!(g.keywords(bearer).protection_colors(), colors::BLUE);
}
