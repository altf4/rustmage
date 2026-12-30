pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksOrBlocks,
        &[Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::GreatestCreaturePowerOrToughness(CreatureFilter::OTHER_YOURS),
            power: 1,
            toughness: 1,
        }],
    )],
    ..CardRules::EMPTY
};
