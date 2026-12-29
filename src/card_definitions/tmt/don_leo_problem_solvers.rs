// Direct typed behavior from full pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::Groups(&[
            TargetSpec::up_to(1, TargetRule::your_permanent(ARTIFACT_KIND)),
            TargetSpec::up_to(1, TargetRule::YOUR_CREATURE),
        ]),
        program: &[Instruction::BlinkFollowingPublicMove { all_groups: true }],
    }],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                colored: [1, 1, 0, 0, 0, 0],
                generic: 3,
            },
            ManaCost {
                colored: [2, 0, 0, 0, 0, 0],
                generic: 3,
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
