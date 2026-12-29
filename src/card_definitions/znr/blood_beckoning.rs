const CREATURE_CARD: TargetRule = TargetRule::in_your_graveyard(1);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(CREATURE_CARD), &[Instruction::RETURN_TO_HAND]),
    extras: &CardExtras {
        kicker_cost: Some(generic(3)),
        kicked_targets: Some(TargetPlan::Single(TargetSpec {
            rule: CREATURE_CARD,
            min: 2,
            max: 2,
        })),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
