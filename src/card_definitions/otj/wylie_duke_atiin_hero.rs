pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesTapped,
        &[Instruction::gain_life(1), Instruction::draw(1)],
    )],
    keywords: Keywords::VIGILANCE,
    ..CardRules::EMPTY
};
