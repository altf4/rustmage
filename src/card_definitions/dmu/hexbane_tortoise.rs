pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility::ward::<2>(),
        TriggeredAbility::untargeted(
            TriggerCondition::EnlistBonus,
            &[Instruction::ResolveEnlistBonus],
        ),
    ],
    ..CardRules::EMPTY
};
