pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(3)).with_self_sacrifice(),
        one(TargetRule::CREATURE),
        &[Instruction::damage(3)],
    )],
    keywords: Keywords::FLASH,
    ..CardRules::EMPTY
};
