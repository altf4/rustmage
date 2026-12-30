pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DamageCannotBePreventedThisTurn],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::RED),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
