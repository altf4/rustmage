pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesBlockedByCreatureWithColor(ChoiceColor::Green),
        &[Instruction::DestroyPermanent {
            subject: Subject::Event,
            regenerate: false,
        }],
    )],
    ..CardRules::EMPTY
};
