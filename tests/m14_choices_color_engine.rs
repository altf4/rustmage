//! A temporary protection cohort and a spell-only targeting restriction.
use crate::{
    flows::{advance, attack},
    forks::branch,
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand};
use rustmage_core::{
    cards::{
        authored::{CardRules, one},
        *,
    },
    engine::*,
};

const PROTECT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseColor,
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_CREATURES,
                predicates: &[TargetPredicate::Colors(colors::WHITE)],
                effect: BattlefieldGroupEffect::GrantChosenColorProtection,
            },
        ],
    ),
    ..CardRules::EMPTY
};
const RESTRICT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CannotBeTargetedByOpposingSpellsOfColors(
                colors::BLACK | colors::RED,
            ),
        ],
    }],
    ..CardRules::EMPTY
};
const ACTIVATION: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::ZERO,
        one(TargetRule::CREATURE),
        &[Instruction::Tap(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};

fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

#[test]
fn choose_during_resolution_and_freeze_only_current_friendly_white_creatures() {
    let _fixture = fixture_rules::activate(&[(Card::Shock, &PROTECT)]);
    let mut g = scenario(P);
    let multi = put(&mut g, P, "Swiftblade Vindicator", Battlefield);
    let before = put(&mut g, P, "Bear Cub", Battlefield);
    let after = put(&mut g, P, "Bear Cub", Battlefield);
    let theirs = put(&mut g, Q, "Savannah Lions", Battlefield);
    let spell = put(&mut g, P, "Shock", Hand);
    cast(&mut g, spell, None);
    assert_eq!(g.state.pending, Pending::Priority);
    g.set_color_effects(&[before], colors::WHITE, AnimationDuration::Permanent);
    g.state.objects[before as usize].gained_keywords = Keywords::PROTECTION_EVERYTHING;
    passes(&mut g);
    assert_eq!(g.state.pending, Pending::ResolutionColor { player: P });
    reject(&mut g, Action::Pass);
    for color in ChoiceColor::ALL {
        let mut fork = g.clone();
        branch(&mut fork, Action::ChooseResolutionColor { color });
        settle(&mut fork);
        let protection = Keywords::protection_from_color(color);
        fork.set_color_effects(&[after], colors::WHITE, AnimationDuration::Permanent);
        fork.set_color_effects(&[before], colors::BLUE, AnimationDuration::Permanent);
        fork.change_controller(fork.object_ref(multi), Q);
        fork.change_controller(fork.object_ref(theirs), P);
        let late = put(&mut fork, P, "Savannah Lions", Battlefield);
        for id in [multi, before] {
            assert!(fork.keywords(id).contains(protection));
        }
        for id in [theirs, after, late] {
            assert!(!fork.keywords(id).contains(protection));
        }
        fork.finish_cleanup();
        for id in [multi, before] {
            assert!(!fork.keywords(id).contains(protection));
        }
    }
}

#[test]
fn protection_removes_an_aura_and_stops_matching_targets_damage_and_blocks() {
    let _fixture = fixture_rules::activate(&[(Card::Shock, &PROTECT)]);
    let mut g = scenario(P);
    let body = put(&mut g, P, "Savannah Lions", Battlefield);
    let white = put(&mut g, Q, "Swiftblade Vindicator", Battlefield);
    let plain = put(&mut g, Q, "Bear Cub", Battlefield);
    let aura = put(&mut g, P, "Pacifism", Hand);
    cast(&mut g, aura, Some(Target::Card(body)));
    settle(&mut g);
    let spell = put(&mut g, P, "Shock", Hand);
    cast(&mut g, spell, None);
    passes(&mut g);
    branch(
        &mut g,
        Action::ChooseResolutionColor {
            color: ChoiceColor::White,
        },
    );
    settle(&mut g);
    assert_eq!(g.object_view(aura).zone, Graveyard);
    let mut spell_branch = g.clone();
    let helix = put(&mut spell_branch, P, "Lightning Helix", Hand);
    act(&mut spell_branch, Action::AnnounceCast { card: helix });
    reject(&mut spell_branch, target(body));
    assert!(spell_branch.legal_actions().contains(&target(plain)));
    g.apply_damage_batch(&[DamageEvent {
        source: g.damage_source(white),
        target: Target::Card(body),
        amount: 2,
        combat: false,
        preventable: true,
    }]);
    g.advance_replacements(true);
    assert_eq!(g.object_view(body).damage, 0);
    g.give_priority();
    attack(&mut g, body);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    reject(
        &mut g,
        Action::Block {
            attacker: body,
            blocker: white,
        },
    );
    branch(
        &mut g,
        Action::Block {
            attacker: body,
            blocker: plain,
        },
    );
}

#[test]
fn spell_only_restriction_distinguishes_friendly_sorceries_opposing_auras_and_red_abilities() {
    let _fixture = fixture_rules::activate(&[
        (Card::GrizzlyBears, &RESTRICT),
        (Card::HillGiant, &ACTIVATION),
    ]);
    for caster in [P, Q] {
        let mut root = scenario(caster);
        let body = spawn(&mut root, P, Card::GrizzlyBears, Battlefield);
        let source = spawn(&mut root, Q, Card::HillGiant, Battlefield);
        put(&mut root, Q, "Nowhere to Run", Battlefield);
        assert!(!root.keywords(body).contains(Keywords::HEXPROOF));
        for name in [
            "Shock",
            "Lightning Helix",
            "Dark Favor",
            "Act of Treason",
            "Giant Growth",
        ] {
            let mut g = root.clone();
            let card = put(&mut g, caster, name, Hand);
            act(&mut g, Action::AnnounceCast { card });
            assert!(g.legal_actions().contains(&target(source)));
            if caster == Q && name != "Giant Growth" {
                reject(&mut g, target(body));
            } else {
                branch(&mut g, target(body));
            }
        }
        if caster == Q {
            act(
                &mut root,
                Action::AnnounceActivate {
                    card: source,
                    ability: 0,
                    counter_payment: Counters::default(),
                },
            );
            branch(&mut root, target(body));
            if matches!(root.state.pending, Pending::PayCosts { .. }) {
                pay(&mut root);
            }
            settle(&mut root);
            assert!(root.object_view(body).tapped);
            // A rule removed with the creature's other abilities no longer restricts spells.
            root.remove_abilities_exact(
                &[root.object_ref(body)],
                root.object_ref(source),
                Q,
                AnimationDuration::EndOfTurn,
            );
            let shot = put(&mut root, Q, "Shock", Hand);
            cast(&mut root, shot, Some(Target::Card(body)));
            settle(&mut root);
            assert_eq!(root.object_view(body).damage, 2);
        }
    }
}

#[test]
fn a_copy_uses_its_controller_and_a_retarget_or_control_change_rechecks_the_rule() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &RESTRICT)]);
    let mut g = scenario(P);
    let guarded = spawn(&mut g, P, Card::GrizzlyBears, Battlefield);
    let other = put(&mut g, Q, "Bear Cub", Battlefield);
    let shot = put(&mut g, Q, "Shock", Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, shot, Some(Target::Card(other)));
    let mut copy = g.state.stack[0].clone();
    copy.is_copy = true;
    assert!(!g.item_target_matches(&copy, TargetRule::Any, Target::Card(guarded)));
    copy.controller = P;
    assert!(g.item_target_matches(&copy, TargetRule::Any, Target::Card(guarded)));
    let redirect = put(&mut g, P, "Bolt Bend", Hand);
    if g.actor() == Some(Q) {
        act(&mut g, Action::Pass);
    }
    cast(&mut g, redirect, Some(Target::Spell(shot)));
    passes(&mut g);
    assert!(matches!(g.state.pending, Pending::Retarget { .. }));
    reject(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(guarded),
        },
    );
    branch(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Player(Q),
        },
    );
    act(&mut g, Action::FinishStackTargets);
    settle(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 18);

    let mut g = scenario(P);
    let body = spawn(&mut g, P, Card::GrizzlyBears, Battlefield);
    let friendly = put(&mut g, P, "Shock", Hand);
    cast(&mut g, friendly, Some(Target::Card(body)));
    g.change_controller(g.object_ref(body), Q);
    settle(&mut g);
    assert_eq!(g.object_view(body).damage, 0);
}

