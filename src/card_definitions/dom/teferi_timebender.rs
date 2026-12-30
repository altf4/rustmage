// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::up_to(1, TargetRule::ARTIFACT_OR_CREATURE),
            &[Instruction::Untap(Subject::Targets)],
        ),
        ActivatedAbility::loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::gain_life(2), Instruction::draw(2)],
        ),
        ActivatedAbility::loyalty(
            -9,
            TargetPlan::NONE,
            &[Instruction::ExtraTurn {
                power_up_prohibited: false,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
