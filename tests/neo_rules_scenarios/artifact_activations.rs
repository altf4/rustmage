//! Artifact activation history, including mana abilities and an outer cost already locked.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const REDUCER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        first_layer: AbilityLayer::Rule,
        line: 0,
        fragments: &[StaticAbilityFragment::ControlledActivationReduction {
            kinds: 16,
            amount: ActivationReductionAmount::FirstArtifactActivation(2),
            leave_one_mana: false,
        }],
    }],
    ..CardRules::EMPTY
};
const WHITE: Mana = [1, 0, 0, 0, 0, 0];
const RED: Mana = [0, 0, 0, 1, 0, 0];
const fn ability(cost: ActivationCost, program: &'static [Instruction]) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
        cost,
        targets: TargetPlan::NONE,
        program,
    }
}
const PAY: ActivationCost = ActivationCost {
    mana_component: true,
    generic: 2,
    ..ActivationCost::ZERO
};
const PAY_TAP: ActivationCost = ActivationCost { tap: true, ..PAY };
const MACHINE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ability(PAY, &[Instruction::GainLife(PlayerSet::Controller, 1)]),
        ability(
            ActivationCost {
                colored: WHITE,
                ..PAY
            },
            &[Instruction::GainLife(PlayerSet::Controller, 1)],
        ),
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            ..ability(
                ActivationCost {
                    discard: true,
                    ..ActivationCost::ZERO
                },
                &[Instruction::GainLife(PlayerSet::Controller, 1)],
            )
        },
    ],
    ..CardRules::EMPTY
};
const WHITE_MANA: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ability(
        PAY_TAP,
        &[Instruction::AddMana(ManaProduction::Fixed(WHITE))],
    )],
    ..CardRules::EMPTY
};
const RED_MANA: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ability(
        PAY_TAP,
        &[Instruction::AddMana(ManaProduction::Fixed(RED))],
    )],
    ..CardRules::EMPTY
};
const SAC_MANA: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ability(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        &[Instruction::AddMana(ManaProduction::Fixed(WHITE))],
    )],
    ..CardRules::EMPTY
};
fn fixture() -> fixture_rules::Guard {
    fixture_rules::activate(&[
        (Card::from_name("Doubling Season").unwrap(), &REDUCER),
        (Card::from_name("Short Bow").unwrap(), &MACHINE),
        (Card::from_name("Candy Trail").unwrap(), &WHITE_MANA),
        (Card::from_name("Goldvein Pick").unwrap(), &RED_MANA),
        (Card::from_name("Mazemind Tome").unwrap(), &SAC_MANA),
    ])
}
fn announce(id: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card: id,
        ability,
        counter_payment: Counters::default(),
    }
}
fn pay_if_needed(g: &mut Game) {
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g)
    }
}
fn mana_action(g: &Game, source: CardId) -> Action {
    g.legal_actions()
        .into_iter()
        .find(|action| matches!(action,Action::ActivateMana{card,..} if *card==source))
        .expect("eligible mana activation")
}

