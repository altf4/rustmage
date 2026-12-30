pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::OPPOSING_CREATURE)),
        &[Instruction::PermanentsDealPowerDamage {
            filters: &[
                BattlefieldFilter {
                    subtype: Some("Wolf"),
                    ..BattlefieldFilter::YOUR_CREATURE
                },
                BattlefieldFilter {
                    subtype: Some("Werewolf"),
                    ..BattlefieldFilter::YOUR_CREATURE
                },
            ],
            exclude_source: false,
        }],
    ),
    ..CardRules::EMPTY
};
