pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::PROTECTION_PLANESWALKERS,
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::DISCARD),
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana(generic(1)),
            one(TargetRule::PLANESWALKER),
            &[Instruction::damage(1)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(3)),
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::INDESTRUCTIBLE,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
