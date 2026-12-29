pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Discarded {
            relation: CastRelation::You,
            one_or_more: false,
        },
        &[Instruction::scry(1)],
    )],
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        0,
        &[ChoiceColor::Blue],
    ))],
    ..CardRules::EMPTY
};
