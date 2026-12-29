// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::ExileGraveyardCardsOfKindsThenSkip {
                kinds: CREATURE_KIND,
                amount: 1,
                skip: 2,
            },
            Instruction::SacrificeSource,
            Instruction::Skip(1),
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::Discard,
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::mana(ManaCost::with_symbols(
                0,
                &[ChoiceColor::Black, ChoiceColor::Green],
            ))
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
