pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING.union(Keywords::CANT_BLOCK),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCast,
        targets: one(TargetRule::OPPONENT),
        program: &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost {
                    generic: 1,
                    colored: [0, 0, 0, 0, 0, 1],
                })],
                1,
            ),
            Instruction::sacrifice(PlayerSet::Targeted, SacrificeFilter::CREATURE, 1),
        ],
    }],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
