// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Creature),
            TargetSpec {
                rule: TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 1,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                min: 0,
                max: 1,
            },
        ]),
        &[
            Instruction::Grow {
                subject: Subject::Targets,
                power: -3,
                toughness: -3,
            },
            Instruction::If {
                guard: StepGuard::Threshold {
                    value: StepValue::GreatestCreaturePower,
                    minimum: Some(4),
                    maximum: None,
                },
                skip: 3,
            },
            Instruction::MayIfTargetGroupsPresent {
                groups: &[1],
                skip: 2,
            },
            Instruction::SelectGroup(1),
            Instruction::ReturnToHand,
        ],
    ),

    ..CardRules::EMPTY
};
