pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_ENCHANTMENT_ENTERS,
        targets: one(TargetRule::OTHER_CREATURE),
        program: &[
            Instruction::may_if(OptionalCondition::SourceInZone(TargetZone::Battlefield), 1),
            Instruction::CopyTargetRetainingThisTrigger,
        ],
    }],
    ..CardRules::EMPTY
};
