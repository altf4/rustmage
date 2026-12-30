pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::ZERO.with_self_sacrifice(),
        &[Instruction::AddMana(ManaProduction::colored(
            ChoiceColor::Black,
            2,
        ))],
    )],
    ..CardRules::EMPTY
};
