// Direct typed behavior from the pinned Oracle and XMage sources.
const FOOD_COST: ActivationCost = ActivationCost {
    tap: true,
    sacrifice: true,
    ..ActivationCost::mana(generic(2))
};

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
        ActivatedAbility::untargeted(FOOD_COST, &[Instruction::gain_life(3)]),
        ActivatedAbility::battlefield(
            FOOD_COST,
            one(TargetRule::OPPONENT),
            &[Instruction::LoseLife(
                PlayerSet::Targeted,
                AmountValue::Fixed(3),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
