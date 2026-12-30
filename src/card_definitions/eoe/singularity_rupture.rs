pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::PLAYER),
        &[
            Instruction::affect_group(BattlefieldGroup::CREATURES, BattlefieldGroupEffect::Destroy),
            Instruction::Mill(PlayerSet::Targeted, MillAmount::HalfLibraryRoundedDown),
        ],
    ),
    ..CardRules::EMPTY
};
