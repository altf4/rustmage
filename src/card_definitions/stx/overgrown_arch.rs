pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::DEFENDER,
    activated: &[
        ActivatedAbility::tap(&[Instruction::gain_life(1)]),
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(2)).with_self_sacrifice(),
            &[Instruction::Learn],
        ),
    ],
    ..CardRules::EMPTY
};
