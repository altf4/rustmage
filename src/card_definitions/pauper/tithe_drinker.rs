pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: None,
        },
        &[
            Instruction::MayPayManaAlternatives {
                costs: &[
                    ManaCost::with_symbols(0, &[ChoiceColor::White]),
                    ManaCost::with_symbols(0, &[ChoiceColor::Black]),
                ],
                skip: 1,
            },
            Instruction::DrainOpponents(1),
        ],
    )],
    ..CardRules::EMPTY
};
