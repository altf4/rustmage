pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card::from_catalogue_id(10344),
        1,
    )])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::Sacrifice,
                    any: &[CostMatch::OtherKinds(CREATURE_KIND)],
                },
                filter: SacrificeFilter::OTHER_CREATURE,
            }),
            ..ActivationCost::ZERO
        },
        &[Instruction::scry(1)],
    )],
    extras: &CardExtras {
        escape_cost: Some((ManaCost::with_symbols(3, &[ChoiceColor::Black; 2]), 4)),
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
