pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(ManaCost::GREEN),
        &[Instruction::AddMana(ManaProduction::colored(
            ChoiceColor::Red,
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
