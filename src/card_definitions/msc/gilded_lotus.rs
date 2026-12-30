pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::any_color(3),
    )])],
    ..CardRules::EMPTY
};
