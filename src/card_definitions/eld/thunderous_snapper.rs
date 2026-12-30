pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::Blue,
                    ChoiceColor::Blue,
                    ChoiceColor::Blue,
                    ChoiceColor::Green,
                ],
            ),
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::Blue,
                    ChoiceColor::Blue,
                    ChoiceColor::Green,
                    ChoiceColor::Green,
                ],
            ),
            ManaCost::with_symbols(
                0,
                &[
                    ChoiceColor::Blue,
                    ChoiceColor::Green,
                    ChoiceColor::Green,
                    ChoiceColor::Green,
                ],
            ),
            ManaCost::with_symbols(0, &[ChoiceColor::Green; 4]),
        ],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::ManaValueMinimum {
                filter: &CastFilter::Any,
                minimum: 5,
            },
            ordinal: None,
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
