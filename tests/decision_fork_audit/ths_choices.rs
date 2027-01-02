//! Resolve copies and private placement through the normal action and reconstruction paths.
use super::*;
use rustmage_core::cards::authored::one;

#[test]
fn targeted_spells_controller_owns_the_retarget_decision() {
    const COPY: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::spell(INSTANT_OR_SORCERY)),
            &[Instruction::TargetControllerCopiesSpell { group: 0 }],
        ),
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Shock"])
        .other(&[STARTER, "Opt"])
        .rules("Opt", &COPY)
        .start(&mut audit);
    t.cast("Shock", Some(Target::Player(P1)));
    t.act(Action::Pass);
    t.pick(|a| matches!(a, Action::ActivateMana { .. }));
    t.cast("Opt", Some(Target::Spell(t.id("Shock"))));
    t.pass();
    assert_eq!(t.game().actor(), Some(P0));
    t.act(Action::SetStackTarget {
        index: 0,
        target: Target::Player(P0),
    });
    t.act(Action::FinishStackTargets);
    assert_eq!(t.game().state.stack[1].controller, P0);
    t.pass();
    t.pass();
    assert_eq!(t.game().state.players[0].life, 18);
    assert_eq!(t.game().state.players[1].life, 18);
    audit.check(&[K::Retarget]);
}

#[test]
fn private_bottom_order_survives_a_fork_between_picks() {
    const SETUP: CardRules = spell(&[Instruction::mill(PlayerSet::Controller, 2)]);
    const ORDER: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::up_to(4, TargetRule::in_your_graveyard(0)),
            &[
                Instruction::PutOwnGraveyardTargetsOnBottom,
                Instruction::draw(4),
            ],
        ),
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Opt", "Shock"])
        .top(&["Bear Cub", "Grizzly Bears"])
        .rules("Opt", &SETUP)
        .rules("Shock", &ORDER)
        .start(&mut audit);
    t.resolve("Opt");
    t.announce("Shock");
    t.target_card("Bear Cub");
    t.target_card("Grizzly Bears");
    t.finish_payment();
    t.pass();
    let cub = t.id("Bear Cub");
    for name in ["Grizzly Bears", "Bear Cub"] {
        assert!(t.game().observe(P1).effect_choice.is_none());
        t.act(Action::ChooseEffectObject {
            object: t.game().object_ref(t.id(name)),
        });
    }
    assert_eq!(t.game().object_view(t.id("Grizzly Bears")).zone, Zone::Hand);
    assert_eq!(t.game().object_view(cub).zone, Zone::Library);
    audit.check(&[K::EffectChoice]);
}

#[test]
fn reconstruct_after_two_hidden_exiles_and_reveal_both_after_sacrifice() {
    const SOURCE: CardRules = CardRules {
        activated: &[
            ability(&[Instruction::ExileLibraryTopLinkedFaceDown {
                player: PlayerSet::Each,
                amount: 1,
            }]),
            ActivatedAbility {
                cost: ActivationCost::ZERO.with_self_sacrifice(),
                ..ability(&[
                    Instruction::RevealLinkedExile,
                    Instruction::ReturnLinkedExileToBattlefield,
                ])
            },
        ],
        ..opener(2, 3)
    };
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Hill Giant"])
        .rules("Hill Giant", &SOURCE)
        .top(&["Bear Cub"])
        .other_top(&["Divination"])
        .start(&mut audit);
    t.announce_ability("Hill Giant", 0);
    t.finish_payment();
    t.pass();
    for viewer in [P0, P1] {
        assert_eq!(t.game().observe(viewer).face_down_exile_links.len(), 2);
    }
    t.announce_ability("Hill Giant", 1);
    t.finish_payment();
    t.pass();
    assert_eq!(
        t.game().object_view(t.id("Bear Cub")).zone,
        Zone::Battlefield
    );
    assert_eq!(t.game().object_view(t.id("Divination")).zone, Zone::Exile);
    for viewer in [P0, P1] {
        assert!(t.game().observe(viewer).face_down_exile_links.is_empty());
    }
    audit.check(&[K::Priority]);
}

#[test]
fn last_loyalty_activation_reconstructs_the_value_and_the_linked_choice() {
    const WALKER: CardRules = CardRules {
        effect: Effect::Permanent,
        extras: &CardExtras {
            starting_loyalty: 2,
            ..CardExtras::EMPTY
        },
        activated: &[ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::Loyalty,
                },
                Instruction::ExileOpposingHandAndGraveyardLinked,
                Instruction::ReturnLinkedCreatureAtLoyaltyX(&["Nightmare"]),
            ],
        )],
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    let name = "Sorin, Vampire Lord";
    let mut t = Deal::new(&[name])
        .rules(name, &WALKER)
        .other(&["Bear Cub", "Grizzly Bears", "Hill Giant"])
        .start(&mut audit);
    t.resolve(name);
    t.announce_ability(name, 0);
    t.act(Action::ChooseSourceCounterAmount { amount: 2 });
    t.finish_payment();
    t.pass();
    let bear = t.id("Bear Cub");
    t.act(Action::ChooseLinkedExile {
        object: t.game().object_ref(bear),
    });
    assert_eq!(t.game().object_view(bear).controller, P0);
    assert!(t.game().has_subtype(bear, "Nightmare"));
    audit.check(&[K::LinkedExile]);
}

#[test]
fn subset_and_early_finish_reconstruct_after_a_public_exile_pick() {
    const BATCH: CardRules = spell(&[
        Instruction::ExileTopLibrary {
            players: PlayerSet::Controller,
            amount: AmountValue::Fixed(4),
            result: LibraryExile::Remember,
        },
        Instruction::ChooseObjects {
            kind: EffectChoiceKind::DeployAnyRememberedExiles {
                kinds: CREATURE_KIND | LAND_KIND,
            },
            players: PlayerSet::Controller,
            filter: SacrificeFilter::ANY,
            amount: AmountValue::Fixed(0),
            optional_skip: None,
        },
    ]);
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Opt"])
        .rules("Opt", &BATCH)
        .top(&["Bear Cub", "Mountain", "Shock", "Hill Giant"])
        .start(&mut audit);
    t.resolve("Opt");
    for name in ["Bear Cub", "Mountain"] {
        t.act(Action::ChooseEffectObject {
            object: t.game().object_ref(t.id(name)),
        });
    }
    t.act(Action::FinishEffectChoice);
    for name in ["Bear Cub", "Mountain"] {
        assert_eq!(t.game().object_view(t.id(name)).zone, Zone::Battlefield);
    }
    assert_eq!(t.game().object_view(t.id("Hill Giant")).zone, Zone::Exile);
    audit.check(&[K::EffectChoice]);
}
