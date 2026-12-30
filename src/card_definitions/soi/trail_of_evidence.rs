pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            filter: CastFilter::InstantSorcery,
            relation: CastRelation::You,
            ordinal: None,
        },
        &[Instruction::investigate(Card::from_catalogue_id(5296), 1)],
    )],
    ..CardRules::EMPTY
};
