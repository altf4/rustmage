pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CreaturesEnterYouWithoutManaSpent,
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
