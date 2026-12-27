// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Player {
                opponent_only: true,
            }),
            TargetSpec {
                rule: object(1 | PLANESWALKER_KIND as u8),
                min: 0,
                max: 1,
            },
        ]),
        program: &[Instruction::DamageByGroup { first: 2, other: 2 }],
    }],
    ..CardRules::EMPTY
};
