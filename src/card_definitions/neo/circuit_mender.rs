pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::gain_life(2)]),
        TriggeredAbility::untargeted(TriggerCondition::SelfLeaves, &[Instruction::draw(1)]),
    ],
    ..CardRules::EMPTY
};
