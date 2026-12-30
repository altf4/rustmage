// Directly authored from complete Oracle and pinned XMage implementations.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(
            2,
            TargetRule::Grouped {
                base: &TargetRule::graveyard(0, TargetRelation::Any),
                constraint: TargetGroupConstraint::SameGraveyard,
            },
        ),
        program: &[
            Instruction::exile_counted(CREATURE_KIND),
            Instruction::if_any_counted(1),
            Instruction::lose_and_gain_life(2),
        ],
    }],
    ..CardRules::EMPTY
};
