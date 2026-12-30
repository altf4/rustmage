// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Any),
        program: &[Instruction::DamageTargetAndController {
            damage: 4,
            controller_damage: 3,
        }],
    }],
    activated: &[ActivatedAbility::FOOD],
    ..CardRules::EMPTY
};
