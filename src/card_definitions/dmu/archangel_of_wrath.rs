pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfKicked,
            targets: one(TargetRule::Any),
            program: &[Instruction::damage(2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfKickedAtLeast(2),
            targets: one(TargetRule::Any),
            program: &[Instruction::damage(2)],
        },
    ],
    extras: &CardExtras {
        independent_kicker_costs: Some([ManaCost::BLACK, ManaCost::RED]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
