pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Subtype("Elf"),
            ordinal: None,
        },
        &[Instruction::GrantCastSpellHaste, Instruction::draw(2)],
    )],
    deck_limit: None,
    ..CardRules::EMPTY
};
