use super::*;
use Instruction::*;

const fn enters(program: &'static [Instruction]) -> TriggeredAbility {
    TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program,
    }
}

pub(super) fn exercise(audit: &mut Audit) {
    {
        let mut t = Deal::new(&["Unlucky Witness", "Shock"])
            .top(&["Basilica Stalker", "Bear Cub"])
            .start(audit);
        t.resolve("Unlucky Witness");
        t.cast("Shock", Some(t.target("Unlucky Witness")));
        t.pass();
        t.pass();
        t.pick(|a| {
            matches!(
                a,
                Action::AnnounceExileAllowanceAlternative {
                    method: CastMethod::Disguise,
                    ..
                }
            )
        });
        t.finish_payment();
        t.pass();
    }

    // Select from the source's actual links under each linked-exile rule.
    macro_rules! linked {
        ($effect:expr) => {{
            const SOURCE: CardRules = CardRules {
                effect: Effect::Creature(2, 3),
                triggers: &[enters(&[ExileControllerLibraryTopLinked(2), $effect])],
                ..CardRules::EMPTY
            };
            let mut t = Deal::new(&["Hill Giant"])
                .top(&["Grizzly Bears", "Bear Cub"])
                .rules("Hill Giant", &SOURCE)
                .start(audit);
            t.resolve("Hill Giant");
            t.pass();
            t.pick(|a| matches!(a, Action::ChooseLinkedExile { .. }));
        }};
    }
    linked!(ChooseLinkedCreatureReturn);
    linked!(ChooseLinkedCreatureReturnWithCounters(1));
    linked!(ChooseLinkedCreatureAbilities);
    linked!(AssimilateLinkedExileOrExileTarget);
    linked!(CopyLinkedExiledAsMutant);
    linked!(MayCopyLinkedExiledCreatureUntilEndOfTurn);
    // The Witness allowance and the choice of face must survive reconstruction.
    let mut t = Deal::new(&["Unlucky Witness", "Shock"])
        .top(&["Kazandu Mammoth // Kazandu Valley", "Bear Cub"])
        .start(audit);
    t.resolve("Unlucky Witness");
    t.cast("Shock", Some(t.target("Unlucky Witness")));
    t.pass();
    t.pass();
    t.pick(|a| matches!(a, Action::PlayPermittedLandBack { .. }));
    drop(t);

    copy_by_value(audit);
    attachment(audit);
    blind(audit);
}

fn attachment(audit: &mut Audit) {
    const BOW: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[
            enters(&[
                Mill(PlayerSet::Controller, MillAmount::Fixed(2)),
                ExileGraveyardCreaturesUntilSourceLeaves {
                    maximum_mana_value: 4,
                },
            ]),
            TriggeredAbility {
                condition: TriggerCondition::SelfBecomesAttachedToCreature,
                targets: TargetPlan::NONE,
                program: &[CopyUntilDetachedFromLinkedExile],
            },
        ],
        activated: &[ActivatedAbility {
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
            ..ability(&[AttachSource])
        }],
        extras: &CardExtras {
            equipment: Some(EquipmentSpec {
                stats: Stats {
                    power: 0,
                    toughness: 0,
                },
                keywords: Keywords::NONE,
            }),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Short Bow", "Grizzly Bears"])
        .top(&["Bear Cub", "Hill Giant"])
        .rules("Short Bow", &BOW)
        .start(audit);
    t.resolve("Grizzly Bears");
    t.resolve("Short Bow");
    t.pass();
    t.activate("Short Bow", 0);
    t.pass();
    t.pass();
    t.first(K::LinkedExile);
}

fn blind(audit: &mut Audit) {
    const GRANT: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::PlayLinkedExileFreeOnceOnOwnTurn],
        }],
        triggers: &[enters(&[ExileControllerLibraryTopLinkedFaceDown(1)])],
        ..CardRules::EMPTY
    };
    for top in ["Forest", "Bear Cub"] {
        let mut t = Deal::new(&["Short Bow"])
            .top(&[top])
            .rules("Short Bow", &GRANT)
            .start(audit);
        t.resolve("Short Bow");
        t.pass();
        t.pick(|a| matches!(a, Action::AttemptHiddenLinkedPlay { .. }));
        t.first(K::RevealedLinkedPlay);
    }
}

fn copy_by_value(audit: &mut Audit) {
    const SOURCE: CardRules = CardRules {
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                mana_component: true,
                ..ActivationCost::ZERO
            },
            ..ability(&[
                ActivationXWithMinimum {
                    minimum: 1,
                    symbols: 1,
                },
                ExileControllerLibraryTopLinked(2),
                CopyLinkedExiledCreatureAtChosenX,
            ])
        }],
        ..opener(2, 3)
    };
    let mut t = Deal::new(&["Hill Giant"])
        .top(&["Grizzly Bears", "Bear Cub"])
        .rules("Hill Giant", &SOURCE)
        .start(audit);
    t.announce_ability("Hill Giant", 0);
    t.act(Action::ChooseX { value: 2 });
    t.finish_payment();
    t.pass();
    t.first(K::LinkedExile);
}
