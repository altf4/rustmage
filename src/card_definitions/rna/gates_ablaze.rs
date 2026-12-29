// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::damage_group(
            BattlefieldGroup::CREATURES,
            AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Gate"),
                ..CountFilter::controlled(LAND_KIND)
            })),
        )],
    ),

    ..CardRules::EMPTY
};
