pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(ActivationCost::loyalty(-1), &[Instruction::surveil(1)])
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(ActivationCost::loyalty(-3), &[Instruction::draw(1)])
        },
    ],
    deck_limit: None,
    ..CardRules::EMPTY
};
