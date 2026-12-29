pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::draw(3)]),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Any,
                ordinal: None,
            },
            &[Instruction::lose_life(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfTargeted {
                relation: CastRelation::Any,
                spells_only: false,
            },
            &[Instruction::SacrificeSource],
        ),
    ],
    ..CardRules::EMPTY
};
