// Direct typed behavior from full pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::OwnedByController,
            }),
            &[Instruction::EXILE_LINKED],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(2))
            },
            &[
                Instruction::ChooseLinkedCreatureReturn,
                Instruction::ReturnOtherLinkedExileToHand,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
