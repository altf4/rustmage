const MERFOLK: Card = Card::from_catalogue_id(5576);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Subtype("Merfolk"),
            ordinal: None,
        },
        &[Instruction::create_tokens(MERFOLK, 1)],
    )],
    ..CardRules::EMPTY
};
