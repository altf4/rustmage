// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::LIFELINK,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(2))
        },
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::OPPONENT),
            TargetSpec::one(TargetRule::Object(ObjectTarget {
                other: true,
                ..ObjectTarget::YOURS
            })),
        ]),
        &[
            Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Targeted,
            },
            Instruction::SelectGroup(1),
            Instruction::IfSubjectControlledBy {
                subject: Subject::Targets,
                controller: PlayerSet::Opponent,
                skip: 1,
            },
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
