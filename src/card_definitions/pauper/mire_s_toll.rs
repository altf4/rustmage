pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::RevealTargetHandSubsetDiscard(
            AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Swamp"),
                ..CountFilter::controlled(LAND_KIND)
            })),
        )],
    ),
    ..CardRules::EMPTY
};
