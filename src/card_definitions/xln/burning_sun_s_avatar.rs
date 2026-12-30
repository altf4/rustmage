pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Union(&[
                TargetRule::OPPONENT,
                TargetRule::PLANESWALKER,
            ])),
            TargetSpec::up_to(1, TargetRule::CREATURE),
        ]),
        program: &[Instruction::DamageByGroup { first: 3, other: 3 }],
    }],
    ..CardRules::EMPTY
};
