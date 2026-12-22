//! Late output choices must finish real payments; soft resolution choices may decline.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;
use std::collections::BTreeSet;

const RED: Mana = [0, 0, 0, 1, 0, 0];
const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const GREEN: Mana = [0, 0, 0, 0, 1, 0];
const RED_TWO: Mana = [0, 0, 0, 2, 0, 0];
const BASE: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    cycling: false,
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    once_per_turn: false,
};
const BLUE_COST_RED_OUTPUT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: BLUE,
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::Fixed(RED_TWO))],
        ..BASE
    }],
    ..CardRules::EMPTY
};
const SOFT_RED_PAYMENT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::MayPayMana {
                cost: ManaCost {
                    colored: RED,
                    generic: 0,
                },
                skip: 1,
            },
            Instruction::GainLife(PlayerSet::Controller, 3),
        ],
    ),
    ..CardRules::EMPTY
};
fn color(index: usize) -> Mana {
    let mut m = [0; 6];
    m[index] = 1;
    m
}
fn all_colors() -> BTreeSet<Mana> {
    (0..5).map(color).collect()
}
fn late_start(card: CardId) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production: [0; 6],
    }
}
fn converter_start(card: CardId) -> Action {
    Action::AnnounceMana {
        card,
        ability: 0,
        counter_payment: Counters::default(),
        production: RED_TWO,
    }
}
fn choice(production: Mana) -> Action {
    Action::ChooseMana { production }
}
fn engineer(g: &mut Game, p: Player) -> CardId {
    let source = put(g, p, "Draconautics Engineer", Zone::Battlefield);
    g.state.players[p.index()].mana = [0; 6];
    source
}
fn begin_engineer(g: &mut Game, source: CardId) {
    act(
        g,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
}
fn treasure(g: &mut Game, p: Player) -> CardId {
    let token = Card::from_name("@token/b60f6cd3b44b22bd289fe4e2").unwrap();
    g.create_tokens(p, token, 1, false);
    g.state
        .objects
        .iter()
        .enumerate()
        .find_map(|(id, o)| {
            (o.card == token && o.controller == p && o.zone == Zone::Battlefield)
                .then_some(id as CardId)
        })
        .unwrap()
}
fn late_choices(g: &Game, p: Player) -> BTreeSet<Mana> {
    assert!(matches!(g.state.pending, Pending::EffectMana { .. }));
    let snapshot = g.snapshot();
    let revision = g.revision();
    let offered: Vec<_> = g
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::ChooseMana { production } => Some(production),
            _ => None,
        })
        .collect();
    let set: BTreeSet<_> = offered.iter().copied().collect();
    assert_eq!(set.len(), offered.len(), "indexed choices are unique");
    assert_eq!(
        g.observe(p)
            .mana_choices
            .into_iter()
            .collect::<BTreeSet<_>>(),
        set
    );
    assert!(
        g.observe(p.other()).mana_choices.is_empty(),
        "only the current chooser owns the choice"
    );
    assert_eq!(g.snapshot(), snapshot);
    assert_eq!(g.revision(), revision);
    set
}
fn finish_engineer(g: &mut Game, source: CardId) {
    pay(g);
    settle(g);
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 1);
    assert_eq!(stats(g, source), (3, 3));
    assert_eq!(g.object_view(source).exhausted_abilities & 1, 1);
}
fn reach_resolution_payment(g: &mut Game) {
    for _ in 0..32 {
        if g.legal_actions().contains(&Action::DeclineResolutionMana) {
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::Pass | Action::PutTrigger { .. } | Action::FinishTargets
            )
        });
    }
    panic!("bounded optional resolution payment");
}
#[test]
fn actual_engineer_last_treasure_has_only_red_in_raw_index_and_observed_choices_owned() {
    for p in [Player::P0, Player::P1] {
        let mut parent = scenario(p);
        let source = engineer(&mut parent, p);
        let mana = treasure(&mut parent, p);
        begin_engineer(&mut parent, source);
        act(&mut parent, late_start(mana));
        assert_ne!(
            parent.object_view(mana).zone,
            Zone::Battlefield,
            "the mana source cost is already paid"
        );
        assert_eq!(late_choices(&parent, p), BTreeSet::from([RED]));
        assert!(
            !parent.legal_actions().contains(&choice(GREEN)),
            "no indexed green choice exists"
        );
        reject(&mut parent, choice(GREEN));
        let saved = parent.snapshot();
        let mut raw = parent.clone();
        let mut indexed = parent.clone();
        let mut restored = parent.clone();
        restored.restore(&saved).unwrap();
        drop(parent);
        for (n, g) in [&mut raw, &mut indexed, &mut restored]
            .into_iter()
            .enumerate()
        {
            if n == 1 {
                let index = g
                    .legal_actions()
                    .iter()
                    .position(|a| *a == choice(RED))
                    .unwrap();
                g.apply_index(p, g.revision(), index).unwrap();
            } else {
                act(g, choice(RED));
            }
            assert_eq!(g.state.players[p.index()].mana, RED);
            finish_engineer(g, source);
            assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        }
        assert_eq!(raw.snapshot(), indexed.snapshot());
        assert_eq!(raw.snapshot(), restored.snapshot());
    }
}
#[test]
fn actual_red_spell_parents_reject_a_late_wrong_color_after_the_treasure_is_spent() {
    for p in [Player::P0, Player::P1] {
        for (name, generic, damage) in [("Shock", 0, 2), ("Lightning Strike", 1, 3)] {
            let mut g = scenario(p);
            let mana = treasure(&mut g, p);
            let spell = put(&mut g, p, name, Zone::Hand);
            g.state.players[p.index()].mana = [0, 0, 0, 0, 0, generic];
            act(&mut g, Action::AnnounceCast { card: spell });
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Player(p.other()),
                },
            );
            if g.legal_actions().contains(&Action::FinishTargets) {
                act(&mut g, Action::FinishTargets);
            }
            act(&mut g, late_start(mana));
            assert_eq!(late_choices(&g, p), BTreeSet::from([RED]));
            reject(&mut g, choice(GREEN));
            act(&mut g, choice(RED));
            pay(&mut g);
            settle(&mut g);
            assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
            assert_eq!(g.state.players[p.other().index()].life, 20 - damage);
            assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        }
    }
}
#[test]
fn the_last_treasure_must_produce_blue_if_the_player_declares_the_converter_first() {
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &BLUE_COST_RED_OUTPUT)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let source = engineer(&mut g, p);
        let converter = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let mana = treasure(&mut g, p);
        let mut nested = g.clone();
        begin_engineer(&mut nested, source);
        reject(&mut nested, converter_start(converter));
        act(&mut g, converter_start(converter));
        act(&mut g, late_start(mana));
        assert_eq!(g.observe(p).suspended_mana_announcements.len(), 1);
        assert_eq!(late_choices(&g, p), BTreeSet::from([BLUE]));
        for wrong in [GREEN, RED] {
            reject(&mut g, choice(wrong));
        }
        act(&mut g, choice(BLUE));
        pay(&mut g);
        assert_eq!(g.state.players[p.index()].mana, RED_TWO);
        begin_engineer(&mut g, source);
        finish_engineer(&mut g, source);
        assert_eq!(g.state.players[p.index()].mana, RED);
        assert!(g.object_view(converter).tapped);
    }
}
#[test]
fn another_real_red_source_keeps_a_green_late_output_viable() {
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let source = engineer(&mut g, p);
        let mountain = put(&mut g, p, "Mountain", Zone::Battlefield);
        let mana = treasure(&mut g, p);
        begin_engineer(&mut g, source);
        act(&mut g, late_start(mana));
        assert_eq!(late_choices(&g, p), all_colors());
        act(&mut g, choice(GREEN));
        act(&mut g, Action::TapMana { card: mountain });
        finish_engineer(&mut g, source);
        assert_eq!(g.state.players[p.index()].mana, GREEN);
        assert!(g.object_view(mountain).tapped);
    }
}
#[test]
fn mountain_bonus_counts_once_for_each_ordinary_tap_in_the_joint_payment() {
    const BONUS_SPELL: CardRules = CardRules {
        effect: Effect::Spell(TargetPlan::NONE, &[Instruction::AddMountainManaTrigger]),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &BONUS_SPELL)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let bonus = put(&mut g, p, "Opt", Zone::Hand);
    cast(&mut g, bonus, None);
    settle(&mut g);
    let sources = [0, 1].map(|_| put(&mut g, p, "Mountain", Zone::Battlefield));
    let four = put(&mut g, p, "Hill Giant", Zone::Hand);
    let six = put(&mut g, p, "Shivan Dragon", Zone::Hand);
    g.state.players[p.index()].mana = [0; 6];
    let card = Action::AnnounceCast { card: four };
    let menu = g.legal_actions();
    reject(&mut g, Action::AnnounceCast { card: six });
    assert!(menu.contains(&card), "two Mountains should each produce RR");
    let mut indexed = g.clone();
    indexed
        .apply_index(
            p,
            indexed.revision(),
            menu.iter().position(|a| *a == card).unwrap(),
        )
        .unwrap();
    act(&mut g, card);
    assert_eq!(g.snapshot(), indexed.snapshot());
    for (id, n) in sources.into_iter().zip([2, 4]) {
        choose(
            &mut g,
            |a| matches!(a,Action::TapMana{card,..} if *card==id),
        );
        assert_eq!(g.state.players[0].mana, [0, 0, 0, n, 0, 0]);
    }
    pay(&mut g);
    settle(&mut g);
    assert!(g.on_battlefield(four));
    assert_eq!(g.state.players[0].mana, [0; 6]);
}

