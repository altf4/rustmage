pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(1, TargetPlan::NONE, &[Instruction::draw(1)]),
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::UNTAP,
            )],
        ),
        ActivatedAbility::loyalty(
            -9,
            TargetPlan::up_to(3, TargetRule::CREATURE),
            &[Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Controller,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
