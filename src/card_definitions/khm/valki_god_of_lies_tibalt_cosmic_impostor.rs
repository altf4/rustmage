pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::RevealOpponentHandExileUntilSourceLeaves {
            kinds: CREATURE_KIND,
        },
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::ZERO),
        &[
            Instruction::ActivationX,
            Instruction::CopyLinkedExiledCreatureAtChosenX,
        ],
    )],
    ..CardRules::EMPTY
};
