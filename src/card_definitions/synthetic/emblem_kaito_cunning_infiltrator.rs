pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    deck_limit: None,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::Any,
            filter: CastFilter::Any,
            ordinal: None,
        },
        &[Instruction::create_tokens(Card::KaitoNinjaToken, 1)],
    )],
    ..CardRules::EMPTY
};
