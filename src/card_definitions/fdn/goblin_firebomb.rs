pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(7)).with_self_sacrifice(),
        one(TargetRule::PERMANENT),
        &[Instruction::DESTROY],
    )],
    keywords: Keywords::FLASH,
    ..CardRules::EMPTY
};
