pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        snow: true,
        activation_snow_costs: &[(1, 1)],
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::CREATURE),
            &[Instruction::prevent_blocking(Subject::Targets)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::ZERO),
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::HASTE,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
