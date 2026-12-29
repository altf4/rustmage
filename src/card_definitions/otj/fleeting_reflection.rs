const YOUR_CREATURE: TargetRule = TargetRule::YOUR_CREATURE;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(YOUR_CREATURE),
            TargetSpec::up_to(
                1,
                TargetRule::Grouped {
                    base: &TargetRule::CREATURE,
                    constraint: TargetGroupConstraint::OtherThanGroup(0),
                },
            ),
        ]),
        &[
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HEXPROOF,
            },
            Instruction::Untap(Subject::Targets),
            Instruction::BecomeCopy(InPlaceCopySpec {
                recipient_group: Some(0),
                blueprint_group: 1,
                overrides: crate::engine::CopyOverrides {
                    name: None,
                    legendary: None,
                    kinds: None,
                    types: None,
                    keywords: Keywords::NONE,
                },
                add_kinds: 0,
                base: None,
                next_turn: false,
            }),
        ],
    ),
    ..CardRules::EMPTY
};
