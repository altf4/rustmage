pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::DEFENDER,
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
