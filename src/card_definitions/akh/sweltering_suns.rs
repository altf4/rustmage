// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::damage_group(
            BattlefieldGroup::CREATURES,
            AmountValue::Fixed(3),
        )],
    ),
    activated: &[ActivatedAbility::cycling(generic(3))],
    ..CardRules::EMPTY
};
