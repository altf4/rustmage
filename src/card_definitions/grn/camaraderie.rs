// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::RememberCount(AmountValue::Stat(StatValue::Count(
                CountFilter::controlled(CREATURE_KIND),
            ))),
            Instruction::GainLife(PlayerSet::Controller, AmountValue::RememberedCount),
            Instruction::Draw(PlayerSet::Controller, AmountValue::RememberedCount),
            Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 1, 1),
        ],
    ),
    ..CardRules::EMPTY
};
