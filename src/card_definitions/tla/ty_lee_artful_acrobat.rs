// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility::PROWESS,
        TriggeredAbility::attacks(&[
            Instruction::MayPayMana {
                cost: generic(1),
                skip: 1,
            },
            Instruction::Reflexive { ability: 2 },
        ]),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::prevent_blocking(Subject::Targets)],
        },
    ],
    ..CardRules::EMPTY
};
