pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::DamageTargetAndController {
            damage: 1,
            controller_damage: 1,
        }],
    }],
    ..CardRules::EMPTY
};
