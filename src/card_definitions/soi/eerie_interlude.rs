pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::YOUR_CREATURE),
        &[Instruction::BlinkExiledTargetsUntilEndStep],
    ),
    ..CardRules::EMPTY
};
