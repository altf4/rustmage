pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::CreaturesAndTheirAttachments,
            BattlefieldGroupEffect::Destroy,
        )],
    ),
    ..CardRules::EMPTY
};
