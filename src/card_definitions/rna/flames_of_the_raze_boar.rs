// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: 1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::Damage(4),
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::ControlledCreaturePowerAtLeast {
                        minimum: 4,
                        other: false,
                    },
                    minimum: Some(1),
                    maximum: None,
                },
                skip: 1,
            },
            Instruction::DamageOtherCreaturesOfTargetController {
                group: 0,
                amount: 2,
            },
        ],
    ),
    ..CardRules::EMPTY
};
