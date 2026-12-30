// Complete pinned Oracle and XMage front face.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_FIRST_MAIN,
        &[
            Instruction::may_pay(&[ResolutionCost::mana(ManaCost::GREEN)], 1),
            Instruction::TransformSource,
        ],
    )],
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::up_to(1, TargetRule::CREATURE),
            &[Instruction::GrantAllCreatureTypes(Subject::Targets)],
        ),
        ActivatedAbility::loyalty(
            1,
            one(TargetRule::CREATURE),
            &[Instruction::TargetStatsUntilNextTurn {
                power: -2,
                toughness: 0,
            }],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::TRANSFORMING
    },
    ..CardRules::EMPTY
};
