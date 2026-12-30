// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
        &[Instruction::DamageDivided {
            total: AmountValue::GreatestCreaturePower(CreatureFilter::YOURS),
            remember_creatures: false,
        }],
    ),
    ..CardRules::EMPTY
};
