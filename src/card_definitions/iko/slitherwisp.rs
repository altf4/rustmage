pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::HasAnyKeyword(Keywords::FLASH),
            ordinal: None,
        },
        &[
            Instruction::draw(1),
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1)),
        ],
    )],
    ..CardRules::EMPTY
};
