pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::draw(1), Instruction::discard(1)],
        ),
        ActivatedAbility::loyalty(
            1,
            one(TargetRule::CREATURE),
            &[
                Instruction::grow(Subject::Targets, 2, 0),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE),
                },
            ],
        ),
        ActivatedAbility::loyalty(
            -8,
            TargetPlan::NONE,
            &[
                Instruction::DrawRemembered(AmountValue::Fixed(4)),
                // The reflexive trigger requires at least four actual draws.
                Instruction::IfRememberedDrawsBelow {
                    minimum: 4,
                    skip: 1,
                },
                Instruction::Reflexive { ability: 0 },
            ],
        ),
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: one(TargetRule::Any),
        program: &[Instruction::damage_amount(AmountValue::Stat(
            StatValue::ControllerHandSize,
        ))],
    }],
    ..CardRules::EMPTY
};
