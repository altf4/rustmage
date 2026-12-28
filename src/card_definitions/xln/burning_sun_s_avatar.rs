pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Union(&[
                TargetRule::Player {
                    opponent_only: true,
                },
                object(PLANESWALKER_KIND as u8),
            ])),
            TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 1,
            },
        ]),
        program: &[Instruction::DamageByGroup { first: 3, other: 3 }],
    }],
    ..CardRules::EMPTY
};
