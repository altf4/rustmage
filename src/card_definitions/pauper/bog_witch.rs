pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::mana_and_tap(ManaCost::BLACK)
        },
        &[Instruction::AddMana(ManaProduction::colored(
            ChoiceColor::Black,
            3,
        ))],
    )],
    ..CardRules::EMPTY
};
