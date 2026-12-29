// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(2))
            },
            one(TargetRule::Filtered {
                base: &TargetRule::your_permanent(ENCHANTMENT_KIND),
                predicate: &TargetPredicate::NoOtherControlledSameName { tokens_only: false },
            }),
            &[
                Instruction::CreateNonlegendaryCopyRecordAura(Subject::Targets),
                Instruction::IfAmountAtLeast {
                    value: AmountValue::MovedCount,
                    minimum: 1,
                    skip: 2,
                },
                Instruction::Untap(Subject::Source),
                Instruction::scry(2),
            ],
        )
    }],
    ..CardRules::EMPTY
};
