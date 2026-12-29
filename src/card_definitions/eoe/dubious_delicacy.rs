const FOOD_COST: ActivationCost = ActivationCost {
    tap: true,
    sacrifice: true,
    ..ActivationCost::mana(generic(2))
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, TargetRule::CREATURE),
        program: &[Instruction::grow(Subject::Targets, -3, -3)],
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