#[test]
fn frozen_tap_bonus_funds_red_while_the_sacrificed_sources_green_keeps_its_turn_quality() {
    const BONUS_SPELL: CardRules = CardRules {
        effect: Effect::Spell(TargetPlan::NONE, &[Instruction::AddMountainManaTrigger]),
        ..CardRules::EMPTY
    };
    const MOUNTAIN: CardRules = CardRules {
        effect: Effect::Land,
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Choice {
                    mask: 31,
                    amount: 1,
                },
                quality: &ManaQuality {
                    restriction: ManaRestriction::AbilityActivation,
                    spell_bonus: ManaSpellBonus::None,
                    retention: ManaRetention::Turn,
                },
            })],
            ..BASE
        }],
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &BONUS_SPELL),
        (Card::Mountain, &MOUNTAIN),
    ]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let bonus = put(&mut g, p, "Opt", Zone::Hand);
        cast(&mut g, bonus, None);
        settle(&mut g);
        let source = engineer(&mut g, p);
        let mana = put(&mut g, p, "Mountain", Zone::Battlefield);
        begin_engineer(&mut g, source);
        act(&mut g, late_start(mana));
        assert_eq!(g.object_view(mana).zone, Zone::Graveyard);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        assert_eq!(
            late_choices(&g, p),
            all_colors(),
            "saved red tap bonus can pay the red cost even when chosen output is green"
        );
        reject(&mut g, choice([0, 0, 0, 0, 2, 0]));
        act(&mut g, choice(GREEN));
        assert_eq!(
            g.state.players[p.index()].mana,
            [0, 0, 0, 1, 1, 0],
            "base output and frozen bonus each occur exactly once"
        );
        finish_engineer(&mut g, source);
        assert_eq!(g.state.players[p.index()].mana, GREEN);
        g.clear_step_mana(false, true);
        assert_eq!(
            g.state.players[p.index()].mana,
            GREEN,
            "paid source's saved Turn retention remains"
        );
        g.clear_step_mana(false, false);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    }
}
#[test]
fn priority_mana_has_no_hard_parent_and_keeps_every_color() {
    for p in [Player::P0, Player::P1] {
        for index in 0..5 {
            let mut g = scenario(p);
            let mana = treasure(&mut g, p);
            g.state.players[p.index()].mana = [0; 6];
            act(&mut g, late_start(mana));
            assert_eq!(late_choices(&g, p), all_colors());
            act(&mut g, choice(color(index)));
            assert_eq!(g.state.pending, Pending::Priority);
            assert_eq!(g.state.players[p.index()].mana, color(index));
        }
    }
}
#[test]
fn ordinary_resolving_add_mana_keeps_every_color_and_continues_the_spell() {
    const RITUAL: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::AddMana(ManaProduction::Choice {
                    mask: 31,
                    amount: 1,
                }),
                Instruction::GainLife(PlayerSet::Controller, 1),
            ],
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &RITUAL)]);
    for p in [Player::P0, Player::P1] {
        for index in 0..5 {
            let mut g = scenario(p);
            let spell = put(&mut g, p, "Opt", Zone::Hand);
            cast(&mut g, spell, None);
            g.state.players[p.index()].mana = [0; 6];
            for _ in 0..16 {
                if matches!(g.state.pending, Pending::EffectMana { .. }) {
                    break;
                }
                act(&mut g, Action::Pass);
            }
            assert_eq!(late_choices(&g, p), all_colors());
            act(&mut g, choice(color(index)));
            settle(&mut g);
            assert_eq!(g.state.players[p.index()].mana, color(index));
            assert_eq!(g.state.players[p.index()].life, 21);
            assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
        }
    }
}
#[test]
fn optional_resolution_payment_keeps_all_colors_because_the_resolution_can_decline() {
    let _scope = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &SOFT_RED_PAYMENT)]);
    for p in [Player::P0, Player::P1] {
        for accept in [false, true] {
            let mut g = scenario(p);
            let spell = put(&mut g, p, "Opt", Zone::Hand);
            let mana = treasure(&mut g, p);
            cast(&mut g, spell, None);
            g.state.players[p.index()].mana = [0; 6];
            reach_resolution_payment(&mut g);
            act(&mut g, late_start(mana));
            assert_eq!(late_choices(&g, p), all_colors());
            act(&mut g, choice(if accept { RED } else { GREEN }));
            if accept {
                choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
            } else {
                act(&mut g, Action::DeclineResolutionMana);
            }
            settle(&mut g);
            assert_eq!(
                g.state.players[p.index()].life,
                if accept { 23 } else { 20 }
            );
            assert_eq!(
                g.state.players[p.index()].mana,
                if accept { [0; 6] } else { GREEN }
            );
        }
    }
}
#[test]
fn a_converter_must_finish_before_the_optional_resolution_payment() {
    let _scope = fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &SOFT_RED_PAYMENT),
        (Card::GrizzlyBears, &BLUE_COST_RED_OUTPUT),
    ]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Opt", Zone::Hand);
        let converter = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let mana = treasure(&mut g, p);
        cast(&mut g, spell, None);
        g.state.players[p.index()].mana = [0; 6];
        let mut late = g.clone();
        reach_resolution_payment(&mut late);
        reject(&mut late, converter_start(converter));
        act(&mut g, converter_start(converter));
        act(&mut g, late_start(mana));
        assert_eq!(late_choices(&g, p), BTreeSet::from([BLUE]));
        reject(&mut g, choice(GREEN));
        act(&mut g, choice(BLUE));
        pay(&mut g);
        reach_resolution_payment(&mut g);
        choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, 23);
        assert_eq!(g.state.players[p.index()].mana, RED);
    }
}

