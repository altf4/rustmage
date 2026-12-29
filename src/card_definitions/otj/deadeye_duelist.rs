pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(1)),
        one(TargetRule::OPPONENT),
        &[Instruction::damage(1)],
    )],
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};
