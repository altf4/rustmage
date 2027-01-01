pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesUntapped,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Object(ObjectTarget {
                nonland: true,
                ..ObjectTarget::YOURS
            })),
            TargetSpec::one(TargetRule::Grouped {
                base: &TargetRule::Object(ObjectTarget::OPPONENTS),
                constraint: TargetGroupConstraint::SharesCardTypeWithGroup(0),
            }),
        ]),
        program: &[Instruction::may(1), Instruction::ExchangeControlTargets],
    }],
    ..CardRules::EMPTY
};
