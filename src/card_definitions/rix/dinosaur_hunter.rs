pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SourceDealtDamageToCreature {
            any_subtype: &["Dinosaur"],
        },
        &[Instruction::DestroyEventPermanent],
    )],
    ..CardRules::EMPTY
};
