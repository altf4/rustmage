pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::ENCHANTMENT), &[Instruction::DESTROY]),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Madness,
        &[Instruction::OfferMadnessCast(ManaCost::WHITE)],
    )],
    ..CardRules::EMPTY
};
