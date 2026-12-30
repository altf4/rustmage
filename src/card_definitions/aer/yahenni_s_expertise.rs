// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grow_group(BattlefieldGroup::CREATURES, -3, -3),
            Instruction::CastHandFreeUpTo(AmountValue::Fixed(3)),
        ],
    ),
    ..CardRules::EMPTY
};
