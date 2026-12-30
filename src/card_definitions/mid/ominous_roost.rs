pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(8110), 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::CastFromOwnGraveyard(&TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Any,
                ordinal: None,
            }),
            &[Instruction::create_tokens(Card(8110), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
