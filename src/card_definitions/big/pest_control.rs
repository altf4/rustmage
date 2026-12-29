pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::Matching(&[BattlefieldFilter {
                max_mana: 1,
                ..BattlefieldFilter::NONLAND
            }]),
            BattlefieldGroupEffect::Destroy,
        )],
    ),
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
