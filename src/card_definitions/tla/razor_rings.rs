// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::AttackingOrBlocking,
        }),
        &[
            Instruction::DamageForExcess(AmountValue::Fixed(4)),
            Instruction::GainLife(PlayerSet::Controller, AmountValue::ExcessDamage),
        ],
    ),
    ..CardRules::EMPTY
};
