// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: usize::MAX,
        }),
        &[Instruction::DamageDivided {
            total: AmountValue::GreatestCreaturePower(CreatureFilter::YOURS),
            remember_creatures: false,
        }],
    ),
    ..CardRules::EMPTY
};