#[test]
fn only_artifact_permanents_count_and_the_history_predates_the_cost_reducer() {
    let _rules = fixture();
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    let source = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let in_hand = put(&mut g, p, "Short Bow", Zone::Hand);
    act(&mut g, announce(in_hand, 2));
    pay_if_needed(&mut g);
    settle(&mut g);
    assert!(
        !g.state.players[p.index()]
            .turn_facts
            .artifact_activated_this_turn
    );
    let producer = put(&mut g, p, "Mazemind Tome", Zone::Battlefield);
    let before = g.snapshot();
    let action = mana_action(&g, producer);
    let revision = g.revision();
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let mut sibling = g.clone();
    sibling.apply_index(p, revision, index).unwrap();
    act(&mut g, action.clone());
    assert_eq!(g.snapshot(), sibling.snapshot());
    assert_eq!(g.object_view(producer).zone, Zone::Graveyard);
    assert!(
        g.state.players[p.index()]
            .turn_facts
            .artifact_activated_this_turn
    );
    assert!(
        !g.state.players[p.other().index()]
            .turn_facts
            .artifact_activated_this_turn
    );
    put(&mut g, p, "Doubling Season", Zone::Battlefield);
    reject(&mut g, announce(source, 0));
    sibling.restore(&before).unwrap();
    assert_eq!(
        sibling.apply_index(p, revision, index),
        Err(Error::StaleRevision)
    );
    put(&mut sibling, p, "Doubling Season", Zone::Battlefield);
    act(&mut sibling, announce(source, 0));
    pay_if_needed(&mut sibling);
    settle(&mut sibling);
    assert!(
        sibling.state.players[p.index()]
            .turn_facts
            .artifact_activated_this_turn
    );
    reject(&mut sibling, announce(source, 0));
}

#[test]
fn artifact_filters_use_the_first_activation_discount_only_once_before_payment() {
    let _rules = fixture();
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    put(&mut g, p, "Doubling Season", Zone::Battlefield);
    let source = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let white = put(&mut g, p, "Candy Trail", Zone::Battlefield);
    let red = put(&mut g, p, "Goldvein Pick", Zone::Battlefield);
    let spell = put(&mut g, p, "Lightning Helix", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: spell });
    let mut spell_branch = g.clone();
    spell_branch.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut spell_branch, Action::AnnounceCast { card: spell });
    for id in [white, red] {
        let action = mana_action(&spell_branch, id);
        act(&mut spell_branch, action);
    }
    assert_eq!(
        spell_branch.state.players[p.index()].mana,
        [1, 0, 0, 1, 0, 0]
    );
    act(&mut spell_branch, Action::AnnounceCast { card: spell });
    // Activating the producer first consumes the discount. The subsequent
    // nonmana activation must now pay the full two generic and white.
    reject(&mut g, announce(source, 1));
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut g, announce(source, 1));
    let action = mana_action(&g, white);
    act(&mut g, action);
    assert!(
        g.state.players[p.index()]
            .turn_facts
            .artifact_activated_this_turn
    );
    act(&mut g, announce(source, 1));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 21);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    reject(&mut g, announce(source, 0));
}

