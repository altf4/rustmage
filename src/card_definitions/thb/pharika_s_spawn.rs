pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersEscaped,
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::SacrificeCreaturesExceptSubtype("Gorgon"),
            players: PlayerSet::Opponent,
            filter: SacrificeFilter::CREATURE,
            amount: AmountValue::Fixed(1),
            optional_skip: None,
        }],
    )],
    extras: &CardExtras {
        escape_cost: Some((ManaCost::with_symbols(5, &[ChoiceColor::Black]), 3)),
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::IfEscaped {
                escaped: 2,
                otherwise: 0,
            },
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
