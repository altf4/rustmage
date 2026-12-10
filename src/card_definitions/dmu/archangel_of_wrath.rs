pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfKicked,
            targets: one(TargetRule::Any),
            program: &[Instruction::Damage(2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfKickedAtLeast(2),
            targets: one(TargetRule::Any),
            program: &[Instruction::Damage(2)],
        },
    ],
    extras: &CardExtras {
        independent_kicker_costs: Some([
            ManaCost {
                colored: [0, 0, 1, 0, 0, 0],
                ..ManaCost::ZERO
            },
            ManaCost {
                colored: [0, 0, 0, 1, 0, 0],
                ..ManaCost::ZERO
            },
        ]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
