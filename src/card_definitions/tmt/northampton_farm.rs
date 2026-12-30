// Direct typed behavior from full pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(1)),
            one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::OwnedByController,
            }),
            &[Instruction::EXILE_LINKED],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(2)).with_self_sacrifice(),
            &[
                Instruction::ChooseLinkedCreatureReturn,
                Instruction::ReturnOtherLinkedExileToHand,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
