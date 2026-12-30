pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::Any,
            filter: CastFilter::FirstMulticolored,
            ordinal: None,
        },
        &[Instruction::Draw(
            PlayerSet::OtherThanCastingPlayer,
            AmountValue::Fixed(1),
        )],
    )],
    ..CardRules::EMPTY
};
