pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::WHITE],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            alternatives: &[ManaCost::WHITE],
            sacrifice: true,
            ..ActivationCost::mana_and_tap(ManaCost::GREEN)
        },
        one(TargetRule::ENCHANTMENT),
        &[Instruction::DESTROY],
    )],
    ..CardRules::EMPTY
};
