pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::tap(&[
        Instruction::AddMana(ManaProduction::colorless(1)),
        Instruction::gain_life(1),
    ])],
    ..CardRules::EMPTY
};
