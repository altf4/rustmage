pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::attack_with(1, AttackerFilter::Any),
        &[Instruction::GrowDeclaredAttackers {
            power: 0,
            toughness: 0,
            keywords: Keywords::INDESTRUCTIBLE,
        }],
    )],
    ..CardRules::EMPTY
};
