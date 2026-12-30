pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileOwnedControlledPermanentsRemember,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    other: true,
                    nonland: true,
                    ..SacrificeFilter::ANY
                },
                amount: AmountValue::Fixed(0),
                optional_skip: None,
            },
            Instruction::ScheduleStepWithExiledResult {
                step: TriggerStep::End,
                relation: CastRelation::Any,
                ability: 1,
            },
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ReturnDelayedExiledPermanentsToOwners],
        ),
    ],
    extras: &CardExtras {
        companion: Some(CompanionCondition::MinimumExtraCards(20)),
        cost_alternatives: &[
            ManaCost::with_symbols(3, &[ChoiceColor::White, ChoiceColor::Blue]),
            ManaCost::with_symbols(3, &[ChoiceColor::White; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
