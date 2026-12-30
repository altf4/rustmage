pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EACH_BEGINNING_OF_COMBAT,
        &[Instruction::DoublePlayerCreatureStats(
            PlayerSet::Controller,
        )],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificePermanents(2),
                filter: SacrificeFilter::OTHER_CREATURE,
            }),
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green; 2]))
        },
        &[
            Instruction::PhyrexianActivationCost(ChoiceColor::Green),
            Instruction::PhyrexianActivationCost(ChoiceColor::Green),
            Instruction::put_counters(Subject::Source, CounterKind::Indestructible, 1),
        ],
    )],
    ..CardRules::EMPTY
};
