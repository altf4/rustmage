pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::DamageWithController {
            damage: 5,
            controller_damage: AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Equipment"),
                ..CountFilter::controlled(ARTIFACT_KIND)
            })),
        }],
    ),
    ..CardRules::EMPTY
};
