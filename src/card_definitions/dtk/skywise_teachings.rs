pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost::with_symbols(
                    1,
                    &[ChoiceColor::Blue],
                ))],
                1,
            ),
            Instruction::create_tokens(Card::from_catalogue_id(15267), 1),
        ],
    )],
    ..CardRules::EMPTY
};
