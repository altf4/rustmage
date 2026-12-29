pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Sacrificed {
            filter: SacrificeFilter::OTHER_CREATURE,
            own_turn: false,
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
            ..ActivationCost::mana(ManaCost::with_symbols(
                0,
                &[ChoiceColor::Black, ChoiceColor::Red],
            ))
        },
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::MENACE,
        }],
    )],
    ..CardRules::EMPTY
};
