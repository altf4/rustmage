pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesTapped,
        &Instruction::may_discard_to_draw(1, 1),
    )],
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};
