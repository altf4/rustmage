pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::any_color(2),
    )])],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
