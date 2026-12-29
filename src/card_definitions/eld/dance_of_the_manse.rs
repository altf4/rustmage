pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            usize::MAX,
            TargetRule::ManaValueAtMost {
                base: &TargetRule::Union(&[
                    TargetRule::in_your_graveyard(ARTIFACT_KIND),
                    TargetRule::Filtered {
                        base: &TargetRule::in_your_graveyard(ENCHANTMENT_KIND),
                        predicate: &TargetPredicate::WithoutSubtype("Aura"),
                    },
                ]),
                amount: AmountValue::ChosenX,
                maximum: None,
            },
        ),
        &[
            Instruction::UpToTargets(AmountValue::ChosenX),
            Instruction::IfAmountAtLeast {
                value: AmountValue::ChosenX,
                minimum: 6,
                skip: 2,
            },
            Instruction::ReturnGraveyardTargetsAnimated {
                animation: &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Unchanged,
                    base: Some((4, 4)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::Permanent,
                },
                x_counters: None,
            },
            Instruction::Skip(1),
            Instruction::return_targets(ReturnSpec::OWNER),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
