pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            filter: CastFilter::Noncreature,
            relation: CastRelation::Opponent,
            ordinal: None,
        },
        &[
            Instruction::LoseLife(PlayerSet::CastingPlayer, AmountValue::Fixed(2)),
            Instruction::gain_life(2),
        ],
    )],
    ..CardRules::EMPTY
};
