pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayCostsFor {
                players: PlayerSet::Opponent,
                costs: &[ResolutionCost {
                    mana: ManaCost {
                        generic: 1,
                        colored: [0, 0, 0, 0, 0, 0],
                    },
                    ..ResolutionCost::FREE
                }],
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::SacrificeScaled {
                players: PlayerSet::Opponent,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
            },
        ],
    }],
    ..CardRules::EMPTY
};