#[test]
fn late_combination_allocations_complete_the_colored_spell_parent_without_hiding_spare_sources() {
    const RG: Mana = [0, 0, 0, 1, 1, 0];
    const GG: Mana = [0, 0, 0, 0, 2, 0];
    const SOURCE: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Combination {
                mask: (1 << 3) | (1 << 4),
                amount: 2,
            })],
            ..BASE
        }],
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &SOURCE)]);
    let every_allocation = BTreeSet::from([RED_TWO, RG, GG]);
    for p in [Player::P0, Player::P1] {
        let mut priority = scenario(p);
        let producer = put(&mut priority, p, "Grizzly Bears", Zone::Battlefield);
        priority.state.players[p.index()].mana = [0; 6];
        act(&mut priority, late_start(producer));
        assert_eq!(late_choices(&priority, p), every_allocation);
        act(&mut priority, choice(GG));
        assert_eq!(priority.state.pending, Pending::Priority);
        assert_eq!(priority.state.players[p.index()].mana, GG);

        for spare_mountain in [false, true] {
            let expected = if spare_mountain {
                every_allocation.clone()
            } else {
                BTreeSet::from([RED_TWO, RG])
            };
            for output in expected.iter().copied() {
                let mut g = scenario(p);
                let producer = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
                let mountain =
                    spare_mountain.then(|| put(&mut g, p, "Mountain", Zone::Battlefield));
                let spell = put(&mut g, p, "Lightning Strike", Zone::Hand);
                g.state.players[p.index()].mana = [0; 6];
                act(&mut g, Action::AnnounceCast { card: spell });
                act(
                    &mut g,
                    Action::ChooseTarget {
                        target: Target::Player(p.other()),
                    },
                );
                if g.legal_actions().contains(&Action::FinishTargets) {
                    act(&mut g, Action::FinishTargets);
                }
                act(&mut g, late_start(producer));
                assert_eq!(g.object_view(producer).zone, Zone::Graveyard);
                assert_eq!(late_choices(&g, p), expected);
                if !spare_mountain {
                    reject(&mut g, choice(GG));
                }
                act(&mut g, choice(output));
                if output == GG {
                    act(
                        &mut g,
                        Action::TapMana {
                            card: mountain.unwrap(),
                        },
                    );
                }
                pay(&mut g);
                settle(&mut g);
                assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
                assert_eq!(g.state.players[p.other().index()].life, 17);
                assert_eq!(
                    g.state.players[p.index()].mana,
                    if output == GG { GREEN } else { [0; 6] }
                );
                if let Some(mountain) = mountain {
                    assert_eq!(g.object_view(mountain).tapped, output == GG);
                }
            }
        }
    }
}

