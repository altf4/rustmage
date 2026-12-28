pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 2),
            Instruction::IfPaidDiscardWasNonland { skip: 1 },
            Instruction::DamagePlayers(PlayerSet::Opponent, 2),
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::DISCARD),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
