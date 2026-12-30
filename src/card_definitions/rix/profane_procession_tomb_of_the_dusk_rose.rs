// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras::TRANSFORMING,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(
            3,
            &[ChoiceColor::White, ChoiceColor::Black],
        )),
        one(TargetRule::CREATURE),
        &[
            Instruction::ExileTargetsLinkedToAbility(0),
            Instruction::IfAbilityLinkedExileCountAtLeast {
                link: 0,
                minimum: 3,
                skip: 1,
            },
            Instruction::TransformSource,
        ],
    )],
    ..CardRules::EMPTY
};
