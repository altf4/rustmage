pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(8)),
        one(TargetRule::Any),
        &[Instruction::damage(3)],
    )],
    ..CardRules::EMPTY
};
