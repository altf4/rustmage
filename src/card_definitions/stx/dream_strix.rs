pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfTargeted {
                relation: CastRelation::Any,
                spells_only: true,
            },
            &[Instruction::SacrificeSource],
        ),
        TriggeredAbility::dies(&[Instruction::Learn]),
    ],
    ..CardRules::EMPTY
};
