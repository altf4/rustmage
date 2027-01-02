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

pub(crate) fn rules() -> fixture_rules::Guard {
    const EMITTER: CardRules = CardRules {
        effect: Effect::Creature(2, 1),
        activated: &[
            ActivatedAbility::tap(&[Instruction::create_tokens(
                Card::from_catalogue_id(10915),
                1,
            )]),
            ActivatedAbility::tap(&[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Forest"),
                    ..CountFilter::controlled(LAND_KIND)
                })),
            )]),
            ActivatedAbility::tap(&[Instruction::NextRedOrGreenCreatureFreeThisTurn]),
        ],
        ..CardRules::EMPTY
    };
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
        (Card::from_name("Goblin Piker").unwrap(), &EMITTER),
        (Card::from_name("Shock").unwrap(), &WORDS),
        (Card::from_name("Lightning Strike").unwrap(), &TYPE),
    ])
}

pub(crate) fn change(g: &mut Game, id: CardId) {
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
fn devotion_uses_the_changed_word_and_still_produces_the_printed_mana_symbol() {
    let _rules = rules();
    let mut g = scenario(P);
    let druid = put(&mut g, P, "Karametra's Acolyte", Zone::Battlefield);
    for _ in 0..2 {
        put(&mut g, P, "Wind Drake", Zone::Battlefield);
    }
    change(&mut g, druid);
    branch(
        &mut g,
        Action::ReplaceColorWord {
            from: ChoiceColor::Green,
            to: ChoiceColor::Blue,
        },
    );
    let tap = |production| Action::ActivateMana {
        card: druid,
        ability: 0,
        counter_payment: Counters::default(),
        payment: [0; 6],
        production,
    };
    g.state.players[0].mana = [0; 6];
    reject(&mut g, tap([0, 0, 0, 0, 1, 0]));
    reject(&mut g, tap([0, 2, 0, 0, 0, 0]));
    branch(&mut g, tap([0, 0, 0, 0, 2, 0]));
    assert_eq!(g.state.players[0].mana, [0, 0, 0, 0, 2, 0]);
}

#[test]
fn a_departed_source_preserves_the_changed_word_and_counts_lands_at_resolution() {
    let _rules = rules();
    let mut g = scenario(P);
    let source = put(&mut g, P, "Goblin Piker", Zone::Battlefield);
    put(&mut g, P, "Island", Zone::Battlefield);
    change(&mut g, source);
    branch(
        &mut g,
        Action::ReplaceLandWord {
            from: BasicLandType::Forest,
            to: BasicLandType::Island,
        },
    );
    crate::flows::announce_activation(&mut g, source, 1);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    g.move_object(source, Zone::Graveyard);
    put(&mut g, P, "Island", Zone::Battlefield);
    put(&mut g, Q, "Island", Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 22);
}

#[test]
fn a_land_word_controls_manual_and_planned_bonus_mana_but_preserves_the_green_symbol() {
    let _rules = rules();
    let mut g = scenario(P);
    let nissa = put(&mut g, P, "Nissa, Who Shakes the World", Zone::Battlefield);
    g.add_counter(nissa, CounterKind::Loyalty, 5);
    change(&mut g, nissa);
    branch(
        &mut g,
        Action::ReplaceLandWord {
            from: BasicLandType::Forest,
            to: BasicLandType::Island,
        },
    );
    let island = put(&mut g, P, "Island", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Hand);
    g.state.players[0].mana = [0; 6];
    assert!(
        g.legal_actions()
            .contains(&Action::AnnounceCast { card: bear })
    );
    let mut manual = g.clone();
    branch(&mut manual, Action::TapMana { card: island });
    assert_eq!(manual.state.players[0].mana, [0, 1, 0, 0, 1, 0]);
    let forest = put(&mut manual, P, "Forest", Zone::Battlefield);
    branch(&mut manual, Action::TapMana { card: forest });
    assert_eq!(manual.state.players[0].mana, [0, 1, 0, 0, 2, 0]);
    branch(&mut g, Action::AnnounceCast { card: bear });
    branch(&mut g, Action::TapMana { card: island });
    pay(&mut g);
    settle(&mut g);
    assert!(g.on_battlefield(bear));
    assert_eq!(g.state.players[0].mana, [0; 6]);
}

#[test]
fn a_discard_cost_reads_both_words_on_the_activation_source_during_payment() {
    let _rules = rules();
    let mut g = scenario(P);
    let device = put(&mut g, P, "Chandra's Regulator", Zone::Battlefield);
    change(&mut g, device);
    branch(
        &mut g,
        Action::ReplaceColorWord {
            from: ChoiceColor::Red,
            to: ChoiceColor::Green,
        },
    );
    change(&mut g, device);
    branch(
        &mut g,
        Action::ReplaceLandWord {
            from: BasicLandType::Mountain,
            to: BasicLandType::Island,
        },
    );
    let red = put(&mut g, P, "Hill Giant", Zone::Hand);
    let mountain = put(&mut g, P, "Mountain", Zone::Hand);
    reject(&mut g, crate::activation(device, 0));
    let bear = put(&mut g, P, "Grizzly Bears", Zone::Hand);
    let island = put(&mut g, P, "Island", Zone::Hand);
    branch(&mut g, crate::activation(device, 0));
    for card in [red, mountain] {
        let object = g.object_ref(card);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    for card in [bear, island] {
        let mut choice = g.clone();
        let object = g.object_ref(card);
        branch(&mut choice, Action::ChooseAdditionalCost { object });
        crate::pay_if_pending(&mut choice);
        settle(&mut choice);
        assert_eq!(choice.object_view(card).zone, Zone::Graveyard);
    }
}

#[test]
fn spell_discounts_check_the_providers_current_color_word() {
    let _rules = rules();
    let mut g = scenario(P);
    let crystal = put(&mut g, P, "The Fire Crystal", Zone::Battlefield);
    let drake = put(&mut g, P, "Wind Drake", Zone::Hand);
    let giant = put(&mut g, P, "Hill Giant", Zone::Hand);
    let mut original = g.clone();
    original.state.players[0].mana = [0, 1, 0, 2, 0, 0];
    assert!(
        original
            .legal_actions()
            .contains(&Action::AnnounceCast { card: giant })
    );
    change(&mut g, crystal);
    branch(
        &mut g,
        Action::ReplaceColorWord {
            from: ChoiceColor::Red,
            to: ChoiceColor::Blue,
        },
    );
    g.state.players[0].mana = [0, 1, 0, 2, 0, 0];
    reject(&mut g, Action::AnnounceCast { card: giant });
    g.state.players[0].mana = [0, 1, 0, 1, 0, 0];
    branch(&mut g, Action::AnnounceCast { card: drake });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
}

#[test]
fn damage_replacement_uses_the_sources_actual_color_against_the_providers_new_word() {
    let _rules = rules();
    let mut g = scenario(P);
    let firemage = put(&mut g, P, "Jaya, Venerated Firemage", Zone::Battlefield);
    g.add_counter(firemage, CounterKind::Loyalty, 5);
    change(&mut g, firemage);
    branch(
        &mut g,
        Action::ReplaceColorWord {
            from: ChoiceColor::Red,
            to: ChoiceColor::Black,
        },
    );
    let spell = put(&mut g, P, "Lava Axe", Zone::Hand);
    cast(&mut g, spell, Some(Target::Player(Q)));
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 15);
    let target = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, P, "Sorin's Thirst", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(target)));
    settle(&mut g);
    assert_eq!(g.object_view(target).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].life, 22);
}

