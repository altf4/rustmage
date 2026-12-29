pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::creature_you_control()),
        &[
            Instruction::grow(Subject::Targets, 2, 1),
            Instruction::grow_group(BattlefieldGroup::YourCreaturesExceptTargets, 1, 1),
        ],
    ),
    ..CardRules::EMPTY
};
