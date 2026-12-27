const EVOKE: ManaCost = ManaCost {
    generic: 1,
    colored: [0, 0, 0, 2, 0, 0],
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfLeaves,
            targets: one(TargetRule::Creature),
            program: &[Instruction::Damage(6)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfEvokedEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::SacrificeSourceByController],
        },
    ],
    extras: &CardExtras {
        evoke_costs: &[EVOKE],
        cost_alternatives: &[EVOKE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
