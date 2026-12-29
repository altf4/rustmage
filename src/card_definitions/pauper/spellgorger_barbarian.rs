pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::DiscardRandom(PlayerSet::Controller, 1)]),
        TriggeredAbility::untargeted(TriggerCondition::SelfLeaves, &[Instruction::draw(1)]),
    ],
    ..CardRules::EMPTY
};