#[test]
fn abort_only_reverses_taps_made_inside_the_attack_payment() {
    const TWO: Mana = [0, 0, 0, 0, 0, 2];
    const ONE: Mana = [0, 0, 0, 0, 0, 1];
    const PRODUCER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                generic: 1,
                mana_component: true,
                tap: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ExileGraveyard,
                    filter: SacrificeFilter {
                        keywords: Keywords::NONE,
                        source_only: false,
                        kinds: 2,
                        nonland: false,
                        other: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                    },
                }),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Fixed(TWO),
                quality: &ManaQuality {
                    restriction: ManaRestriction::Unrestricted,
                    spell_bonus: ManaSpellBonus::None,
                    retention: ManaRetention::Turn,
                },
            })],
            ..BASE
        }],
        ..CardRules::EMPTY
    };
    const TAX: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttackControllerTax {
                amount: 2,
                condition: StatValue::Fixed(1),
            }],
        }],
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[
        (Card::GrizzlyBears, &PRODUCER),
        (Card::from_name("Ghost Vacuum").unwrap(), &TAX),
    ]);
    for p in [Player::P0, Player::P1] {
        for abort in [false, true] {
            let mut parent = scenario(p);
            put(&mut parent, p.other(), "Ghost Vacuum", Zone::Battlefield);
            let attacker = put(&mut parent, p, "Bear Cub", Zone::Battlefield);
            let attacker_ref = parent.object_ref(attacker);
            let producer = put(&mut parent, p, "Grizzly Bears", Zone::Battlefield);
            let fuel = put(&mut parent, p, "Forest", Zone::Graveyard);
            let fuel_ref = parent.object_ref(fuel);
            parent.state.players[p.index()].mana = ONE;
            parent.state.step = Step::BeginCombat;
            let mut short = parent.clone();
            act(&mut short, Action::Pass);
            act(&mut short, Action::Pass);
            act(&mut short, Action::Attack { card: attacker });
            reject(&mut short, Action::FinishAttackers);
            act(
                &mut parent,
                Action::AnnounceMana {
                    card: producer,
                    ability: 0,
                    counter_payment: Counters::default(),
                    production: TWO,
                },
            );
            act(
                &mut parent,
                Action::ChooseAdditionalCost { object: fuel_ref },
            );
            assert_eq!(parent.state.pending, Pending::PayCosts { player: p });
            assert_eq!(
                parent.state.announcing.as_ref().unwrap().production,
                Some(TWO)
            );
            assert!(
                parent
                    .state
                    .announcing
                    .as_ref()
                    .unwrap()
                    .mana_output
                    .is_none()
            );
            let saved = parent.snapshot();
            let mut raw = parent.clone();
            let mut indexed = parent.clone();
            let mut restored = parent.clone();
            restored.restore(&saved).unwrap();
            drop(parent);
            for (n, g) in [&mut raw, &mut indexed, &mut restored]
                .into_iter()
                .enumerate()
            {
                if n == 1 {
                    let index = g
                        .legal_actions()
                        .iter()
                        .position(|a| matches!(a, Action::PayCosts { .. }))
                        .unwrap();
                    g.apply_index(p, g.revision(), index).unwrap();
                } else {
                    pay(g);
                }
                assert!(
                    g.state.announcing.is_none(),
                    "completed child header is released"
                );
                assert!(g.state.mana_announcement_stack.is_none());
                assert_eq!(g.state.pending, Pending::Priority);
                let land = put(g, p, "Forest", Zone::Battlefield);
                act(g, Action::Pass);
                act(g, Action::Pass);
                act(g, Action::Attack { card: attacker });
                let declaration = g.snapshot();
                act(g, Action::FinishAttackers);
                assert_eq!(g.state.pending, Pending::AttackPayment { player: p });
                assert!(g.object_view(attacker).tapped);
                assert_eq!(g.state.players[p.index()].mana, TWO);
                assert!(g.object_view(producer).tapped);
                assert_eq!(g.object_view(fuel).zone, Zone::Exile);
                assert_ne!(g.object_ref(fuel), fuel_ref);
                let receipt = g.state.combat_payment.as_ref().unwrap();
                assert_eq!(receipt.player, p);
                assert_eq!(receipt.generic, 2);
                assert!(
                    matches!(&receipt.declaration, combat_restrictions::CombatDeclaration::Attack(rows) if rows == &[attacker_ref])
                );
                let visible = g.observe(p).attack_payment.unwrap();
                assert_eq!(visible.player, p);
                assert_eq!(visible.generic, 2);
                reject(g, Action::PayAttackCost { payment: ONE });
                if abort {
                    act(g, Action::TapMana { card: land });
                    act(g, Action::AbortAttackPayment);
                    assert!(matches!(g.state.pending, Pending::ManaRollback { .. }));
                    act(g, Action::ChooseManaRollback { keep: false });
                    assert_eq!(g.snapshot(), declaration);
                    assert!(!g.object_view(attacker).tapped);
                    assert!(g.object_view(producer).tapped);
                    assert_ne!(g.object_ref(fuel), fuel_ref);
                    assert_eq!(g.object_view(fuel).zone, Zone::Exile);
                    assert_eq!(g.state.players[p.index()].mana, TWO);
                } else {
                    act(g, Action::PayAttackCost { payment: TWO });
                    assert!(g.state.combat_payment.is_none());
                    assert_eq!(g.state.attackers.len(), 1);
                    assert_eq!(g.state.attackers[0].card, attacker);
                    assert_eq!(
                        g.state.attackers[0].defender,
                        Some(CombatDefender::Player(p.other()))
                    );
                    assert_eq!(g.object_ref(attacker), attacker_ref);
                    assert!(g.object_view(attacker).tapped);
                    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
                }
            }
            assert_eq!(raw.snapshot(), indexed.snapshot());
            assert_eq!(raw.snapshot(), restored.snapshot());
        }
    }
}
