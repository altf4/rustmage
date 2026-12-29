pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::ControlledLandManaTypes {
            gates_only: false,
            with_plus_one: None,
        },
    )])],
    ..CardRules::EMPTY
};
