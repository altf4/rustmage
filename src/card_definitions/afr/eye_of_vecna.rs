pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::draw(1), Instruction::lose_life(2)]),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[
                Instruction::MayPayMana {
                    cost: generic(2),
                    skip: 2,
                },
                Instruction::draw(1),
                Instruction::lose_life(2),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
