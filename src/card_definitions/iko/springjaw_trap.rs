pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(4)).with_self_sacrifice(),
        one(TargetRule::Any),
        &[Instruction::damage(3)],
    )],
    ..CardRules::EMPTY
};
