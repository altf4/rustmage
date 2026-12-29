// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &Instruction::may_discard_to_draw(1, 1),
    )],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::ZERO)
            },
            one(TargetRule::ManaValueExactly {
                base: &TargetRule::Filtered {
                    base: &TargetRule::in_your_graveyard(0),
                    predicate: &TargetPredicate::Subtype("Saga"),
                },
                amount: AmountValue::ChosenX,
                value: None,
            }),
            &[
                Instruction::ActivationX,
                Instruction::CaptureEntryResult,
                Instruction::return_targets(
                    ReturnSpec::YOUR_CONTROL.with_counter(CounterKind::Finality, 1),
                ),
                Instruction::GrantEntryResultKeywords {
                    keywords: Keywords::HASTE,
                    permanent: false,
                },
            ],
        )
    }],
    ..CardRules::EMPTY
};
