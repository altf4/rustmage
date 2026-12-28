pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                colored: [0, 1, 0, 3, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 2, 0, 2, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 3, 0, 1, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 4, 0, 0, 0, 0],
                generic: 0,
            },
        ],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::discard_up_to_draw(1)],
    }],
    ..CardRules::EMPTY
};
