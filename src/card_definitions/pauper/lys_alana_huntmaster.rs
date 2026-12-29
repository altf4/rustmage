pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Subtype("Elf"),
            ordinal: None,
        },
        &[
            Instruction::may(1),
            Instruction::create_tokens(Card(5310), 1),
        ],
    )],
    ..CardRules::EMPTY
};
