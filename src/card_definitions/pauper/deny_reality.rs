pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::PERMANENT), &[Instruction::RETURN_TO_HAND]),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfCast,
        &[Instruction::Cascade],
    )],
    ..CardRules::EMPTY
};
