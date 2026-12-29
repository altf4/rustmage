pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(4))
            },
            &[
                Instruction::TapCreaturesForActivationMana,
                Instruction::draw(1),
            ],
        )
    }],
    ..CardRules::EMPTY
};
