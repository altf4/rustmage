pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    triggers: &[
        TriggeredAbility::PROWESS,
        TriggeredAbility::PROWESS,
        TriggeredAbility::untargeted(
            TriggerCondition::SelfTargeted {
                relation: CastRelation::Opponent,
                spells_only: false,
            },
            &[Instruction::draw(1)],
        ),
    ],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
