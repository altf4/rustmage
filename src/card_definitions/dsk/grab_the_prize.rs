pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(2),
            Instruction::IfPaidDiscardWasNonland { skip: 1 },
            Instruction::damage_players(PlayerSet::Opponent, 2),
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::DISCARD),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
