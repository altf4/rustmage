const CREATURE_CARD: TargetRule = TargetRule::in_your_graveyard(CREATURE_KIND);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(CREATURE_CARD), &[Instruction::RETURN_TO_HAND]),
    extras: &CardExtras {
        kicker_cost: Some(generic(3)),
        kicked_targets: Some(TargetPlan::exactly(2, CREATURE_CARD)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
