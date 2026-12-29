pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(4))
        },
        &[Instruction::PutHandFiltered {
            filter: SearchFilter::Historic,
            skip: 0,
        }],
    )],
    ..CardRules::EMPTY
};
