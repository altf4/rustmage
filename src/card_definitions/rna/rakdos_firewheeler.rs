// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::OPPONENT),
            TargetSpec::up_to(1, TargetRule::CREATURE_OR_PLANESWALKER),
        ]),
        program: &[Instruction::DamageByGroup { first: 2, other: 2 }],
    }],
    ..CardRules::EMPTY
};
