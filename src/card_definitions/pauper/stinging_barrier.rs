pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::BLUE),
        one(TargetRule::Any),
        &[Instruction::damage(1)],
    )],
    ..CardRules::EMPTY
};
