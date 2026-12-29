// Complete pinned Oracle and XMage front face.
const fn loyalty(n: i32) -> ActivationCost {
    ActivationCost {
        colored: [0; 6],
        generic: 0,
        alternatives: &[],
        additional: None,
        mana_component: false,
        tap: false,
        sacrifice: false,
        exile_self: false,
        discard: false,
        life: 0,
        remove: None,
        loyalty: Some(n),
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_FIRST_MAIN,
        &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost::with_symbols(
                    0,
                    &[ChoiceColor::Green],
                ))],
                1,
            ),
            Instruction::TransformSource,
        ],
    )],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                loyalty(2),
                TargetPlan::up_to(1, TargetRule::CREATURE),
                &[Instruction::GrantAllCreatureTypes(Subject::Targets)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                loyalty(1),
                one(TargetRule::CREATURE),
                &[Instruction::TargetStatsUntilNextTurn {
                    power: -2,
                    toughness: 0,
                }],
            )
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
