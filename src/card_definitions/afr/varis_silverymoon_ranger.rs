pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::REACH,
    triggers: &[
        TriggeredAbility::ward::<1>(),
        TriggeredAbility::untargeted(
            TriggerCondition::OncePerTurn(&TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::AnyOf(&[CastFilter::Creature, CastFilter::Planeswalker]),
                ordinal: None,
            }),
            &[Instruction::VentureIntoDungeon(&[
                Card::from_catalogue_id(8693),
                Card::from_catalogue_id(8694),
                Card::from_catalogue_id(8695),
            ])],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::DungeonCompleted,
            &[Instruction::create_tokens(Card::from_catalogue_id(5412), 1)],
        ),
    ],

    ..CardRules::EMPTY
};