#[test]
fn wide_protection_cohorts_resolve_to_one_layered_keyword_per_recipient() {
    let _fixture = fixture_rules::activate(&[(Card::Shock, &PROTECT)]);
    for width in [4, 40, 171] {
        let mut g = scenario(P);
        let army: Vec<_> = (0..width)
            .map(|_| put(&mut g, P, "Savannah Lions", Battlefield))
            .collect();
        let card = put(&mut g, P, "Shock", Hand);
        cast(&mut g, card, None);
        passes(&mut g);
        act(
            &mut g,
            Action::ChooseResolutionColor {
                color: ChoiceColor::Blue,
            },
        );
        settle(&mut g);
        for attacking in [false, true] {
            if attacking {
                for &card in &army {
                    g.state.attackers.push(Attacker {
                        card,
                        defender: Some(CombatDefender::Player(Q)),
                        blocked: false,
                    });
                }
            }
            Game::limit_next_legality_check(200 * g.state.objects.len());
            let layers = g
                .check_work(|| ability_evaluation::evaluate_abilities(&g))
                .unwrap();
            for &card in &army {
                assert!(
                    layers.result.objects[card as usize]
                        .keywords
                        .contains(Keywords::PROTECTION_BLUE)
                );
            }
        }
    }
}

#[test]
fn opposing_spell_color_checks_share_the_target_pool_on_wide_boards() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &RESTRICT)]);
    for width in [4, 40, 171] {
        let mut g = scenario(Q);
        let restricted: Vec<_> = (0..width)
            .map(|_| spawn(&mut g, P, Card::GrizzlyBears, Battlefield))
            .collect();
        let valid = put(&mut g, P, "Bear Cub", Battlefield);
        let card = put(&mut g, Q, "Dark Favor", Hand);
        act(&mut g, Action::AnnounceCast { card });
        for attacking in [false, true] {
            if attacking {
                for &id in &restricted {
                    g.state.attackers.push(Attacker {
                        card: id,
                        defender: Some(CombatDefender::Player(Q)),
                        blocked: false,
                    });
                }
            }
            let limit = 2048 + 320 * g.state.objects.len();
            Game::limit_next_legality_check(limit);
            let menu = g.legal_action_space();
            assert!(!menu.manual_actions);
            assert_eq!(
                menu.choices
                    .iter()
                    .filter(|a| matches!(a, Action::ChooseTarget { .. }))
                    .count(),
                1
            );
            assert!(menu.choices.contains(&target(valid)));
            Game::limit_next_legality_check(limit);
            reject(&mut g, target(*restricted.last().unwrap()));
            let mut child = g.clone();
            Game::limit_next_legality_check(limit);
            act(&mut child, target(valid));
        }
    }
}
