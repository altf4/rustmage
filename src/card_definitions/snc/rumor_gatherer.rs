pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
        &[
            Instruction::IfThisAbilityResolutionNumber { number: 2, skip: 2 },
            Instruction::draw(1),
            Instruction::Skip(1),
            Instruction::scry(1),
        ],
    )],
    ..CardRules::EMPTY
};
