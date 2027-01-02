pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(2)),
        &[
            Instruction::gain_life(5),
            Instruction::ShuffleSourceAndControllerGraveyard,
        ],
    )],
    ..CardRules::EMPTY
};
