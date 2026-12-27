// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Creature),
            TargetSpec::one(TargetRule::Grouped {
                base: &TargetRule::Any,
                constraint: TargetGroupConstraint::OtherThanGroup(0),
            }),
        ]),
        &[
            Instruction::GainControlUntilEndTurn,
            Instruction::Untap,
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
            Instruction::SelectGroup(1),
            Instruction::Damage(2),
        ],
    ),
    ..CardRules::EMPTY
};
