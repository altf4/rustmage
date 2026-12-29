pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Deal 3 damage to each creature and planeswalker",
            targets: TargetPlan::NONE,
            program: &[Instruction::damage_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter::CREATURE_OR_PLANESWALKER]),
                AmountValue::Fixed(3),
            )],
        },
        SpellMode {
            text: "Destroy artifacts with mana value 3 or less",
            targets: TargetPlan::NONE,
            program: &[Instruction::affect_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    max_mana: 3,
                    ..BattlefieldFilter::ARTIFACT
                }]),
                BattlefieldGroupEffect::Destroy,
            )],
        },
    ]),
    ..CardRules::EMPTY
};
