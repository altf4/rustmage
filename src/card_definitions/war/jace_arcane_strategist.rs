pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CardDrawn {
            relation: CastRelation::You,
            ordinal: Some(2),
        },
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    }],
    activated: &[
        ActivatedAbility::loyalty(1, TargetPlan::NONE, &[Instruction::draw(1)]),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::ControlledCreaturesCannotBeBlockedThisTurn(
                PlayerSet::Controller,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
