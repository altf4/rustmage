pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(3)).with_self_sacrifice(),
        &[Instruction::AddMana(ManaProduction::colored(
            ChoiceColor::Red,
            3,
        ))],
    )],
    ..CardRules::EMPTY
};
