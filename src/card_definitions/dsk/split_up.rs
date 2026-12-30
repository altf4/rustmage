pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Destroy all tapped creatures.",
            &[Instruction::affect_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    tapped: Some(true),
                    ..BattlefieldFilter::CREATURE
                }]),
                BattlefieldGroupEffect::Destroy,
            )],
        ),
        SpellMode::untargeted(
            "Destroy all untapped creatures.",
            &[Instruction::affect_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    tapped: Some(false),
                    ..BattlefieldFilter::CREATURE
                }]),
                BattlefieldGroupEffect::Destroy,
            )],
        ),
    ]),
    ..CardRules::EMPTY
};
