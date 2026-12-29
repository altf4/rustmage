pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            &[
                Instruction::ChooseCardName { nonland: false },
                Instruction::RevealTopIfChosenName { skip: 2 },
                Instruction::SacrificeSource,
                Instruction::draw(3),
            ],
        )
    }],
    ..CardRules::EMPTY
};
