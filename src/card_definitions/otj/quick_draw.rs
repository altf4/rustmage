// Complete typed behavior from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::creature_you_control()),
            TargetSpec::one(TargetRule::Player {
                opponent_only: true,
            }),
        ]),
        &[
            Instruction::grow(Subject::Targets, 1, 1),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FIRST_STRIKE,
            },
            Instruction::SelectGroup(1),
            Instruction::affect_group(
                BattlefieldGroup::ControlledBy {
                    players: PlayerSet::Targeted,
                    kinds: 1,
                },
                BattlefieldGroupEffect::RemoveKeywords(
                    Keywords::FIRST_STRIKE.union(Keywords::DOUBLE_STRIKE),
                ),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
