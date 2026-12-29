pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesTapped,
        &[Instruction::discard_up_to_draw(1)],
    )],
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};
