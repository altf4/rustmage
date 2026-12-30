// Direct typed behavior from the pinned Oracle and XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::GainControlUntilEndTurn,
            Instruction::Untap(Subject::Targets),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
        ],
    }],
    activated: &[
        ActivatedAbility::FOOD,
        ActivatedAbility::battlefield(
            ActivatedAbility::FOOD.cost,
            one(TargetRule::OPPONENT),
            &[Instruction::LoseLife(
                PlayerSet::Targeted,
                AmountValue::Fixed(3),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
