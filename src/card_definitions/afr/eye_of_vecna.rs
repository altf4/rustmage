pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::draw(1), Instruction::lose_life(2)]),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[
                Instruction::may_pay(&[ResolutionCost::mana(generic(2))], 2),
                Instruction::draw(1),
                Instruction::lose_life(2),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