#[test]
fn a_text_change_on_a_spell_observer_affects_each_word_in_its_own_domain() {
    let _rules = rules();
    let mut g = scenario(P);
    let staff = put(&mut g, P, "Staff of the Mind Magus", Zone::Battlefield);
    change(&mut g, staff);
    branch(
        &mut g,
        Action::ReplaceLandWord {
            from: BasicLandType::Island,
            to: BasicLandType::Swamp,
        },
    );
    change(&mut g, staff);
    branch(
        &mut g,
        Action::ReplaceColorWord {
            from: ChoiceColor::Blue,
            to: ChoiceColor::Green,
        },
    );
    assert_eq!(g.state.players[0].life, 20);
    let island = put(&mut g, P, "Island", Zone::Hand);
    let swamp = put(&mut g, P, "Swamp", Zone::Hand);
    let mut other = g.clone();
    act(&mut other, Action::PlayLand { card: island });
    assert!(other.state.stack.is_empty());
    act(&mut g, Action::PlayLand { card: swamp });
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 21);
    let blue = put(&mut g, P, "Wind Drake", Zone::Hand);
    cast(&mut g, blue, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 21);
    let bear = put(&mut g, P, "Grizzly Bears", Zone::Hand);
    cast(&mut g, bear, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 22);
}

#[test]
fn a_colored_token_uses_the_abilitys_words_even_after_its_source_leaves() {
    use ChoiceColor::*;
    let _rules = rules();
    let mut g = scenario(P);
    let source = put(&mut g, P, "Goblin Piker", Zone::Battlefield);
    change(&mut g, source);
    branch(
        &mut g,
        Action::ReplaceColorWord {
            from: Red,
            to: Blue,
        },
    );
    assert_eq!(g.object_view(source).colors, colors::RED);
    crate::flows::announce_activation(&mut g, source, 0);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    g.move_object(source, Zone::Graveyard);
    settle(&mut g);
    let ids = crate::flows::tokens(&g, P, Card::from_catalogue_id(10915));
    assert_eq!(ids.len(), 1);
    let token = ids[0];
    assert_eq!(g.object_view(token).colors, colors::BLUE);
    assert_eq!(stats(&g, token), (1, 1));
    assert!(g.has_subtype(token, "Elemental"));
    g.state.step = Step::Cleanup;
    g.finish_cleanup();
    assert_eq!(g.object_view(token).colors, colors::BLUE);
}

#[test]
fn continuous_bonuses_and_activation_targets_share_the_word_but_mana_symbols_do_not() {
    let _rules = rules();
    let mut g = scenario(P);
    let source = put(&mut g, P, "Paragon of Eternal Wilds", Zone::Battlefield);
    let green = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let blue = put(&mut g, P, "Wind Drake", Zone::Battlefield);
    assert_eq!(stats(&g, green), (3, 3));
    change(&mut g, source);
    branch(
        &mut g,
        Action::ReplaceColorWord {
            from: ChoiceColor::Green,
            to: ChoiceColor::Blue,
        },
    );
    assert_eq!(stats(&g, green), (2, 2));
    assert_eq!(stats(&g, blue), (3, 3));
    g.state.players[0].mana = [0, 0, 0, 0, 1, 0];
    crate::flows::announce_activation(&mut g, source, 0);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(green),
        },
    );
    aim(&mut g, Target::Card(blue));
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    g.move_object(source, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(stats(&g, blue), (2, 2));
    assert!(g.keywords(blue).contains(Keywords::TRAMPLE));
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
