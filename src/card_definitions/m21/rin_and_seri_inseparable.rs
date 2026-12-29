const fn controlled_subtype(subtype: &'static str) -> AmountValue {
    AmountValue::Stat(StatValue::Count(CountFilter {
        subtype: Some(subtype),
        ..CountFilter::controlled(0)
    }))
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Subtype("Dog"),
                ordinal: None,
            },
            &[Instruction::create_tokens(Card(9845), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Subtype("Cat"),
                ordinal: None,
            },
            &[Instruction::create_tokens(Card(5256), 1)],
        ),
    ],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(
                0,
                &[ChoiceColor::White, ChoiceColor::Red, ChoiceColor::Green],
            ))
        },
        one(TargetRule::Any),
        &[
            Instruction::damage_amount(controlled_subtype("Dog")),
            Instruction::GainLife(PlayerSet::Controller, controlled_subtype("Cat")),
        ],
    )],
    ..CardRules::EMPTY
};