const SACRIFICE_OTHER: ActivationCost = ActivationCost {
    // The completed outlet cannot generate mana for the subsequent discount probe.
    tap: true,
    additional: Some(AdditionalCost {
        kind: EffectChoiceKind::Sacrifice,
        filter: SacrificeFilter {
            keywords: Keywords::NONE,
            source_only: false,
            kinds: 16 | 32,
            nonland: false,
            other: true,
            tokens: None,
            subtype: None,
            artifact_enchantment_or_token: false,
        },
    }),
    ..ActivationCost::ZERO
};
const OUTLET: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ability(
            SACRIFICE_OTHER,
            &[Instruction::GainLife(PlayerSet::Controller, 1)],
        ),
        ability(
            SACRIFICE_OTHER,
            &[Instruction::AddMana(ManaProduction::Fixed(WHITE))],
        ),
    ],
    ..CardRules::EMPTY
};
const PLAIN_CREATURE: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::AttachedCharacteristics(
            &AttachedCharacteristics {
                name: None,
                form: PermanentForm::Creature,
                creature_types: &[],
                colors: &[],
                base: None,
            },
        )],
    }],
    ..CardRules::EMPTY
};
#[test]
fn artifact_activation_uses_announcement_types_when_a_cost_removes_the_type_changing_permanent() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &OUTLET),
        (Card::from_name("Gingerbrute").unwrap(), &OUTLET),
        (Card::from_name("Pacifism").unwrap(), &PLAIN_CREATURE),
        (Card::from_name("Doubling Season").unwrap(), &REDUCER),
        (Card::from_name("Short Bow").unwrap(), &MACHINE),
    ]);
    let p = Player::P0;
    for began_as_artifact in [true, false] {
        for mana in [false, true] {
            let mut g = scenario(p);
            let name = if began_as_artifact {
                "Grizzly Bears"
            } else {
                "Gingerbrute"
            };
            let outlet = put(&mut g, p, name, Zone::Battlefield);
            let modifier = if began_as_artifact {
                put(&mut g, p, "Encroaching Mycosynth", Zone::Battlefield)
            } else {
                let aura = put(&mut g, p, "Pacifism", Zone::Hand);
                cast(&mut g, aura, Some(Target::Card(outlet)));
                settle(&mut g);
                aura
            };
            assert_eq!(g.object_view(outlet).kinds & 16 != 0, began_as_artifact);
            let foreign = put(&mut g, p.other(), "Swiftfoot Boots", Zone::Battlefield);
            let probe = put(&mut g, p, "Short Bow", Zone::Battlefield);
            let outer = put(&mut g, p, "Gingerbrute", Zone::Hand);
            g.state.players[p.index()].mana = [0; 6];
            let receipt = if mana {
                g.begin_combat_rollback(p);
                g.state.cast_rollback.take()
            } else {
                None
            };
            if mana {
                reject(&mut g, Action::AnnounceCast { card: outer });
                act(
                    &mut g,
                    Action::AnnounceMana {
                        card: outlet,
                        ability: 1,
                        counter_payment: Counters::default(),
                        production: WHITE,
                    },
                );
            } else {
                act(&mut g, announce(outlet, 0));
            }
            let rejected = Action::ChooseAdditionalCost {
                object: g.object_ref(foreign),
            };
            reject(&mut g, rejected);
            let saved = g.snapshot();
            let pick = Action::ChooseAdditionalCost {
                object: g.object_ref(modifier),
            };
            let idx = g.legal_actions().iter().position(|a| *a == pick).unwrap();
            let mut branch = g.clone();
            branch.apply_index(p, g.revision(), idx).unwrap();
            act(&mut g, pick);
            assert_eq!(branch.snapshot(), g.snapshot());
            if mana {
                g.state.cast_rollback = receipt;
                record_mana_receipt(&mut g, Action::PayCosts { payment: [0; 6] });
            } else {
                pay_if_needed(&mut g);
            }
            assert_eq!(g.object_view(modifier).zone, Zone::Graveyard);
            assert!(g.object_view(outlet).tapped);
            assert_eq!(g.object_view(outlet).kinds & 16 == 0, began_as_artifact);
            assert_eq!(
                g.state.players[p.index()]
                    .turn_facts
                    .artifact_activated_this_turn,
                began_as_artifact
            );
            if mana {
                for keep in [false, true] {
                    let mut rollback = g.clone();
                    rollback.finish_cast_rollback(false);
                    act(&mut rollback, Action::ChooseManaRollback { keep });
                    assert_eq!(
                        rollback.state.players[p.index()]
                            .turn_facts
                            .artifact_activated_this_turn,
                        keep && began_as_artifact
                    );
                    assert_eq!(rollback.object_view(modifier).zone == Zone::Graveyard, keep);
                    assert_eq!(rollback.object_view(outlet).tapped, keep);
                }
                g.state.cast_rollback = None;
                crate::support::announce(&mut g, outer, &[]);
            }
            settle(&mut g);
            put(&mut g, p, "Doubling Season", Zone::Battlefield);
            if began_as_artifact {
                reject(&mut g, announce(probe, 0));
            } else {
                act(&mut g, announce(probe, 0));
                pay_if_needed(&mut g);
                settle(&mut g);
            }
            branch.restore(&saved).unwrap();
            assert!(branch.on_battlefield(modifier));
            assert!(
                !branch.state.players[p.index()]
                    .turn_facts
                    .artifact_activated_this_turn
            );
        }
    }
}
