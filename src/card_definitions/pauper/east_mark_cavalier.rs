pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SourceDealtDamageToCreature {
            any_subtype: &["Goblin", "Orc"],
        },
        &[Instruction::DestroyEventPermanent],
    )],
    ..CardRules::EMPTY
};
